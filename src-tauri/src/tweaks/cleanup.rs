use crate::error::{AppError, AppResult};
use serde::Serialize;
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupTarget {
    pub id: String,
    pub name: String,
    pub description: String,
    pub paths: Vec<String>,
    pub size_bytes: u64,
    pub file_count: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupRunResult {
    pub freed_bytes: u64,
    pub per_target: Vec<CleanupTarget>,
}

#[derive(Debug, Clone)]
struct TargetDef {
    id: &'static str,
    name: &'static str,
    description: &'static str,
    paths: Vec<PathBuf>,
}

fn definitions() -> Vec<TargetDef> {
    let local = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Users\Default\AppData\Local"));
    let temp = std::env::var_os("TEMP")
        .map(PathBuf::from)
        .unwrap_or_else(|| local.join("Temp"));

    vec![
        TargetDef {
            id: "windows_temp",
            name: "Windows Temp",
            description: "Системный Temp.",
            paths: vec![PathBuf::from(r"C:\Windows\Temp")],
        },
        TargetDef {
            id: "user_temp",
            name: "Пользовательский Temp",
            description: "Папка Temp текущего пользователя.",
            paths: vec![temp],
        },
        TargetDef {
            id: "dx_shader_cache",
            name: "Кэш шейдеров DirectX",
            description: "D3DSCache. Пересоберётся при следующем запуске игр.",
            paths: vec![
                local.join("D3DSCache"),
                PathBuf::from(r"C:\Windows\System32\DirectX\ShaderCache"),
            ],
        },
    ]
}

pub fn report() -> Vec<CleanupTarget> {
    definitions()
        .into_iter()
        .map(|def| {
            let mut size = 0u64;
            let mut count = 0usize;
            for path in &def.paths {
                let (s, c) = scan(path);
                size += s;
                count += c;
            }
            CleanupTarget {
                id: def.id.into(),
                name: def.name.into(),
                description: def.description.into(),
                paths: def.paths.iter().map(|p| p.display().to_string()).collect(),
                size_bytes: size,
                file_count: count,
            }
        })
        .collect()
}

pub fn run(ids: &[String]) -> AppResult<CleanupRunResult> {
    let selected: HashSet<&str> = ids.iter().map(String::as_str).collect();
    let mut errors = Vec::new();

    let per_target: Vec<CleanupTarget> = definitions()
        .into_iter()
        .filter(|def| selected.contains(def.id))
        .map(|def| {
            let mut freed = 0u64;
            let mut removed = 0usize;
            for path in &def.paths {
                match sweep(path) {
                    Ok((bytes, files)) => {
                        freed += bytes;
                        removed += files;
                    }
                    Err(error) => errors.push(format!("{}: {error}", path.display())),
                }
            }
            CleanupTarget {
                id: def.id.into(),
                name: def.name.into(),
                description: def.description.into(),
                paths: def.paths.iter().map(|p| p.display().to_string()).collect(),
                size_bytes: freed,
                file_count: removed,
            }
        })
        .collect();

    if !errors.is_empty() {
        return Err(AppError::new(errors.join("\n")));
    }
    if per_target.is_empty() {
        return Err(AppError::new("Категории не выбраны."));
    }

    let total = per_target.iter().map(|t| t.size_bytes).sum();
    Ok(CleanupRunResult {
        freed_bytes: total,
        per_target,
    })
}

fn scan(path: &Path) -> (u64, usize) {
    let mut size = 0u64;
    let mut count = 0usize;
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            match entry.file_type() {
                Ok(kind) if kind.is_dir() => {
                    let (s, c) = scan(&entry.path());
                    size += s;
                    count += c;
                }
                Ok(_) => {
                    if let Ok(meta) = entry.metadata() {
                        size += meta.len();
                        count += 1;
                    }
                }
                Err(_) => {}
            }
        }
    }
    (size, count)
}

/// Удаляет содержимое каталога, оставляя сам каталог (и его права) на месте.
fn sweep(path: &Path) -> AppResult<(u64, usize)> {
    let mut freed = 0u64;
    let mut removed = 0usize;

    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok((0, 0)),
        Err(error) => return Err(error.into()),
    };

    for entry in entries.flatten() {
        let entry_path = entry.path();
        match entry.file_type() {
            Ok(kind) if kind.is_dir() => {
                // Занятые системой файлы пропускаем, не прерывая всю очистку.
                if let Ok((bytes, files)) = sweep(&entry_path) {
                    freed += bytes;
                    removed += files;
                    let _ = fs::remove_dir(&entry_path);
                }
            }
            Ok(_) => {
                if let Ok(meta) = entry.metadata() {
                    if fs::remove_file(&entry_path).is_ok() {
                        freed += meta.len();
                        removed += 1;
                    }
                }
            }
            Err(_) => {}
        }
    }

    Ok((freed, removed))
}
