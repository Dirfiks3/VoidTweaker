use crate::error::AppResult;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TweakStatus {
    pub id: String,
    pub enabled: bool,
    pub detail: Option<String>,
}

#[cfg(windows)]
#[path = "engine_windows.rs"]
mod platform;

#[cfg(not(windows))]
#[path = "engine_linux.rs"]
mod platform;

pub fn is_applied(id: &str) -> bool {
    platform::is_applied(id)
}

pub fn status_all() -> AppResult<Vec<TweakStatus>> {
    platform::status_all()
}

pub fn apply(id: &str) -> AppResult<()> {
    platform::apply(id)
}

pub fn set_dns(provider_id: &str) -> AppResult<()> {
    platform::set_dns(provider_id)
}

pub fn revert(id: &str) -> AppResult<()> {
    platform::revert(id)
}

pub fn revert_all() -> AppResult<()> {
    platform::revert_all()
}

pub fn backup_path() -> AppResult<std::path::PathBuf> {
    platform::backup_path()
}
