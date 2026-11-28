use crate::{
    error::{AppError, AppResult},
    tweaks::{backup::{BackupEntry, BackupStore, OriginalValue}, process},
};

/// Well-known GUID схемы «Максимальная производительность».
pub const ULTIMATE_GUID: &str = "e9a42b02-d5df-448d-aa00-03f14749eb61";
const RESOURCE: &str = "power://active-scheme";

pub fn active_guid() -> AppResult<Option<String>> {
    let output = process::run("powercfg.exe", &["/getactivescheme"])?;
    Ok(process::extract_guid(&output))
}

pub fn is_applied() -> bool {
    active_guid()
        .ok()
        .flatten()
        .map(|guid| guid.eq_ignore_ascii_case(ULTIMATE_GUID))
        .unwrap_or(false)
}

pub fn apply(backup: &mut BackupStore, tweak_id: &str) -> AppResult<()> {
    let current = active_guid()?.unwrap_or_default();
    backup.record(
        tweak_id,
        RESOURCE,
        OriginalValue::PowerScheme { guid: current },
    )?;

    // На некоторых сборках схема скрыта. Создаём дубликат, если её нет в списке.
    let list = process::run_relaxed("powercfg.exe", &["/list"])?;
    if !list.to_ascii_lowercase().contains(ULTIMATE_GUID) {
        process::run_relaxed("powercfg.exe", &["-duplicatescheme", ULTIMATE_GUID])?;
    }

    process::run("powercfg.exe", &["/setactive", ULTIMATE_GUID])?;
    Ok(())
}

pub fn restore(entry: &BackupEntry) -> AppResult<()> {
    let OriginalValue::PowerScheme { guid } = &entry.original else {
        return Err(AppError::new("Бэкап схемы питания не найден."));
    };

    if guid.is_empty() {
        return Err(AppError::new(
            "Исходная схема питания не сохранена. Восстановление вручную.",
        ));
    }

    set_active(guid)
}

pub fn set_active(guid: &str) -> AppResult<()> {
    process::run("powercfg.exe", &["/setactive", guid]).map(|_| ())
}
