//! `soul.md` — personnalisation optionnelle du prompt système, par mode.
//! Un seul fichier markdown, humainement éditable (à la manière d'un
//! CLAUDE.md/AGENTS.md), stocké dans le dossier de données de l'appli — donc
//! global, pas lié à un workspace : le mode Chat n'a justement pas besoin
//! d'en sélectionner un (voir README, section Modes). Deux sections
//! optionnelles ("## Chat" / "## Work"), tout le reste du fichier (titre,
//! intro, sections inconnues) est ignoré à la lecture. Le contenu de chaque
//! section est ajouté APRÈS le prompt système existant (voir
//! `agentLoop.ts::buildWorkSystemPrompt`/`sendChatMessage`) — jamais à sa
//! place : les règles obligatoires (sandboxing, confirmation) restent
//! toujours en tête et ne peuvent pas être retirées via ce fichier.

use std::path::PathBuf;

use tauri::{AppHandle, Manager};

use crate::error::{AppError, AppResult};

const CHAT_HEADING: &str = "## Chat";
const WORK_HEADING: &str = "## Work";

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Soul {
    pub chat: String,
    pub work: String,
}

fn soul_path(app: &AppHandle) -> AppResult<PathBuf> {
    let dir = app.path().app_data_dir().map_err(|e| AppError::InvalidPath(e.to_string()))?;
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join("soul.md"))
}

/// Découpe sur les titres H2 exacts `## Chat` / `## Work` (première
/// occurrence de chacun) et renvoie le texte qui suit jusqu'au prochain
/// titre H2 (ou la fin du fichier), recadré (`trim`). Tout texte hors de ces
/// deux sections (avant la première, ou sous un autre titre) est ignoré :
/// c'est de la place pour l'utilisateur (notes, template), pas du contenu
/// injecté dans le prompt.
fn parse(text: &str) -> Soul {
    fn section_after(text: &str, heading: &str) -> String {
        let Some(start) = text.find(heading) else { return String::new() };
        let after_heading = &text[start + heading.len()..];
        let end = after_heading.find("\n## ").unwrap_or(after_heading.len());
        after_heading[..end].trim().to_string()
    }
    Soul { chat: section_after(text, CHAT_HEADING), work: section_after(text, WORK_HEADING) }
}

fn render(soul: &Soul) -> String {
    format!(
        "# Soul\n\n\
        Personnalise ici la personnalité et les instructions système de l'agent PinLLM, \
        séparément pour chaque mode. Laisse une section vide pour ne rien ajouter — les \
        règles obligatoires (sandboxing, confirmation avant action) s'appliquent toujours, \
        quoi que tu écrives ici.\n\n\
        ## Chat\n\n{}\n\n\
        ## Work\n\n{}\n",
        soul.chat.trim(),
        soul.work.trim(),
    )
}

/// Aucun fichier : `soul.md` n'a jamais été personnalisé, comportement
/// historique inchangé (sections vides). Un fichier illisible/corrompu ne
/// doit pas non plus bloquer l'appli — même politique que `settings::load`.
pub fn load(app: &AppHandle) -> AppResult<Soul> {
    let path = soul_path(app)?;
    match std::fs::read_to_string(&path) {
        Ok(text) => Ok(parse(&text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Soul::default()),
        Err(_) => Ok(Soul::default()),
    }
}

/// Écriture atomique, même politique que `settings::save`.
pub fn save(app: &AppHandle, soul: &Soul) -> AppResult<()> {
    let path = soul_path(app)?;
    let tmp_path = path.with_extension("md.tmp");
    std::fs::write(&tmp_path, render(soul))?;
    std::fs::rename(&tmp_path, &path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_both_sections() {
        let soul = parse(&render(&Soul {
            chat: "Sois bref et direct.".to_string(),
            work: "Priorise toujours les tests avant de conclure.".to_string(),
        }));
        assert_eq!(soul.chat, "Sois bref et direct.");
        assert_eq!(soul.work, "Priorise toujours les tests avant de conclure.");
    }

    #[test]
    fn empty_sections_round_trip_to_empty_strings() {
        let soul = parse(&render(&Soul::default()));
        assert_eq!(soul.chat, "");
        assert_eq!(soul.work, "");
    }

    #[test]
    fn missing_file_yields_default() {
        let soul = parse("");
        assert_eq!(soul.chat, "");
        assert_eq!(soul.work, "");
    }

    #[test]
    fn ignores_text_outside_known_sections() {
        let text = "# Soul\n\nDu texte d'intro ignoré.\n\n## Chat\n\nBonjour.\n\n## Autre\n\nignoré aussi.\n\n## Work\n\nAu travail.\n";
        let soul = parse(text);
        assert_eq!(soul.chat, "Bonjour.");
        assert_eq!(soul.work, "Au travail.");
    }
}
