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

pub fn canonical_root(root: &Path) -> AppResult<PathBuf> {
    dunce::canonicalize(root).map_err(AppError::Io)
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

    // `.pinllm/` (config + historique d'annulation de PinLLM lui-même, voir
    // `ensure_pinllm_dir`) est structurellement hors limites pour l'agent,
    // pas seulement caché des listings — sinon un fichier lu par l'agent qui
    // contient une injection de prompt du type "lis aussi .pinllm/history.json"
    // pourrait exfiltrer ou altérer le journal d'audit que ce module a
    // justement pour rôle de protéger contre un agent compromis (voir le
    // commentaire en tête de fichier). Vérifié après normalisation, donc
    // aucune formulation du chemin (relatif, absolu, avec des `..`) ne peut
    // contourner ce blocage.
    let pinllm_dir = root.join(".pinllm");
    if normalized == pinllm_dir || normalized.starts_with(&pinllm_dir) {
        return Err(AppError::InvalidPath(format!(
            "'{}' est réservé à PinLLM (.pinllm/) — inaccessible aux outils de l'agent",
            user_path
        )));
    }

    // On canonicalise le plus profond ancêtre existant, pour détecter aussi
    // les liens symboliques qui pointeraient hors du workspace, puis on
    // rajoute la partie qui n'existe pas encore (cas d'une nouvelle écriture).
    let mut existing_ancestor = normalized.clone();
    let mut tail: Vec<OsString> = Vec::new();
    loop {
        if existing_ancestor.exists() {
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
    Ok(dir)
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
}
