use crate::{
    error::{AppError, AppResult},
    tweaks::{backup::{BackupStore, OriginalValue}, process},
};

/// `netsh int tcp dump` печатает команды на английском независимо от локали Windows,
/// поэтому параметры можно разбирать без привязки к языку системы.
const NETSH: &str = "netsh.exe";

pub fn dump() -> AppResult<String> {
    process::run(NETSH, &["int", "tcp", "dump"])
}

pub fn setting(dump: &str, key: &str) -> Option<String> {
    let needle = format!("{key}=");
    for line in dump.lines() {
        let lower = line.to_ascii_lowercase();
        if let Some(pos) = lower.find(&needle) {
            let rest = &line[pos + needle.len()..];
            let value = rest
                .split(|c: char| c.is_whitespace() || c == ';' || c == '#')
                .next()
                .unwrap_or_default()
                .trim();
            if !value.is_empty() {
                return Some(value.to_ascii_lowercase());
            }
        }
    }
    None
}

pub fn current(key: &str) -> Option<String> {
    dump().ok().and_then(|text| setting(&text, key))
}

pub fn is_applied(key: &str, desired: &str) -> bool {
    current(key).as_deref() == Some(desired)
}

pub fn apply(
    backup: &mut BackupStore,
    tweak_id: &str,
    resource: &str,
    key: &str,
    desired: &str,
) -> AppResult<()> {
    let original = current(key).ok_or_else(|| {
        AppError::new(format!(
            "Параметр {key} не прочитан. netsh int tcp dump."
        ))
    })?;

    backup.record(
        tweak_id,
        resource,
        OriginalValue::Command {
            program: NETSH.to_string(),
            args: vec![
                "int".to_string(),
                "tcp".to_string(),
                "set".to_string(),
                "global".to_string(),
                format!("{key}={original}"),
            ],
        },
    )?;

    set(key, desired)
}

pub fn set(key: &str, value: &str) -> AppResult<()> {
    let argument = format!("{key}={value}");
    process::run(NETSH, &["int", "tcp", "set", "global", &argument])?;
    Ok(())
}
