use crate::error::{AppError, AppResult};
use serde::Serialize;
use std::{ffi::c_void, io};
use sysinfo::System;
use winreg::{enums::HKEY_LOCAL_MACHINE, RegKey};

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
}

pub fn get() -> AppResult<SystemInfo> {
    let cpu = read_registry_string(
        r"HARDWARE\DESCRIPTION\System\CentralProcessor\0",
        "ProcessorNameString",
    )
    .unwrap_or_else(|_| "CPU не определён".into());

    let (gpu, gpu_vendor) = detect_gpu().unwrap_or_else(|_| {
        ("GPU не определён".into(), "unknown".into())
    });
    let cores = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(0);

    let system = System::new_all().map_err(|e| AppError::new(format!("sysinfo: {e}")))?;
    let total = system.total_memory() as f64;
    let used = system.used_memory() as f64;
    let total_gb = (total / 1024.0 / 1024.0 / 1024.0) as f32;
    let used_gb = (used / 1024.0 / 1024.0 / 1024.0) as f32;
    let percent = if total > 0.0 {
        ((used / total) * 100.0).round() as u32
    } else {
        0
    };

    let os = System::long_os_version().unwrap_or_else(|_| "Windows 10/11".into());

    Ok(SystemInfo {
        cpu,
        gpu,
        gpu_vendor,
        cores,
        ram_total_gb: (total_gb * 10.0).round() / 10.0,
        ram_used_gb: (used_gb * 10.0).round() / 10.0,
        ram_percent: percent,
        os,
        admin: is_admin(),
    })
}

fn read_registry_string(path: &str, name: &str) -> io::Result<String> {
    let key = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(path)?;
    key.get_value::<String, _>(name)
}

fn detect_gpu() -> io::Result<(String, String)> {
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

    // На гибридных системах сначала может быть Intel. Приоритет отдаём дискретной карте.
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
    detect_gpu()
        .map(|(_, vendor)| vendor)
        .unwrap_or_else(|_| "unknown".into())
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

fn is_admin() -> bool {
    #[cfg(windows)]
    {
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
    {
        false
    }
}
