//! Donnees produit locales partagees par les surfaces avancees de PinLLM.
//!
//! Ce store est volontairement derriere un contrat type. Le desktop local
//! persiste aujourd'hui un JSON atomique, tandis qu'une edition Team pourra
//! brancher une base tenant-aware sans changer les composants React.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::error::{AppError, AppResult};

const FORMAT_VERSION: u32 = 1;
const MAX_ITEMS: usize = 2_000;
const MAX_TEXT_BYTES: usize = 2 * 1024 * 1024;

fn default_true() -> bool {
    true
}

fn default_currency() -> String {
    "USD".to_string()
}

fn default_warning_threshold() -> u8 {
    80
}

fn default_quality_target() -> u8 {
    85
}

fn default_privacy_mode() -> String {
    "local".to_string()
}

fn default_near_limit_behavior() -> String {
    "preferCheap".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContextItem {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub content: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub workspace_ids: Vec<String>,
    #[serde(default)]
    pub assistant_ids: Vec<String>,
    #[serde(default)]
    pub source_trust: String,
    #[serde(default)]
    pub created_at: u64,
    #[serde(default)]
    pub updated_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillDefinition {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub system_prompt: String,
    #[serde(default)]
    pub instructions: String,
    #[serde(default)]
    pub tools: Vec<String>,
    #[serde(default)]
    pub mcp_server_ids: Vec<String>,
    #[serde(default)]
    pub context_item_ids: Vec<String>,
    #[serde(default)]
    pub recommended_provider: Option<String>,
    #[serde(default)]
    pub recommended_model: Option<String>,
    #[serde(default)]
    pub recommended_routing_profile: Option<String>,
    #[serde(default)]
    pub fallbacks: Vec<String>,
    #[serde(default)]
    pub temperature: Option<f32>,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub created_at: u64,
    #[serde(default)]
    pub updated_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpServerDefinition {
    pub id: String,
    pub name: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub transport: String,
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub url: Option<String>,
    /// References vers le trousseau natif, jamais des valeurs de secrets.
    #[serde(default)]
    pub credential_refs: BTreeMap<String, String>,
    #[serde(default)]
    pub permissions: Vec<String>,
    #[serde(default)]
    pub workspace_ids: Vec<String>,
    #[serde(default)]
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspacePolicy {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub root: Option<String>,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub allowed_providers: Vec<String>,
    #[serde(default)]
    pub allowed_models: Vec<String>,
    #[serde(default)]
    pub skill_ids: Vec<String>,
    #[serde(default)]
    pub mcp_server_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BudgetPolicy {
    #[serde(default = "default_currency")]
    pub currency: String,
    #[serde(default)]
    pub monthly_global: Option<f64>,
    #[serde(default)]
    pub provider_limits: BTreeMap<String, f64>,
    #[serde(default)]
    pub workspace_limits: BTreeMap<String, f64>,
    #[serde(default)]
    pub model_limits: BTreeMap<String, f64>,
    #[serde(default)]
    pub per_request_limit: Option<f64>,
    #[serde(default = "default_warning_threshold")]
    pub warning_threshold_pct: u8,
    #[serde(default = "default_near_limit_behavior")]
    pub near_limit_behavior: String,
    #[serde(default = "default_quality_target")]
    pub minimum_quality_target: u8,
}

impl Default for BudgetPolicy {
    fn default() -> Self {
        Self {
            currency: default_currency(),
            monthly_global: None,
            provider_limits: BTreeMap::new(),
            workspace_limits: BTreeMap::new(),
            model_limits: BTreeMap::new(),
            per_request_limit: None,
            warning_threshold_pct: default_warning_threshold(),
            near_limit_behavior: default_near_limit_behavior(),
            minimum_quality_target: default_quality_target(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductData {
    #[serde(default = "format_version")]
    pub format_version: u32,
    #[serde(default)]
    pub context_items: Vec<ContextItem>,
    #[serde(default)]
    pub skills: Vec<SkillDefinition>,
    #[serde(default)]
    pub mcp_servers: Vec<McpServerDefinition>,
    #[serde(default)]
    pub workspaces: Vec<WorkspacePolicy>,
    #[serde(default)]
    pub budget_policy: BudgetPolicy,
    #[serde(default = "default_privacy_mode")]
    pub privacy_mode: String,
}

fn format_version() -> u32 {
    FORMAT_VERSION
}

impl Default for ProductData {
    fn default() -> Self {
        Self {
            format_version: FORMAT_VERSION,
            context_items: Vec::new(),
            skills: Vec::new(),
            mcp_servers: Vec::new(),
            workspaces: Vec::new(),
            budget_policy: BudgetPolicy::default(),
            privacy_mode: default_privacy_mode(),
        }
    }
}

fn product_data_path(app: &AppHandle) -> AppResult<PathBuf> {
    let dir = app.path().app_data_dir().map_err(|error| AppError::InvalidPath(error.to_string()))?;
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join("product-data.json"))
}

fn validate_id(id: &str) -> AppResult<()> {
    if id.is_empty()
        || id.len() > 128
        || !id.chars().all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
    {
        return Err(AppError::Validation(format!("identifiant produit invalide: {id}")));
    }
    Ok(())
}

pub(crate) fn validate(data: &ProductData) -> AppResult<()> {
    if data.format_version != FORMAT_VERSION {
        return Err(AppError::Validation("version de donnees produit non prise en charge".to_string()));
    }
    if data.context_items.len() > MAX_ITEMS
        || data.skills.len() > MAX_ITEMS
        || data.mcp_servers.len() > MAX_ITEMS
        || data.workspaces.len() > MAX_ITEMS
    {
        return Err(AppError::Validation("trop d'elements dans les donnees produit".to_string()));
    }
    for item in &data.context_items {
        validate_id(&item.id)?;
        if item.title.trim().is_empty() || item.content.len() > MAX_TEXT_BYTES {
            return Err(AppError::Validation("element de contexte invalide ou trop volumineux".to_string()));
        }
    }
    for skill in &data.skills {
        validate_id(&skill.id)?;
        if skill.name.trim().is_empty()
            || skill.system_prompt.len().saturating_add(skill.instructions.len()) > MAX_TEXT_BYTES
        {
            return Err(AppError::Validation("skill invalide ou trop volumineuse".to_string()));
        }
    }
    for server in &data.mcp_servers {
        validate_id(&server.id)?;
        if server.name.trim().is_empty() || !matches!(server.transport.as_str(), "stdio" | "http") {
            return Err(AppError::Validation("serveur MCP invalide".to_string()));
        }
        if server.transport == "http" {
            let url = server.url.as_deref().unwrap_or_default();
            let parsed =
                url::Url::parse(url).map_err(|_| AppError::Validation("URL MCP invalide".to_string()))?;
            if !matches!(parsed.scheme(), "http" | "https") {
                return Err(AppError::Validation("le transport MCP HTTP exige une URL http(s)".to_string()));
            }
        }
    }
    for workspace in &data.workspaces {
        validate_id(&workspace.id)?;
        if workspace.name.trim().is_empty()
            || !matches!(workspace.role.as_str(), "owner" | "admin" | "member" | "viewer")
        {
            return Err(AppError::Validation("politique de workspace invalide".to_string()));
        }
    }
    let budget = &data.budget_policy;
    if budget.minimum_quality_target > 100
        || budget.warning_threshold_pct > 100
        || budget.monthly_global.is_some_and(|value| !value.is_finite() || value <= 0.0)
        || budget.per_request_limit.is_some_and(|value| !value.is_finite() || value <= 0.0)
    {
        return Err(AppError::Validation("politique de budget invalide".to_string()));
    }
    if !matches!(data.privacy_mode.as_str(), "cloud" | "private" | "local") {
        return Err(AppError::Validation("mode de confidentialite invalide".to_string()));
    }
    Ok(())
}

pub fn load(app: &AppHandle) -> AppResult<ProductData> {
    let path = product_data_path(app)?;
    if !path.exists() {
        return Ok(ProductData::default());
    }
    let raw = std::fs::read_to_string(&path)?;
    if raw.trim().is_empty() {
        return Ok(ProductData::default());
    }
    let data: ProductData = match serde_json::from_str(&raw) {
        Ok(data) => data,
        Err(_) => {
            let _ = std::fs::rename(&path, path.with_extension("json.bak"));
            return Ok(ProductData::default());
        }
    };
    validate(&data)?;
    Ok(data)
}

pub fn save(app: &AppHandle, data: &ProductData) -> AppResult<()> {
    validate(data)?;
    let path = product_data_path(app)?;
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, serde_json::to_string_pretty(data)?)?;
    std::fs::rename(temporary, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_secret_like_mcp_transport_values_and_bad_ids() {
        let mut data = ProductData::default();
        data.mcp_servers.push(McpServerDefinition {
            id: "../escape".to_string(),
            name: "Bad".to_string(),
            enabled: true,
            transport: "socket".to_string(),
            command: None,
            args: Vec::new(),
            url: None,
            credential_refs: BTreeMap::new(),
            permissions: Vec::new(),
            workspace_ids: Vec::new(),
            status: String::new(),
        });
        assert!(validate(&data).is_err());
    }

    #[test]
    fn default_product_data_is_valid() {
        assert!(validate(&ProductData::default()).is_ok());
    }
}
