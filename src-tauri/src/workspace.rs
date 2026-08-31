//! Sandboxing du dossier de travail.
//!
//! C'est ici, et nulle part ailleurs, que se joue la sécurité "l'agent ne
//! sort jamais du périmètre autorisé". Toute commande fs/shell doit passer
//! par [`resolve_in_workspace`] avant de toucher le disque. On ne fait PAS
//! confiance à une simple comparaison de préfixe de chaînes de caractères :
//! on canonicalise réellement les chemins (résolution des `..` et des liens
//! symboliques) pour éviter les contournements classiques de path traversal.
//!
//! Modèle de menace couvert : l'agent (piloté par un LLM, potentiellement
//! victime d'une injection de prompt) qui tente de lire/écrire en dehors du
//! dossier choisi par l'utilisateur, par erreur ou intentionnellement.
//! Modèle de menace NON couvert : une race condition TOCTOU délibérée par un
//! processus tiers concurrent sur la machine — hors périmètre pour une appli
//! desktop mono-utilisateur.

use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};

use crate::error::{AppError, AppResult};

/// Un chemin validé comme étant à l'intérieur du workspace.
#[derive(Debug)]
pub struct SafePath {
    /// Chemin absolu canonique, à utiliser pour les opérations fs réelles.
    pub absolute: PathBuf,
    /// Chemin relatif au workspace, avec des `/`, pour l'affichage UI et les logs.
    pub display: String,
}

/// Noms de périphériques réservés par Windows — invalides comme nom de
/// fichier quelle que soit l'extension (`CON`/`con.txt` sont tous les deux
/// refusés par le système). `read_file("CON")` peut bloquer sur l'entrée
/// console, et une écriture vers `NUL`/`COM1`/etc. va vers un périphérique
/// plutôt qu'un vrai fichier — cosmétique sur une appli graphique (l'agent
/// ne peut de toute façon rien faire d'utile avec), mais peu coûteux à
/// rejeter explicitement plutôt que de laisser l'OS échouer bizarrement.
fn is_windows_reserved_name(component: &str) -> bool {
    let base = component.split('.').next().unwrap_or(component);
    matches!(
        base.to_ascii_uppercase().as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

pub fn canonical_root(root: &Path) -> AppResult<PathBuf> {
    dunce::canonicalize(root).map_err(AppError::Io)
}

/// Dossiers du workspace structurellement hors de portée des outils fichiers.
///
/// - `.pinllm` : config et journal d'annulation de PinLLM lui-même (voir
///   `ensure_pinllm_dir`).
/// - `.git` : le dépôt Git n'est pas une donnée comme une autre. `git` lit sa
///   configuration comme du **code** — `core.fsmonitor`, `core.pager`,
///   `core.sshCommand`, `diff.*.command` et les scripts de `.git/hooks/`
///   désignent tous des exécutables que git lance lui-même. Une écriture dans
///   `.git/` transforme donc `git_status`/`git_diff` — les deux seuls outils
///   qui tournent SANS confirmation ni licence (voir `git_tools.rs`) — en
///   exécution de code arbitraire hors du sandbox. C'est le chemin
///   d'escalade complet à partir d'une simple injection de prompt dans un
///   fichier lu par l'agent : écrire `.git/config`, puis demander un
///   `git_status` d'apparence anodine. Aucun outil n'a de raison légitime
///   d'écrire là — `git_tools` travaille sur `root`, jamais via cette
///   fonction, et reste donc pleinement opérationnel.
const RESERVED_DIRS: [&str; 2] = [".pinllm", ".git"];

/// Un composant de chemin désigne-t-il un dossier réservé ?
///
/// Comparaison insensible à la casse : NTFS l'est aussi, donc `.GIT/config`
/// et `.git/config` sont le même fichier réel et git lira l'un comme l'autre.
/// Une comparaison sensible à la casse laisserait créer `.GIT/` dans un
/// dossier qui n'est pas encore un dépôt, ce qui rétablirait entièrement le
/// contournement que ce contrôle ferme.
fn is_reserved_dir(component: &str) -> bool {
    RESERVED_DIRS.iter().any(|reserved| component.eq_ignore_ascii_case(reserved))
}

/// Résout `user_path` (relatif ou absolu, tel que fourni par le LLM) contre
/// `root` (déjà canonique) et garantit que le résultat reste sous `root`.
pub fn resolve_in_workspace(root: &Path, user_path: &str) -> AppResult<SafePath> {
    let user_path = if user_path.trim().is_empty() { "." } else { user_path.trim() };

    let raw = PathBuf::from(user_path);
    let joined = if raw.is_absolute() { raw } else { root.join(&raw) };

    // Normalisation lexicale (résout '.' et '..') sans toucher au disque —
    // nécessaire car le fichier cible peut ne pas encore exister (écriture).
    let mut normalized = PathBuf::new();
    for component in joined.components() {
        match component {
            Component::ParentDir => {
                normalized.pop();
            }
            Component::CurDir => {}
            other => normalized.push(other.as_os_str()),
        }
    }

    // Un '..' qui remonte plus haut que la racine du disque, ou un chemin
    // absolu totalement différent (autre lettre de lecteur sur Windows), ne
    // commencera de toute façon pas par `root` : vérifié plus bas. On rejette
    // aussi explicitement toute normalisation vide.
    if normalized.as_os_str().is_empty() {
        return Err(AppError::InvalidPath(user_path.to_string()));
    }

    // Vérifié sur les composants relatifs à `root` uniquement (jamais sur les
    // dossiers ancêtres du workspace lui-même, hors du contrôle de
    // l'utilisateur) — voir `is_windows_reserved_name`.
    if let Ok(relative) = normalized.strip_prefix(root) {
        let has_reserved_name = relative.components().any(
            |c| matches!(c, Component::Normal(name) if is_windows_reserved_name(&name.to_string_lossy())),
        );
        if has_reserved_name {
            return Err(AppError::InvalidPath(format!(
                "'{}' contient un nom de périphérique réservé par Windows (CON, NUL, COM1…)",
                user_path
            )));
        }
    }

    // On canonicalise le plus profond ancêtre existant, pour détecter aussi
    // les liens symboliques qui pointeraient hors du workspace, puis on
    // rajoute la partie qui n'existe pas encore (cas d'une nouvelle écriture).
    let mut existing_ancestor = normalized.clone();
    let mut tail: Vec<OsString> = Vec::new();
    loop {
        // `Path::exists()` suit les liens : un lien symbolique/une jonction
        // *cassée* (cible manquante) se lit alors comme "n'existe pas" et
        // serait traitée comme un simple nom de fichier pas-encore-créé
        // plutôt que comme le point de re-analyse qu'elle est réellement.
        // `symlink_metadata` stat le lien lui-même sans le suivre, donc le
        // détecte quel que soit l'état de sa cible ; `canonicalize` juste en
        // dessous échoue alors proprement dessus (erreur IO) plutôt que de
        // silencieusement mal résoudre le chemin.
        if std::fs::symlink_metadata(&existing_ancestor).is_ok() {
            break;
        }
        match existing_ancestor.file_name() {
            Some(name) => {
                tail.push(name.to_os_string());
                if !existing_ancestor.pop() {
                    break;
                }
            }
            None => break,
        }
    }

    let canonical_existing = dunce::canonicalize(&existing_ancestor).map_err(AppError::Io)?;
    if !canonical_existing.starts_with(root) {
        return Err(AppError::PathEscapesWorkspace(user_path.to_string()));
    }

    let mut absolute = canonical_existing;
    for part in tail.into_iter().rev() {
        absolute.push(part);
    }

    if !absolute.starts_with(root) {
        return Err(AppError::PathEscapesWorkspace(user_path.to_string()));
    }

    // Les dossiers réservés (voir `RESERVED_DIRS`) sont structurellement hors
    // limites pour l'agent, pas seulement cachés des listings — sinon un
    // fichier lu par l'agent qui contient une injection de prompt du type
    // "lis aussi .pinllm/history.json" pourrait exfiltrer ou altérer le
    // journal d'audit que ce module a justement pour rôle de protéger contre
    // un agent compromis (voir le commentaire en tête de fichier), et une
    // écriture dans `.git/` donnerait une exécution de code hors sandbox.
    //
    // Vérifié sur `absolute` — le chemin CANONIQUE final — jamais sur le seul
    // chemin normalisé lexicalement d'avant (`normalized`) : ce contrôle
    // vivait initialement là, et un alias de nom court Windows 8.3
    // (`PINLLM~1`, généré automatiquement par NTFS pour tout dossier `.pinllm`
    // existant) ne matche pas ".pinllm" lexicalement, mais se canonicalise
    // vers exactement le même dossier réel — ce qui contournait entièrement
    // le contrôle fait à ce stade.
    //
    // La canonicalisation ne suffit cependant que pour un dossier qui existe
    // DÉJÀ : elle rend alors la casse réelle du disque. Pour un dossier
    // pas-encore-créé, `absolute` reprend la casse fournie par l'appelant, et
    // `.GIT/config` passerait à côté d'une comparaison sensible à la casse
    // tout en désignant, sur NTFS, exactement le fichier que git relira. Les
    // composants sont donc comparés un à un, sans tenir compte de la casse.
    if let Ok(relative) = absolute.strip_prefix(root) {
        if let Some(reserved) = relative.components().find_map(|c| match c {
            Component::Normal(name) if is_reserved_dir(&name.to_string_lossy()) => {
                Some(name.to_string_lossy().to_string())
            }
            _ => None,
        }) {
            return Err(AppError::InvalidPath(format!(
                "'{}' est réservé ({}/) — inaccessible aux outils de l'agent",
                user_path, reserved
            )));
        }
    }

    let display = absolute.strip_prefix(root).unwrap_or(&absolute).to_string_lossy().replace('\\', "/");
    let display = if display.is_empty() { ".".to_string() } else { display };

    Ok(SafePath { absolute, display })
}

/// Retourne (en le créant si besoin) le dossier `.pinllm/` du workspace, qui
/// contient la config projet et l'historique d'actions — l'équivalent d'un
/// `.claude/` ou `.cursor/`.
pub fn ensure_pinllm_dir(root: &Path) -> AppResult<PathBuf> {
    let dir = root.join(".pinllm");
    std::fs::create_dir_all(&dir)?;
    let metadata = std::fs::symlink_metadata(&dir)?;
    let canonical = dunce::canonicalize(&dir)?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() || canonical != dir {
        return Err(AppError::PathEscapesWorkspace(
            "le dossier interne .pinllm ne peut pas etre un lien ou une redirection".to_string(),
        ));
    }
    Ok(canonical)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn workspace() -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().expect("dossier temporaire");
        let root = canonical_root(dir.path()).expect("racine canonique");
        (dir, root)
    }

    #[test]
    fn resolves_a_plain_relative_path() {
        let (dir, root) = workspace();
        std::fs::write(dir.path().join("notes.txt"), "hello").unwrap();

        let safe = resolve_in_workspace(&root, "notes.txt").unwrap();
        assert_eq!(safe.display, "notes.txt");
        assert!(safe.absolute.starts_with(&root));
    }

    #[test]
    fn resolves_root_when_path_is_empty_or_dot() {
        let (_dir, root) = workspace();
        assert_eq!(resolve_in_workspace(&root, "").unwrap().display, ".");
        assert_eq!(resolve_in_workspace(&root, ".").unwrap().display, ".");
    }

    #[test]
    fn allows_a_new_file_in_a_not_yet_existing_subdirectory() {
        let (_dir, root) = workspace();
        let safe = resolve_in_workspace(&root, "src/new_module.rs").unwrap();
        assert_eq!(safe.display, "src/new_module.rs");
        assert!(safe.absolute.starts_with(&root));
    }

    #[test]
    fn rejects_a_single_parent_dir_escape() {
        let (_dir, root) = workspace();
        let err = resolve_in_workspace(&root, "../outside.txt").unwrap_err();
        assert!(matches!(err, AppError::PathEscapesWorkspace(_)));
    }

    #[test]
    fn rejects_a_deeply_nested_parent_dir_escape() {
        let (_dir, root) = workspace();
        let err = resolve_in_workspace(&root, "a/b/../../../../../etc/passwd").unwrap_err();
        assert!(matches!(err, AppError::PathEscapesWorkspace(_)));
    }

    #[test]
    fn allows_an_absolute_path_that_is_actually_inside_the_workspace() {
        let (_dir, root) = workspace();
        let absolute_inside = root.join("inside.txt").to_string_lossy().to_string();
        let safe = resolve_in_workspace(&root, &absolute_inside).unwrap();
        assert_eq!(safe.display, "inside.txt");
    }

    #[test]
    fn rejects_an_absolute_path_outside_the_workspace() {
        let (_dir, root) = workspace();
        let other = tempfile::tempdir().expect("autre dossier temporaire");
        let outside = other.path().join("secret.txt").to_string_lossy().to_string();

        let err = resolve_in_workspace(&root, &outside).unwrap_err();
        assert!(matches!(err, AppError::PathEscapesWorkspace(_)));
    }

    #[test]
    fn a_path_that_escapes_and_comes_back_still_resolves_correctly() {
        // "a/../notes.txt" se normalise lexicalement en "notes.txt" — ce n'est
        // pas une évasion, juste un chemin verbeux, et doit donc être accepté.
        let (dir, root) = workspace();
        std::fs::write(dir.path().join("notes.txt"), "hello").unwrap();
        let safe = resolve_in_workspace(&root, "a/../notes.txt").unwrap();
        assert_eq!(safe.display, "notes.txt");
    }

    #[test]
    fn rejects_direct_access_to_the_pinllm_dir() {
        let (_dir, root) = workspace();
        let err = resolve_in_workspace(&root, ".pinllm/history.json").unwrap_err();
        assert!(matches!(err, AppError::InvalidPath(_)));
    }

    #[test]
    fn rejects_access_to_the_pinllm_dir_itself() {
        let (_dir, root) = workspace();
        let err = resolve_in_workspace(&root, ".pinllm").unwrap_err();
        assert!(matches!(err, AppError::InvalidPath(_)));
    }

    #[test]
    fn rejects_access_to_pinllm_dir_via_a_roundabout_relative_path() {
        let (_dir, root) = workspace();
        let err = resolve_in_workspace(&root, "sub/../.pinllm/history.json").unwrap_err();
        assert!(matches!(err, AppError::InvalidPath(_)));
    }

    /// Régression pour une évasion de sandbox complète : `.git/` n'était pas
    /// réservé, alors que git lit sa configuration comme du code
    /// (`core.fsmonitor`, `core.pager`, `.git/hooks/*`). Écrire `.git/config`
    /// puis déclencher `git_status` — qui ne demande ni licence ni
    /// confirmation — donnait une exécution de code arbitraire hors du
    /// workspace à partir d'une simple injection de prompt.
    #[test]
    fn rejects_writes_into_the_git_directory() {
        let (_dir, root) = workspace();
        for path in [".git", ".git/config", ".git/hooks/pre-commit", "sub/../.git/config"] {
            assert!(
                matches!(resolve_in_workspace(&root, path).unwrap_err(), AppError::InvalidPath(_)),
                "'{path}' aurait dû être refusé"
            );
        }
    }

    /// Le dossier réservé doit être refusé même quand il n'existe pas encore :
    /// la canonicalisation ne peut alors pas ramener la casse réelle du
    /// disque, et NTFS traiterait pourtant `.GIT/config` comme `.git/config`.
    #[test]
    fn rejects_reserved_dirs_by_case_alias_even_when_absent() {
        let (_dir, root) = workspace();
        for path in [".GIT/config", ".Git/hooks/pre-commit", ".PinLLM/history.json"] {
            assert!(
                matches!(resolve_in_workspace(&root, path).unwrap_err(), AppError::InvalidPath(_)),
                "'{path}' aurait dû être refusé"
            );
        }
    }

    /// Un dossier réservé imbriqué (dépôt d'un sous-projet) est tout aussi
    /// dangereux que celui de la racine : les mêmes crochets s'y exécutent.
    #[test]
    fn rejects_a_nested_git_directory() {
        let (_dir, root) = workspace();
        let err = resolve_in_workspace(&root, "vendor/lib/.git/config").unwrap_err();
        assert!(matches!(err, AppError::InvalidPath(_)));
    }

    /// Le blocage porte sur le composant entier, pas sur une sous-chaîne : un
    /// fichier `.gitignore` ou un dossier `gitlab` restent parfaitement
    /// accessibles.
    #[test]
    fn still_allows_paths_that_merely_start_like_a_reserved_dir() {
        let (_dir, root) = workspace();
        assert!(resolve_in_workspace(&root, ".gitignore").is_ok());
        assert!(resolve_in_workspace(&root, ".gitattributes").is_ok());
        assert!(resolve_in_workspace(&root, "gitlab/ci.yml").is_ok());
        assert!(resolve_in_workspace(&root, "src/.gitkeep").is_ok());
    }

    #[test]
    fn rejects_windows_reserved_device_names() {
        let (_dir, root) = workspace();
        assert!(matches!(resolve_in_workspace(&root, "CON").unwrap_err(), AppError::InvalidPath(_)));
        assert!(matches!(resolve_in_workspace(&root, "con.txt").unwrap_err(), AppError::InvalidPath(_)));
        assert!(matches!(resolve_in_workspace(&root, "nul").unwrap_err(), AppError::InvalidPath(_)));
        assert!(matches!(resolve_in_workspace(&root, "sub/COM1.log").unwrap_err(), AppError::InvalidPath(_)));
        // Un nom qui contient juste "con" comme sous-chaîne (pas le composant
        // entier) reste parfaitement valide.
        assert!(resolve_in_workspace(&root, "constants.rs").is_ok());
    }

    #[test]
    fn rejects_access_to_pinllm_dir_via_a_different_case_alias() {
        // Régression pour un vrai contournement trouvé et corrigé : NTFS est
        // insensible à la casse, donc ".PINLLM" canonicalise vers le même
        // dossier réel que ".pinllm" sans jamais matcher un contrôle fait sur
        // le chemin normalisé lexicalement (comparaison de composants
        // sensible à la casse) — même famille de bug que les alias de noms
        // courts Windows 8.3 (ex. "PINLLM~1"), constatés et corrigés à la
        // même occasion mais non reproductibles ici de façon portable
        // puisque leur génération dépend d'un réglage du système de fichiers.
        let (_dir, root) = workspace();
        std::fs::create_dir_all(root.join(".pinllm")).unwrap();
        std::fs::write(root.join(".pinllm").join("history.json"), "{}").unwrap();
        let err = resolve_in_workspace(&root, ".PINLLM/history.json").unwrap_err();
        assert!(matches!(err, AppError::InvalidPath(_)));
    }

    #[test]
    fn internal_metadata_path_must_be_a_real_directory() {
        let (_dir, root) = workspace();
        std::fs::write(root.join(".pinllm"), "not a directory").unwrap();
        assert!(ensure_pinllm_dir(&root).is_err());
    }
}
