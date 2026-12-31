use crate::models::{AppConfig, RepoConfig, WindowBounds};
use crate::secrets::{self, GITHUB_TOKEN_TARGET, GITLAB_TOKEN_TARGET};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

const CONFIG_FILE_NAME: &str = "config.json";

/// Estrutura salva em `config.json`.
/// Os tokens NUNCA são serializados neste arquivo — ficam no Gerenciador de Credenciais do Windows.
/// Os campos `github_token` e `gitlab_token` existem aqui apenas para migração automática de versões antigas.
#[derive(Debug, Default, Serialize, Deserialize)]
struct PersistedConfig {
    #[serde(default, skip_serializing)]
    github_token: String,
    #[serde(default, skip_serializing)]
    gitlab_token: String,
    #[serde(default = "default_refresh_minutes")]
    refresh_interval_minutes: u64,
    #[serde(default)]
    merged_only_configured_repos: bool,
    #[serde(default = "default_true")]
    pinned_to_desktop: bool,
    #[serde(default)]
    start_with_windows: bool,
    #[serde(default)]
    repos: Vec<RepoConfig>,
    #[serde(default)]
    window_bounds: Option<WindowBounds>,
}

fn default_refresh_minutes() -> u64 {
    5
}

fn default_true() -> bool {
    true
}

impl From<&AppConfig> for PersistedConfig {
    fn from(cfg: &AppConfig) -> Self {
        Self {
            github_token: String::new(),
            gitlab_token: String::new(),
            refresh_interval_minutes: cfg.refresh_interval_minutes,
            merged_only_configured_repos: cfg.merged_only_configured_repos,
            pinned_to_desktop: cfg.pinned_to_desktop,
            start_with_windows: cfg.start_with_windows,
            repos: cfg.repos.clone(),
            window_bounds: cfg.window_bounds.clone(),
        }
    }
}

/// Retorna o caminho do arquivo de configuração local do app (em `%APPDATA%` no Windows).
pub fn config_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|e| format!("Não foi possível localizar o diretório de configuração: {e}"))?;
    Ok(dir.join(CONFIG_FILE_NAME))
}

fn write_persisted_json(app: &AppHandle, persisted: &PersistedConfig) -> Result<(), String> {
    let path = config_path(app)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Erro ao criar pasta de configuração: {e}"))?;
    }

    let json = serde_json::to_string_pretty(persisted)
        .map_err(|e| format!("Erro ao serializar configuração: {e}"))?;

    fs::write(&path, json).map_err(|e| format!("Erro ao salvar configuração em disco: {e}"))
}

/// Carrega preferências do `config.json` e tokens do Gerenciador de Credenciais do Windows.
/// Se encontrar tokens antigos em texto puro no JSON, migra automaticamente para o Cofre do Windows.
pub fn load_config(app: &AppHandle) -> AppConfig {
    let persisted = config_path(app)
        .ok()
        .filter(|p| p.exists())
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|content| serde_json::from_str::<PersistedConfig>(&content).ok())
        .unwrap_or_else(|| PersistedConfig {
            refresh_interval_minutes: default_refresh_minutes(),
            pinned_to_desktop: true,
            ..PersistedConfig::default()
        });

    let mut migrated_legacy = false;

    let github_token = match secrets::get_secret(GITHUB_TOKEN_TARGET).ok().flatten() {
        Some(t) if !t.trim().is_empty() => t,
        _ if !persisted.github_token.trim().is_empty() => {
            if secrets::set_secret(GITHUB_TOKEN_TARGET, "github", &persisted.github_token).is_ok() {
                migrated_legacy = true;
            }
            persisted.github_token.clone()
        }
        _ => String::new(),
    };

    let gitlab_token = match secrets::get_secret(GITLAB_TOKEN_TARGET).ok().flatten() {
        Some(t) if !t.trim().is_empty() => t,
        _ if !persisted.gitlab_token.trim().is_empty() => {
            if secrets::set_secret(GITLAB_TOKEN_TARGET, "gitlab", &persisted.gitlab_token).is_ok() {
                migrated_legacy = true;
            }
            persisted.gitlab_token.clone()
        }
        _ => String::new(),
    };

    // Reescreve o config.json sem os tokens legados caso tenha havido migração
    if migrated_legacy || !persisted.github_token.is_empty() || !persisted.gitlab_token.is_empty() {
        let _ = write_persisted_json(app, &persisted);
    }

    AppConfig {
        github_token,
        gitlab_token,
        refresh_interval_minutes: persisted.refresh_interval_minutes.max(1),
        merged_only_configured_repos: persisted.merged_only_configured_repos,
        pinned_to_desktop: persisted.pinned_to_desktop,
        start_with_windows: persisted.start_with_windows,
        repos: persisted.repos,
        window_bounds: persisted.window_bounds,
    }
}

/// Salva os tokens no Gerenciador de Credenciais do Windows e as demais preferências em `config.json`.
pub fn save_config(app: &AppHandle, config: &AppConfig) -> Result<(), String> {
    secrets::set_secret(GITHUB_TOKEN_TARGET, "github", &config.github_token)?;
    secrets::set_secret(GITLAB_TOKEN_TARGET, "gitlab", &config.gitlab_token)?;

    let persisted = PersistedConfig::from(config);
    write_persisted_json(app, &persisted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persisted_config_never_serializes_tokens() {
        let cfg = AppConfig {
            github_token: "ghp_super_secret".into(),
            gitlab_token: "glpat_super_secret".into(),
            ..AppConfig::default()
        };

        let persisted = PersistedConfig::from(&cfg);
        let json = serde_json::to_string(&persisted).unwrap();

        assert!(!json.contains("ghp_super_secret"));
        assert!(!json.contains("glpat_super_secret"));
        assert!(!json.contains("github_token"));
        assert!(!json.contains("gitlab_token"));
    }
}
