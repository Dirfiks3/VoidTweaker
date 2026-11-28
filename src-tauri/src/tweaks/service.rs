use crate::{
    error::{AppError, AppResult},
    tweaks::{backup::{BackupEntry, BackupStore, OriginalValue}, process},
};

#[derive(Debug, Clone)]
pub struct ServiceState {
    pub exists: bool,
    /// `auto` | `demand` | `disabled` | `unknown`
    pub start_type: String,
    pub running: bool,
}

pub fn query(name: &str) -> AppResult<ServiceState> {
    let config = process::run_relaxed("sc.exe", &["qc", name])?;
    let lower = config.to_ascii_lowercase();

    if lower.contains("failed 1060") || lower.contains("does not exist") || lower.contains("не существует") {
        return Ok(ServiceState {
            exists: false,
            start_type: "unknown".into(),
            running: false,
        });
    }

    let start_type = normalize_start_type(
        process::field_value(&config, "START_TYPE")
            .or_else(|| process::field_value(&config, "Тип запуска"))
            .as_deref(),
    );

    let status = process::run_relaxed("sc.exe", &["query", name])?;
    let state_value = process::field_value(&status, "STATE")
        .or_else(|| process::field_value(&status, "Состояние"))
        .unwrap_or_default();

    Ok(ServiceState {
        exists: true,
        start_type,
        running: state_value == "4" || state_value.to_ascii_uppercase().contains("RUNNING"),
    })
}

fn normalize_start_type(raw: Option<&str>) -> String {
    match raw.unwrap_or("").to_ascii_uppercase().as_str() {
        "2" | "AUTO" | "AUTO_START" => "auto".into(),
        "3" | "DEMAND" | "MANUAL" => "demand".into(),
        "4" | "DISABLED" => "disabled".into(),
        _ => "unknown".into(),
    }
}

fn sc_mode(start_type: &str) -> &'static str {
    match start_type {
        "auto" => "auto",
        "demand" => "demand",
        _ => "disabled",
    }
}

pub fn set_start_type(name: &str, start_type: &str) -> AppResult<()> {
    let output = process::run_relaxed("sc.exe", &["config", name, "start=", sc_mode(start_type)])?;
    if output.to_ascii_lowercase().contains("failed 5") {
        Err(AppError::new(
            "Доступ запрещён. Нужен администратор.",
        ))
    } else {
        Ok(())
    }
}

pub fn stop(name: &str) -> AppResult<()> {
    // 1052 (уже остановлен) и 1060 (нет сервиса). Допустимые исходы.
    process::run_relaxed("sc.exe", &["stop", name])?;
    Ok(())
}

pub fn start(name: &str) -> AppResult<()> {
    // 1056 (уже запущен). Допустимый исход.
    process::run_relaxed("sc.exe", &["start", name])?;
    Ok(())
}

pub fn disable_with_backup(
    backup: &mut BackupStore,
    tweak_id: &str,
    name: &str,
) -> AppResult<()> {
    let state = query(name)?;
    if !state.exists {
        return Ok(());
    }

    backup.record(
        tweak_id,
        &format!("service://{name}"),
        OriginalValue::Service {
            start_type: if state.start_type == "unknown" {
                "auto".into()
            } else {
                state.start_type
            },
            running: state.running,
        },
    )?;

    set_start_type(name, "disabled")?;
    stop(name)?;
    Ok(())
}

pub fn restore(entry: &BackupEntry) -> AppResult<()> {
    let OriginalValue::Service { start_type, running } = &entry.original else {
        return Err(AppError::new("Бэкап службы не найден."));
    };

    let name = entry
        .resource
        .strip_prefix("service://")
        .ok_or_else(|| AppError::new("Ресурс службы неверный."))?;

    set_start_type(name, start_type)?;
    if *running {
        start(name)?;
    } else {
        stop(name)?;
    }
    Ok(())
}
