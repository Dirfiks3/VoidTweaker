use crate::error::{AppError, AppResult};
use serde::Serialize;
use sysinfo::System;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfo {
    pub cpu: String,
    pub gpu: String,
    pub gpu_vendor: String,
    pub cores: usize,
    pub ram_total_gb: f32,
    pub ram_used_gb: f32,
    pub ram_percent: u32,
    pub os: String,
    pub admin: bool,
    pub platform: String,
    pub distro: String,
    pub distro_name: String,
}

pub fn get() -> AppResult<SystemInfo> {
    let cores = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(0);

    // refresh_memory() is enough; avoids heavy full system scan to keep resource usage low.
    let mut system = System::new_all().map_err(|e| AppError::new(format!("sysinfo: {e}")))?;
    // (new_all already refreshed; keeps code simple across sysinfo versions)
    let total = system.total_memory() as f64;
    let used = system.used_memory() as f64;
    let total_gb = (total / 1024.0 / 1024.0 / 1024.0) as f32;
    let used_gb = (used / 1024.0 / 1024.0 / 1024.0) as f32;
    let percent = if total > 0.0 {
        ((used / total) * 100.0).round() as u32
    } else {
        0
    };

    #[cfg(windows)]
    {
        return get_windows(cores, total_gb, used_gb, percent);
    }

    #[cfg(not(windows))]
    {
        return get_linux(cores, total_gb, used_gb, percent);
    }
}

#[cfg(windows)]
fn get_windows(cores: usize, total_gb: f32, used_gb: f32, percent: u32) -> AppResult<SystemInfo> {
    use std::io;
    use winreg::{enums::HKEY_LOCAL_MACHINE, RegKey};

    fn read_registry_string(path: &str, name: &str) -> io::Result<String> {
        let key = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(path)?;
        key.get_value::<String, _>(name)
    }

    let cpu = read_registry_string(
        r"HARDWARE\DESCRIPTION\System\CentralProcessor\0",
        "ProcessorNameString",
    )
    .unwrap_or_else(|_| "CPU не определён".into());

    let (gpu, gpu_vendor) = detect_gpu_windows().unwrap_or_else(|_| ("GPU не определён".into(), "unknown".into()));
    let os = System::long_os_version().unwrap_or_else(|_| "Windows 10/11".into());

    Ok(SystemInfo {
        cpu: cpu.trim().to_string(),
        gpu,
        gpu_vendor,
        cores,
        ram_total_gb: round1(total_gb),
        ram_used_gb: round1(used_gb),
        ram_percent: percent,
        os,
        admin: is_admin_windows(),
        platform: "windows".into(),
        distro: "windows".into(),
        distro_name: "Windows".into(),
    })
}

#[cfg(windows)]
fn detect_gpu_windows() -> std::io::Result<(String, String)> {
    use std::io;
    use winreg::{enums::HKEY_LOCAL_MACHINE, RegKey};

    const CLASS_KEY: &str =
        r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
    let root = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(CLASS_KEY)?;
    let mut adapters = Vec::new();

    for index in root.enum_keys().flatten() {
        if !index.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        if let Ok(key) = root.open_subkey(&index) {
            if let Ok(description) = key.get_value::<String, _>("DriverDesc") {
                if !description.trim().is_empty() {
                    adapters.push(description);
                }
            }
        }
    }

    let gpu = adapters
        .iter()
        .find(|name| {
            let upper = name.to_ascii_uppercase();
            upper.contains("NVIDIA") || upper.contains("AMD") || upper.contains("RADEON")
        })
        .or_else(|| adapters.first())
        .cloned()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "GPU не найден."))?;

    Ok((gpu.clone(), vendor_of(&gpu)))
}

pub fn gpu_vendor() -> String {
    #[cfg(windows)]
    {
        return detect_gpu_windows()
            .map(|(_, vendor)| vendor)
            .unwrap_or_else(|_| "unknown".into());
    }
    #[cfg(not(windows))]
    {
        return detect_gpu_linux()
            .map(|(_, vendor)| vendor)
            .unwrap_or_else(|_| "unknown".into());
    }
}

#[cfg(not(windows))]
fn get_linux(cores: usize, total_gb: f32, used_gb: f32, percent: u32) -> AppResult<SystemInfo> {
    let cpu = read_cpu_linux().unwrap_or_else(|| "CPU не определён".into());
    let (gpu, gpu_vendor) = detect_gpu_linux().unwrap_or_else(|_| ("GPU не определён".into(), "unknown".into()));
    let (distro, distro_name) = detect_distro_linux();
    let os = System::long_os_version().unwrap_or_else(|_| distro_name.clone());

    Ok(SystemInfo {
        cpu,
        gpu,
        gpu_vendor,
        cores,
        ram_total_gb: round1(total_gb),
        ram_used_gb: round1(used_gb),
        ram_percent: percent,
        os,
        admin: is_admin_linux(),
        platform: "linux".into(),
        distro,
        distro_name,
    })
}

#[cfg(not(windows))]
fn read_cpu_linux() -> Option<String> {
    let content = std::fs::read_to_string("/proc/cpuinfo").ok()?;
    for line in content.lines() {
        if let Some(value) = line.strip_prefix("model name") {
            let value = value.trim_start_matches(|c: char| c == ':' || c.is_whitespace());
            if !value.is_empty() {
                return Some(value.to_string());
            }
        }
    }
    // ARM / some systems
    for line in content.lines() {
        if let Some(value) = line.strip_prefix("Hardware") {
            let value = value.trim_start_matches(|c: char| c == ':' || c.is_whitespace());
            if !value.is_empty() {
                return Some(value.to_string());
            }
        }
    }
    None
}

#[cfg(not(windows))]
fn detect_gpu_linux() -> std::io::Result<(String, String)> {
    use std::process::Command;
    let output = Command::new("sh")
        .args(["-c", "lspci 2>/dev/null | grep -Ei 'vga|3d|display' | head -n 1"])
        .output();
    if let Ok(out) = output {
        let text = String::from_utf8_lossy(&out.stdout).to_string();
        if !text.trim().is_empty() {
            // format: "00:02.0 VGA compatible controller: Intel Corporation ..."
            let name = text
                .split(':')
                .skip(2)
                .collect::<Vec<_>>()
                .join(":")
                .trim()
                .to_string();
            let name = if name.is_empty() { text.trim().to_string() } else { name };
            return Ok((name.clone(), vendor_of(&name)));
        }
    }
    Err(std::io::Error::new(std::io::ErrorKind::NotFound, "GPU не найден"))
}

#[cfg(not(windows))]
fn detect_distro_linux() -> (String, String) {
    let content = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
    let mut id = String::new();
    let mut id_like = String::new();
    let mut pretty = String::new();
    for line in content.lines() {
        if let Some(v) = line.strip_prefix("ID=") {
            id = trim_os_value(v).to_ascii_lowercase();
        } else if let Some(v) = line.strip_prefix("ID_LIKE=") {
            id_like = trim_os_value(v).to_ascii_lowercase();
        } else if let Some(v) = line.strip_prefix("PRETTY_NAME=") {
            pretty = trim_os_value(v).to_string();
        }
    }

    let distro = normalize_distro(&id, &id_like);
    let name = if pretty.is_empty() {
        if distro.is_empty() { "Linux".to_string() } else { distro.clone() }
    } else {
        pretty
    };
    (distro, name)
}

#[cfg(not(windows))]
fn trim_os_value(v: &str) -> &str {
    v.trim().trim_matches('"').trim_matches('\'')
}

#[cfg(not(windows))]
fn normalize_distro(id: &str, id_like: &str) -> String {
    let hay = format!("{} {}", id, id_like);
    let has = |needle: &str| {
        hay.split(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '-')
            .any(|p| p == needle)
    };
    // specific first
    for (needle, name) in [
        ("steamos", "steamos"),
        ("chimera", "chimera"),
        ("linuxmint", "mint"),
        ("mint", "mint"),
        ("pop", "pop"),
        ("zorin", "zorin"),
        ("qubes", "qubes"),
        ("kali", "kali"),
        ("puppy", "puppy"),
        ("void", "void"),
        ("gentoo", "gentoo"),
        ("nixos", "nixos"),
        ("arch", "arch"),
        ("manjaro", "arch"),
        ("endeavouros", "arch"),
        ("fedora", "fedora"),
        ("rhel", "rhel"),
        ("redhat", "rhel"),
        ("centos", "rhel"),
        ("ubuntu", "ubuntu"),
        ("debian", "debian"),
    ] {
        if has(needle) || id == needle {
            return name.to_string();
        }
    }
    if has("ubuntu") || has("debian") {
        return "debian".to_string();
    }
    if has("arch") {
        return "arch".to_string();
    }
    if has("fedora") || has("rhel") {
        return "fedora".to_string();
    }
    if id.is_empty() {
        "linux".to_string()
    } else {
        id.to_string()
    }
}

fn vendor_of(name: &str) -> String {
    let upper = name.to_ascii_uppercase();
    if upper.contains("NVIDIA") || upper.contains("GEFORCE") || upper.contains("QUADRO") {
        "nvidia".into()
    } else if upper.contains("AMD") || upper.contains("RADEON") {
        "amd".into()
    } else if upper.contains("INTEL") {
        "intel".into()
    } else {
        "unknown".into()
    }
}

fn round1(v: f32) -> f32 {
    (v * 10.0).round() / 10.0
}

#[cfg(windows)]
fn is_admin_windows() -> bool {
    use std::ffi::c_void;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_QUERY};
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    unsafe {
        let mut token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }

        let mut elevation: u32 = 0;
        let mut size: u32 = 0;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            &mut elevation as *mut u32 as *mut c_void,
            std::mem::size_of::<u32>() as u32,
            &mut size,
        );
        CloseHandle(token);
        ok != 0 && elevation != 0
    }
}

#[cfg(not(windows))]
fn is_admin_linux() -> bool {
    // root
    libc_euid_is_zero()
}

#[cfg(not(windows))]
fn libc_euid_is_zero() -> bool {
    // avoid adding libc dep; read from /proc
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("Uid:"))
                .map(|l| l.split_whitespace().nth(1) == Some("0"))
        })
        .unwrap_or(false)
}

#[allow(dead_code)]
pub fn platform() -> &'static str {
    if cfg!(windows) { "windows" } else { "linux" }
}
