use crate::error::{AppError, AppResult};
use std::process::{Command, Output};

/// Запуск системной утилиты без мигающего чёрного окна консоли.
pub fn run(program: &str, args: &[&str]) -> AppResult<String> {
    let output = spawn(program, args)?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(AppError::new(format!(
            "`{program}` завершился с кодом {}",
            if stderr.is_empty() {
                format!("exit code {:?}", output.status.code())
            } else {
                stderr
            }
        )));
    }
    Ok(stdout(&output))
}

/// Как `run`, но возвращает вывод даже при ненулевом exit code. Часто нужно
/// для `netsh`/`sc`, где часть операций уже выполнена.
pub fn run_relaxed(program: &str, args: &[&str]) -> AppResult<String> {
    let output = spawn(program, args)?;
    Ok(stdout(&output))
}

pub fn stdout(output: &Output) -> String {
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    if text.trim().is_empty() {
        text = String::from_utf8_lossy(&output.stderr).into_owned();
    }
    text
}

fn spawn(program: &str, args: &[&str]) -> AppResult<Output> {
    let mut command = Command::new(program);
    command.args(args);

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }

    command
        .output()
        .map_err(|e| AppError::new(format!("`{program}` не запустился. {e}")))
}

/// Первое число в строке перед заданной подстрокой (например, "23ms").
pub fn number_before(text: &str, marker: &str) -> Option<u32> {
    let pos = text.find(marker)?;
    let prefix = &text[..pos];
    prefix
        .split(|c: char| !c.is_ascii_digit())
        .filter(|part| !part.is_empty())
        .last()
        .and_then(|part| part.parse::<u32>().ok())
}

/// Первое число сразу после заданной подстроки (например, `Minimum = 12ms`).
pub fn number_after(text: &str, marker: &str) -> Option<u32> {
    let rest = text.find(marker).map(|pos| &text[pos + marker.len()..])?;
    rest.split(|c: char| !c.is_ascii_digit())
        .find(|part| !part.is_empty())
        .and_then(|part| part.parse::<u32>().ok())
}

/// Значение поля вида `START_TYPE : 2 AUTO_START` или `STATE : 4 RUNNING`.
pub fn field_value(text: &str, key: &str) -> Option<String> {
    for line in text.lines() {
        if let Some(pos) = line.find(key) {
            let rest = line[pos + key.len()..].trim_start_matches([' ', ':', '\t', '=']);
            if let Some(value) = rest.split_whitespace().next() {
                return Some(value.trim_matches(',').to_string());
            }
        }
    }
    None
}

/// Ищет GUID вида `xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx`.
pub fn extract_guid(text: &str) -> Option<String> {
    for (index, _) in text.char_indices() {
        if let Some(candidate) = text.get(index..index + 36) {
            let bytes = candidate.as_bytes();
            let dashes = [8, 13, 18, 23];
            let valid = dashes.iter().all(|i| bytes[*i] == b'-')
                && bytes
                    .iter()
                    .enumerate()
                    .all(|(i, b)| dashes.contains(&i) || b.is_ascii_hexdigit());
            if valid {
                return Some(candidate.to_ascii_lowercase());
            }
        }
    }
    None
}
