use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use tokio::io::AsyncReadExt;
use tokio::process::Command;
use tokio::time::timeout;

use crate::error::{AppError, AppResult};

#[derive(Debug, Deserialize)]
struct PluginSection {
    id: String,
    name: String,
    #[allow(dead_code)]
    version: String,
    kind: String,
    entry: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
struct Permissions {
    #[serde(default)]
    shell: Vec<String>,
    #[allow(dead_code)]
    #[serde(default)]
    network: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct ManifestTool {
    name: String,
    description: String,
    #[serde(default)]
    command: Vec<String>,
    #[serde(default = "default_true")]
    #[allow(dead_code)]
    confirm: bool,
    #[serde(default = "object_schema")]
    parameters: serde_json::Value,
}

fn default_true() -> bool {
    true
}
fn object_schema() -> serde_json::Value {
    serde_json::json!({ "type": "object", "properties": {} })
}

const MAX_OUTPUT_BYTES: usize = 512 * 1024;
const PLUGIN_TIMEOUT: Duration = Duration::from_secs(60);

#[derive(Debug, Deserialize)]
struct Manifest {
    plugin: PluginSection,
    #[serde(default)]
    permissions: Permissions,
    #[serde(default)]
    tools: Vec<ManifestTool>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginToolInfo {
    pub plugin_id: String,
    pub plugin_name: String,
    pub name: String,
    pub full_name: String,
    pub description: String,
    pub confirm: bool,
    pub parameters: serde_json::Value,
    pub kind: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginExecutionResult {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: Option<i32>,
}

pub fn dir(app: &AppHandle) -> AppResult<PathBuf> {
    let path =
        app.path().app_data_dir().map_err(|error| AppError::InvalidPath(error.to_string()))?.join("plugins");
    std::fs::create_dir_all(&path)?;
    Ok(path)
}

fn safe_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 80
        && value.chars().all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
}

/// Résout le module WASM déclaré par un manifeste, en garantissant qu'il reste
/// dans le dossier du plugin.
///
/// `plugin_dir.join(entry)` suivi de `starts_with(plugin_dir)` ne suffit PAS :
/// `Path::starts_with` compare composant par composant sans normaliser, donc
/// `<plugin>/../../autre.wasm` commence bel et bien par `<plugin>` et passait
/// le contrôle — un manifeste pouvait ainsi faire exécuter n'importe quel
/// module de la machine, hors du dossier que l'utilisateur a installé et
/// inspecté. On canonicalise donc réellement les deux côtés avant de comparer,
/// même logique que `workspace::resolve_in_workspace`.
fn resolve_plugin_entry(plugin_dir: &Path, entry: &str) -> AppResult<PathBuf> {
    let invalid = || AppError::InvalidPath("module WASM invalide".to_string());
    // Un `entry` absolu remplacerait entièrement le chemin joint.
    if entry.trim().is_empty() || Path::new(entry).is_absolute() {
        return Err(invalid());
    }
    let base = dunce::canonicalize(plugin_dir).map_err(|_| invalid())?;
    let module = dunce::canonicalize(base.join(entry)).map_err(|_| invalid())?;
    if !module.starts_with(&base) || !module.is_file() {
        return Err(invalid());
    }
    Ok(module)
}

fn load_manifest(path: &Path) -> AppResult<Manifest> {
    toml::from_str(&std::fs::read_to_string(path)?)
        .map_err(|error| AppError::Validation(format!("manifest plugin invalide: {error}")))
}

fn manifests(app: &AppHandle) -> AppResult<Vec<(PathBuf, Manifest)>> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir(app)?)? {
        let entry = entry?;
        let manifest_path = entry.path().join("plugin.toml");
        if !manifest_path.is_file() {
            continue;
        }
        let manifest = load_manifest(&manifest_path)?;
        if !safe_id(&manifest.plugin.id) {
            return Err(AppError::Validation("id de plugin invalide".to_string()));
        }
        found.push((entry.path(), manifest));
    }
    Ok(found)
}

pub fn list(app: &AppHandle) -> AppResult<Vec<PluginToolInfo>> {
    let mut tools = Vec::new();
    for (_, manifest) in manifests(app)? {
        for tool in manifest.tools {
            if !safe_id(&tool.name) {
                continue;
            }
            tools.push(PluginToolInfo {
                plugin_id: manifest.plugin.id.clone(),
                plugin_name: manifest.plugin.name.clone(),
                // Les noms de fonctions OpenAI n'acceptent pas les deux-points.
                // Une forme ASCII stable conserve la provenance sans faire
                // rejeter la requete par les fournisseurs compatibles.
                full_name: format!("plugin__{}__{}", manifest.plugin.id, tool.name),
                name: tool.name,
                description: tool.description,
                // Le manifeste ne peut jamais s'auto-autoriser une execution
                // native. L'utilisateur confirme chaque invocation.
                confirm: true,
                parameters: tool.parameters,
                kind: manifest.plugin.kind.clone(),
            });
        }
    }
    Ok(tools)
}

fn scalar(value: &serde_json::Value) -> Option<String> {
    match value {
        serde_json::Value::String(value) => Some(value.clone()),
        serde_json::Value::Number(value) => Some(value.to_string()),
        serde_json::Value::Bool(value) => Some(value.to_string()),
        _ => None,
    }
}

fn substitute(template: &str, args: &HashMap<String, serde_json::Value>) -> AppResult<String> {
    let mut output = template.to_string();
    for (key, value) in args {
        if let Some(value) = scalar(value) {
            output = output.replace(&format!("{{{key}}}"), &value);
        }
    }
    if output.contains('{') || output.contains('}') {
        return Err(AppError::Validation(format!("paramètre de plugin manquant dans '{template}'")));
    }
    Ok(output)
}

pub async fn execute(
    app: &AppHandle,
    full_name: &str,
    args: HashMap<String, serde_json::Value>,
) -> AppResult<PluginExecutionResult> {
    let parts: Vec<&str> = full_name.split("__").collect();
    if parts.len() != 3 || parts[0] != "plugin" {
        return Err(AppError::Validation("nom d'outil plugin invalide".to_string()));
    }
    for (plugin_dir, manifest) in manifests(app)? {
        if manifest.plugin.id != parts[1] {
            continue;
        }
        let tool = manifest
            .tools
            .iter()
            .find(|tool| tool.name == parts[2])
            .ok_or_else(|| AppError::Validation("outil plugin introuvable".to_string()))?;
        let mut command = if manifest.plugin.kind == "wasm" {
            let entry = manifest
                .plugin
                .entry
                .as_deref()
                .ok_or_else(|| AppError::Validation("entry WASM manquant".to_string()))?;
            let module = resolve_plugin_entry(&plugin_dir, entry)?;
            let mut command = Command::new("wasmtime");
            command.arg(module).arg(&tool.name).arg(serde_json::to_string(&args)?);
            command
        } else {
            if tool.command.is_empty() {
                return Err(AppError::Validation("commande plugin vide".to_string()));
            }
            let executable = substitute(&tool.command[0], &args)?;
            if !manifest.permissions.shell.iter().any(|allowed| allowed == &executable) {
                return Err(AppError::Validation(format!(
                    "exécutable non autorisé par le manifeste: {executable}"
                )));
            }
            let mut command = Command::new(executable);
            for argument in tool.command.iter().skip(1) {
                command.arg(substitute(argument, &args)?);
            }
            command
        };
        command.current_dir(plugin_dir).kill_on_drop(true).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = command.spawn()?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| AppError::ProviderResponse("stdout plugin indisponible".to_string()))?;
        let stderr = child
            .stderr
            .take()
            .ok_or_else(|| AppError::ProviderResponse("stderr plugin indisponible".to_string()))?;
        let operation = async move {
            let read_stdout = async move {
                let mut bytes = Vec::new();
                stdout.take((MAX_OUTPUT_BYTES + 1) as u64).read_to_end(&mut bytes).await?;
                Ok::<_, std::io::Error>(bytes)
            };
            let read_stderr = async move {
                let mut bytes = Vec::new();
                stderr.take((MAX_OUTPUT_BYTES + 1) as u64).read_to_end(&mut bytes).await?;
                Ok::<_, std::io::Error>(bytes)
            };
            let (stdout, stderr, status) = tokio::join!(read_stdout, read_stderr, child.wait());
            Ok::<_, AppError>((stdout?, stderr?, status?))
        };
        let (mut stdout, mut stderr, status) = timeout(PLUGIN_TIMEOUT, operation)
            .await
            .map_err(|_| AppError::ProviderResponse("plugin interrompu apres 60 secondes".to_string()))??;
        let stdout_truncated = stdout.len() > MAX_OUTPUT_BYTES;
        let stderr_truncated = stderr.len() > MAX_OUTPUT_BYTES;
        stdout.truncate(MAX_OUTPUT_BYTES);
        stderr.truncate(MAX_OUTPUT_BYTES);
        let mut stdout = String::from_utf8_lossy(&stdout).to_string();
        let mut stderr = String::from_utf8_lossy(&stderr).to_string();
        if stdout_truncated {
            stdout.push_str("\n[sortie plugin tronquee]");
        }
        if stderr_truncated {
            stderr.push_str("\n[stderr plugin tronquee]");
        }
        return Ok(PluginExecutionResult { stdout, stderr, exit_code: status.code() });
    }
    Err(AppError::Validation("plugin introuvable".to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plugin_ids_reject_path_characters() {
        assert!(safe_id("git-tools"));
        assert!(!safe_id("../evil"));
        assert!(!safe_id("a/b"));
    }

    #[test]
    fn wasm_entry_cannot_escape_the_plugin_directory() {
        let sandbox = tempfile::tempdir().unwrap();
        let plugin_dir = sandbox.path().join("plugins").join("demo");
        std::fs::create_dir_all(&plugin_dir).unwrap();
        std::fs::write(plugin_dir.join("tool.wasm"), b"\0asm").unwrap();
        // Module réel, hors du dossier du plugin : la cible que `..` visait.
        std::fs::write(sandbox.path().join("outside.wasm"), b"\0asm").unwrap();

        assert!(resolve_plugin_entry(&plugin_dir, "tool.wasm").is_ok());
        // Régression : `starts_with` lexical acceptait ce chemin, parce que
        // `<plugin>/..` commence littéralement par `<plugin>`.
        assert!(resolve_plugin_entry(&plugin_dir, "../../outside.wasm").is_err());
        assert!(resolve_plugin_entry(&plugin_dir, "").is_err());
        assert!(resolve_plugin_entry(&plugin_dir, "manquant.wasm").is_err());
    }

    #[test]
    fn substitution_only_accepts_complete_scalar_parameters() {
        let mut args = HashMap::new();
        args.insert("name".to_string(), serde_json::json!("demo"));
        assert_eq!(substitute("prefix-{name}", &args).unwrap(), "prefix-demo");
        assert!(substitute("{missing}", &args).is_err());
    }
}
