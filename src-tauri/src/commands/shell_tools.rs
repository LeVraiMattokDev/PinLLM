use std::time::Duration;

use serde::Serialize;
use tauri::State;
use tokio::process::Command;
use tokio::time::timeout;

use crate::error::{AppError, AppResult};
use crate::history::{self, HistoryAction};
use crate::state::AppState;

use super::{require_license, require_workspace};

const MAX_OUTPUT_BYTES: usize = 200 * 1024;
const TIMEOUT_SECS: u64 = 120;

fn validate_command_policy(command: &str) -> AppResult<()> {
    let trimmed = command.trim();
    if trimmed.is_empty() || trimmed.len() > 16_384 || trimmed.contains('\0') {
        return Err(AppError::Validation("commande vide, invalide ou trop longue".to_string()));
    }
    let normalized = trimmed.to_ascii_lowercase().replace(['"', '\''], "");
    let forbidden = [
        "rm -rf /",
        "rm -fr /",
        "rm -rf ~",
        "mkfs.",
        "diskpart",
        "format c:",
        "del /s /q c:\\",
        "rd /s /q c:\\",
        "remove-item -recurse c:\\",
        "remove-item -recurse $env:userprofile",
        "cipher /w:",
        "bcdedit ",
        "shutdown /s",
        ":(){:|:&};:",
    ];
    if forbidden.iter().any(|pattern| normalized.contains(pattern)) {
        return Err(AppError::Validation(
            "commande bloquee par la politique de securite PinCode".to_string(),
        ));
    }
    Ok(())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandResult {
    pub command: String,
    pub stdout: String,
    pub stderr: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i32>,
    pub truncated: bool,
    /// `None` si l'écriture du journal a échoué — la commande a bien été
    /// exécutée (voir le commentaire équivalent sur `fs_tools::record_write`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub history_id: Option<String>,
}

fn truncate(s: String) -> (String, bool) {
    if s.len() > MAX_OUTPUT_BYTES {
        let mut cut = s.into_bytes();
        cut.truncate(MAX_OUTPUT_BYTES);
        (format!("{}\n… [sortie tronquée]", String::from_utf8_lossy(&cut)), true)
    } else {
        (s, false)
    }
}

/// Exécute une commande shell dans le dossier de travail.
///
/// IMPORTANT : contrairement aux outils fichiers (`fs_tools`), cette
/// commande n'a PAS de sandboxing structurel — un shell peut en théorie agir
/// n'importe où sur la machine, `cwd` fixé au workspace ne l'en empêche pas
/// (ex: `rm -rf ../../autre-dossier` reste possible). La seule barrière est
/// la confirmation explicite de l'utilisateur côté frontend, qui doit
/// afficher le texte exact de la commande avant tout appel de cette
/// fonction. C'est documenté clairement dans le README et dans l'UI.
#[tauri::command]
pub async fn execute_command(state: State<'_, AppState>, command: String) -> AppResult<CommandResult> {
    // `create_file`/`edit_file` appliquent déjà ce contrôle (voir fs_tools.rs)
    // — execute_command, l'outil le plus puissant des trois, ne l'appliquait
    // pas, malgré ce que prétendait le commentaire sur `require_license`.
    require_license(&state)?;
    validate_command_policy(&command)?;
    let root = require_workspace(&state)?;

    let mut cmd = if cfg!(target_os = "windows") {
        let mut c = Command::new("cmd");
        c.arg("/C").arg(&command);
        c
    } else {
        let mut c = Command::new("sh");
        c.arg("-c").arg(&command);
        c
    };
    cmd.current_dir(&root);
    cmd.kill_on_drop(true);

    let output = match timeout(Duration::from_secs(TIMEOUT_SECS), cmd.output()).await {
        Ok(res) => res?,
        Err(_) => {
            return Err(AppError::ProviderResponse(format!(
                "commande interrompue après {}s sans réponse",
                TIMEOUT_SECS
            )))
        }
    };

    let (stdout, stdout_truncated) = truncate(String::from_utf8_lossy(&output.stdout).to_string());
    let (stderr, stderr_truncated) = truncate(String::from_utf8_lossy(&output.stderr).to_string());
    let exit_code = output.status.code();

    // Ne fait jamais échouer la commande elle-même : elle a déjà été
    // exécutée. Voir le commentaire équivalent sur fs_tools::record_write.
    let history_id = match history::append(
        &root,
        HistoryAction::ExecuteCommand { command: command.clone(), exit_code },
        state.next_id(),
    ) {
        Ok(entry) => Some(entry.id),
        Err(e) => {
            eprintln!("PinLLM: échec de l'écriture dans l'historique d'annulation (non bloquant) : {e}");
            None
        }
    };

    Ok(CommandResult {
        command,
        stdout,
        stderr,
        exit_code,
        truncated: stdout_truncated || stderr_truncated,
        history_id,
    })
}

#[cfg(test)]
mod tests {
    use super::validate_command_policy;

    #[test]
    fn blocks_obviously_destructive_machine_wide_commands() {
        assert!(validate_command_policy("rm -rf /").is_err());
        assert!(validate_command_policy("Remove-Item -Recurse C:\\Windows").is_err());
        assert!(validate_command_policy("diskpart /s wipe.txt").is_err());
    }

    #[test]
    fn allows_normal_project_commands() {
        assert!(validate_command_policy("npm test").is_ok());
        assert!(validate_command_policy("cargo clippy --all-targets").is_ok());
    }
}
