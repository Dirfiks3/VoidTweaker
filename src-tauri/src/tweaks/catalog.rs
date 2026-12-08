use serde::Serialize;

/// Что твик трогает. UI показывает это вместо оценочных бейджей.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TweakMeta {
    pub id: &'static str,
    pub tab: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    /// `registry` | `service` | `netsh` | `task` | `power` | `dns` | `command` | `file`
    pub kind: &'static str,
    /// `toggle` | `select`
    pub control: &'static str,
    pub requires_reboot: bool,
}

#[cfg(windows)]
#[path = "catalog_windows.rs"]
mod platform;

#[cfg(not(windows))]
#[path = "catalog_linux.rs"]
mod platform;

pub fn all() -> Vec<TweakMeta> {
    platform::all()
}

pub fn find(id: &str) -> Option<&'static TweakMeta> {
    platform::find(id)
}
