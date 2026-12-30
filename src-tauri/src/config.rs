use crate::models::AppConfig;
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

const CONFIG_FILE_NAME: &str = "config.json";

/// Retorna o caminho do arquivo de configuração local do app (em `%APPDATA%` no Windows).
pub fn config_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|e| format!("Não foi possível localizar o diretório de configuração: {e}"))?;
    Ok(dir.join(CONFIG_FILE_NAME))
}

/// Carrega a configuração do disco ou devolve a configuração padrão se ainda não existir.
pub fn load_config(app: &AppHandle) -> AppConfig {
    let Ok(path) = config_path(app) else {
        return AppConfig::default();
    };

    if !path.exists() {
        return AppConfig::default();
    }

    match fs::read_to_string(&path) {
        Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
        Err(_) => AppConfig::default(),
    }
}

/// Salva a configuração em formato JSON legível.
pub fn save_config(app: &AppHandle, config: &AppConfig) -> Result<(), String> {
    let path = config_path(app)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Erro ao criar pasta de configuração: {e}"))?;
    }

    let json = serde_json::to_string_pretty(config)
        .map_err(|e| format!("Erro ao serializar configuração: {e}"))?;

    fs::write(&path, json).map_err(|e| format!("Erro ao salvar configuração em disco: {e}"))
}
