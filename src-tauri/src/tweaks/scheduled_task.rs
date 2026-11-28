use crate::{
    error::AppResult,
    tweaks::{backup::{BackupStore, OriginalValue}, process},
};

const SCHTASKS: &str = "schtasks.exe";

#[derive(Debug, Clone)]
pub struct TaskState {
    pub exists: bool,
    pub enabled: bool,
}

/// XML-вывод `schtasks /query` не локализуется, в отличие от табличного.
pub fn query(name: &str) -> AppResult<TaskState> {
    let xml = process::run_relaxed(SCHTASKS, &["/query", "/tn", name, "/xml"])?;
    Ok(TaskState {
        exists: xml.contains("<Task"),
        enabled: xml.contains("<Enabled>true</Enabled>"),
    })
}

pub fn disable(name: &str) -> AppResult<()> {
    process::run(SCHTASKS, &["/change", "/tn", name, "/disable"])?;
    Ok(())
}

pub fn enable(name: &str) -> AppResult<()> {
    process::run(SCHTASKS, &["/change", "/tn", name, "/enable"])?;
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
        &format!("task://{name}"),
        OriginalValue::ScheduledTask {
            name: name.to_string(),
            enabled: state.enabled,
        },
    )?;

    if state.enabled {
        disable(name)?;
    }
    Ok(())
}
