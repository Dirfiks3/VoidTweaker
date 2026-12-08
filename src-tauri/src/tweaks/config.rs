use crate::error::{AppError, AppResult};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

/// Небольшой пользовательский профиль. Хранится отдельно от backup.json,
/// чтобы откат твиков не трогал имя и выбор версии Windows.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub onboarded: bool,
    /// `"10"` или `"11"`; пусто до первого входа.
    pub windows_version: String,
    pub nickname: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            onboarded: false,
            windows_version: String::new(),
            nickname: String::new(),
        }
    }
}

pub fn load() -> AppResult<AppConfig> {
    let path = config_path()?;
    match fs::read_to_string(path) {
        Ok(raw) => Ok(serde_json::from_str(&raw)?),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(AppConfig::default()),
        Err(error) => Err(error.into()),
    }
}

pub fn save(config: &AppConfig) -> AppResult<()> {
    let path = config_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, serde_json::to_string_pretty(config)?)?;
    Ok(())
}

fn config_path() -> AppResult<PathBuf> {
    Ok(app_data_dir()?.join("config.json"))
}

pub fn app_data_dir() -> AppResult<PathBuf> {
    #[cfg(windows)]
    {
        let local = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("USERPROFILE")
                    .map(|p| PathBuf::from(p).join("AppData").join("Local"))
            })
            .ok_or_else(|| AppError::new("%LOCALAPPDATA% не найден."))?;
        return Ok(local.join("VoidTweaker"));
    }
    #[cfg(not(windows))]
    {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .ok_or_else(|| AppError::new("Не найден HOME/XDG_CONFIG_HOME."))?;
        return Ok(base.join("voidtweaker"));
    }
}
