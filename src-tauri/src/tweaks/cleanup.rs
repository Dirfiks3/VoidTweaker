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
    #[allow(dead_code)]
    services: &'static [&'static str],
    #[allow(dead_code)]
    tasks: &'static [&'static str],
    #[allow(dead_code)]
    kill_processes: &'static [&'static str],
}

fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).map(PathBuf::from)
}

#[cfg(windows)]
fn definitions() -> Vec<TargetDef> {
    let local = env_path("LOCALAPPDATA").unwrap_or_else(|| PathBuf::from(r"C:\Users\Default\AppData\Local"));
    let roaming = env_path("APPDATA").unwrap_or_else(|| PathBuf::from(r"C:\Users\Default\AppData\Roaming"));
    let program_data = env_path("ProgramData").unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"));
    let program_files = env_path("ProgramFiles").unwrap_or_else(|| PathBuf::from(r"C:\Program Files"));
    let program_files_x86 =
        env_path("ProgramFiles(x86)").unwrap_or_else(|| PathBuf::from(r"C:\Program Files (x86)"));
    let temp = env_path("TEMP").unwrap_or_else(|| local.join("Temp"));

    vec![
        TargetDef { id: "windows_temp", name: "Windows Temp", description: "Системный Temp.", paths: vec![PathBuf::from(r"C:\Windows\Temp")], services: &[], tasks: &[], kill_processes: &[] },
        TargetDef { id: "user_temp", name: "Пользовательский Temp", description: "Папка Temp текущего пользователя.", paths: vec![temp], services: &[], tasks: &[], kill_processes: &[] },
        TargetDef { id: "dx_shader_cache", name: "Кэш шейдеров DirectX", description: "D3DSCache. Пересоберётся при следующем запуске игр.", paths: vec![local.join("D3DSCache"), PathBuf::from(r"C:\Windows\System32\DirectX\ShaderCache")], services: &[], tasks: &[], kill_processes: &[] },
        TargetDef {
            id: "yandex_cleanup",
            name: "Яндекс: остатки и сервисы",
            description: "Останавливает известные службы/задачи Яндекса и удаляет папки Yandex в AppData, ProgramData и Program Files. Перед запуском закройте продукты Яндекса.",
            paths: vec![local.join("Yandex"), roaming.join("Yandex"), program_data.join("Yandex"), program_files.join("Yandex"), program_files_x86.join("Yandex")],
            services: &["YandexBrowserService", "YandexBrowserElevationService", "YandexUpdaterService", "YandexDiskUpdater", "YandexDiskUpdaterService", "YaMouseService"],
            tasks: &[r"\Yandex\YandexBrowserUpdate", r"\Yandex\YandexDiskUpdate"],
            kill_processes: &["YandexDisk.exe", "YandexDisk2.exe", "YandexDisk3.exe", "Ya.Music.exe", "YandexMusic.exe"],
        },
        TargetDef {
            id: "total360_cleanup",
            name: "360 Total Security: остатки и сервисы",
            description: "Останавливает известные службы/процессы 360 Total Security и удаляет его папки. Перед запуском закройте 360 и желательно удалите программу штатно.",
            paths: vec![program_files_x86.join("360"), program_files.join("360"), program_data.join("360TotalSecurity"), program_data.join("360safe"), roaming.join("360TotalSecurity"), roaming.join("360safe"), local.join("360TotalSecurity"), local.join("360Chrome")],
            services: &["QHActiveDefense", "ZhuDongFangYu", "360WebShield", "360FsFlt", "360AntiHacker"],
            tasks: &[],
            kill_processes: &["360Safe.exe", "360Tray.exe", "ZhuDongFangYu.exe", "QHSafeTray.exe", "QHWatchdog.exe", "360sd.exe", "360rp.exe", "360leakfixer.exe"],
        },
        TargetDef {
            id: "mailru_cleanup",
            name: "Mail.ru / VK: остатки",
            description: "Останавливает известные службы/задачи Mail.ru и удаляет папки Mail.Ru в AppData и Program Files. Перед запуском закройте связанные приложения.",
            paths: vec![local.join("Mail.Ru"), roaming.join("Mail.Ru"), program_data.join("Mail.Ru"), program_files_x86.join("Mail.Ru"), program_files.join("Mail.Ru")],
            services: &["MailRuUpdater", "MRUpdater"],
            tasks: &[r"\Mail.Ru\Updater"],
            kill_processes: &["mailruupdater.exe", "mrupdsrv.exe"],
        },
    ]
}

#[cfg(not(windows))]
fn definitions() -> Vec<TargetDef> {
    let home = env_path("HOME").unwrap_or_else(|| PathBuf::from("/tmp"));
    let cache = env_path("XDG_CACHE_HOME").unwrap_or_else(|| home.join(".cache"));
    vec![
        TargetDef { id: "linux_tmp", name: "Пользовательский tmp/cache", description: "Кэш текущего пользователя (~/.cache/thumbnails и временные файлы приложений). Безопасно, пересоздаётся.", paths: vec![cache.join("thumbnails"), cache.join("fontconfig")], services: &[], tasks: &[], kill_processes: &[] },
        TargetDef { id: "linux_trash", name: "Корзина", description: "Файлы из корзины пользователя (~/.local/share/Trash/files).", paths: vec![home.join(".local/share/Trash/files"), home.join(".local/share/Trash/info")], services: &[], tasks: &[], kill_processes: &[] },
        TargetDef { id: "linux_browser_cache", name: "Кэш браузеров", description: "Кэш Chromium/Firefox (только cache, без профилей/паролей).", paths: vec![cache.join("mozilla/firefox"), cache.join("chromium"), cache.join("google-chrome"), cache.join("BraveSoftware"), cache.join("microsoft-edge")], services: &[], tasks: &[], kill_processes: &[] },
        TargetDef { id: "linux_pkg_cache", name: "Кэш пакетов (пользовательский)", description: "Кэш yay/paru/pip/npm (в домашней папке). Системные кэши (/var/cache) не трогаем.", paths: vec![cache.join("yay"), cache.join("paru"), cache.join("pip"), cache.join("npm"), cache.join("pnpm"), cache.join("yarn")], services: &[], tasks: &[], kill_processes: &[] },
        TargetDef { id: "linux_journal", name: "Старые логи journald", description: "Очищает системные журналы старше 7 дней (journalctl --vacuum-time=7d). Нужен root.", paths: vec![], services: &[], tasks: &[], kill_processes: &[] },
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
            preclean(&def);

            let mut freed = 0u64;
            let mut removed = 0usize;

            #[cfg(not(windows))]
            if def.id == "linux_journal" {
                let _ = std::process::Command::new("journalctl").args(["--vacuum-time=7d"]).output();
            }

            for path in &def.paths {
                match sweep(path) {
                    Ok((bytes, files)) => { freed += bytes; removed += files; }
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
    Ok(CleanupRunResult { freed_bytes: total, per_target })
}

/// Best-effort остановка сервисов/задач/процессов перед удалением файлов.
#[cfg(windows)]
fn preclean(def: &TargetDef) {
    use crate::tweaks::{process, scheduled_task, service};

    for name in def.services {
        if let Ok(state) = service::query(name) {
            if state.exists {
                let _ = service::stop(name);
                let _ = service::set_start_type(name, "disabled");
            }
        }
    }

    for name in def.tasks {
        if let Ok(state) = scheduled_task::query(name) {
            if state.exists && state.enabled {
                let _ = scheduled_task::disable(name);
            }
        }
    }

    for name in def.kill_processes {
        let _ = process::run_relaxed("taskkill.exe", &["/F", "/T", "/IM", name]);
    }
}

#[cfg(not(windows))]
fn preclean(_def: &TargetDef) {}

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
