use crate::{
    error::{AppError, AppResult},
    tweaks::{
        backup::{BackupEntry, BackupStore, OriginalValue},
        catalog, dns, network_tuning, power, process, registry, scheduled_task, service,
        system_info,
        registry::RegistryTarget,
    },
};
use serde::Serialize;
use std::sync::{Mutex, MutexGuard, OnceLock};

use super::TweakStatus;

struct EngineState {
    backup: BackupStore,
}

static STATE: OnceLock<Mutex<EngineState>> = OnceLock::new();

fn lock() -> AppResult<MutexGuard<'static, EngineState>> {
    let state = STATE.get_or_init(|| {
        Mutex::new(EngineState {
            backup: BackupStore::load().unwrap_or_default(),
        })
    });

    state
        .lock()
        .map_err(|_| AppError::new("Блокировка твиков повреждена."))
}

fn target(hive: &str, path: &str, name: &str) -> RegistryTarget {
    RegistryTarget::new(hive, path, name)
}

fn u32_values(values: &[(&str, &str, &str, u32)]) -> bool {
    values.iter().all(|(hive, path, name, expected)| {
        registry::matches_u32(&target(hive, path, name), *expected)
    })
}

fn amd_gpu_paths() -> Vec<&'static str> {
    AMD_GPU_KEYS
        .iter()
        .copied()
        .filter(|path| registry::key_exists(&target("HKLM", path, "EnableUlps")))
        .collect()
}

/// Не даём применить NVIDIA-твик на AMD-машине и наоборот.
fn ensure_vendor(tab: &str) -> AppResult<()> {
    if tab != "nvidia" && tab != "amd" {
        return Ok(());
    }
    let actual = system_info::gpu_vendor();
    if actual == tab || actual == "unknown" {
        Ok(())
    } else {
        Err(AppError::new(format!(
            "Нужен GPU {}. Найден: {}.",
            tab.to_ascii_uppercase(),
            actual.to_ascii_uppercase()
        )))
    }
}

const XBOX_SERVICES: &[&str] = &["XblAuthManager", "XblGameSave", "XboxGipSvc", "XboxNetApiSvc"];

const NVIDIA_TASKS: &[&str] = &[
    r"\NvTmMon_{B2FE1952-0186-46C3-BAEC-A80AA35AC5B8}",
    r"\NvTmRep_{B2FE1952-0186-46C3-BAEC-A80AA35AC5B8}",
];

const AMD_GPU_KEYS: &[&str] = &[
    r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\0000",
    r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\0001",
];

const DIAGNOSTIC_TASKS: &[&str] = &[
    r"\Microsoft\Windows\Application Experience\Microsoft Compatibility Appraiser",
    r"\Microsoft\Windows\Application Experience\ProgramDataUpdater",
    r"\Microsoft\Windows\Customer Experience Improvement Program\Consolidator",
    r"\Microsoft\Windows\Customer Experience Improvement Program\UsbCeip",
];

// ── Проверка текущего состояния ────────────────────────────────────────────

pub(super) fn is_applied(id: &str) -> bool {
    match id {
        "disable_gamedvr" => {
            u32_values(&[
                ("HKCU", r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled", 0),
                ("HKCU", r"System\GameConfigStore", "GameDVR_Enabled", 0),
                ("HKLM", r"SOFTWARE\Policies\Microsoft\Windows\GameDVR", "AllowGameDVR", 0),
            ])
        }
        "gpu_priority" => {
            u32_values(&[
                ("HKLM", r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games", "GPU Priority", 8),
                ("HKLM", r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games", "Priority", 6),
            ])
        }
        "ultimate_performance" => power::is_applied(),
        "mouse_1to1" => {
            u32_values(&[
                ("HKCU", r"Control Panel\Mouse", "MouseSpeed", 0),
                ("HKCU", r"Control Panel\Mouse", "MouseThreshold1", 0),
                ("HKCU", r"Control Panel\Mouse", "MouseThreshold2", 0),
            ])
        }
        "hw_gpu_scheduling" => registry::matches_u32(
            &target(
                "HKLM",
                r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
                "HwSchMode",
            ),
            2,
        ),
        "xbox_services" => XBOX_SERVICES.iter().all(|name| {
            service::query(name)
                .map(|state| state.exists && state.start_type == "disabled" && !state.running)
                .unwrap_or(true)
        }),
        "fast_startup" => registry::matches_u32(
            &target(
                "HKLM",
                r"SYSTEM\CurrentControlSet\Control\Session Manager\Power",
                "HiberbootEnabled",
            ),
            0,
        ),
        "tcp_nodelay" => {
            u32_values(&[
                ("HKLM", r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters", "TCPNoDelay", 1),
                ("HKLM", r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters", "TcpAckFrequency", 1),
            ])
        }
        "network_throttling" => registry::matches_u32(
            &target(
                "HKLM",
                r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile",
                "NetworkThrottlingIndex",
            ),
            u32::MAX,
        ),
        "dns_provider" => dns::state()
            .map(|state| state.provider != "system")
            .unwrap_or(false),
        "tcp_autotuning" => network_tuning::is_applied("autotuninglevel", "normal"),
        "tcp_ecn" => network_tuning::is_applied("ecncapability", "disabled"),
        "dns_ttl" => {
            u32_values(&[
                ("HKLM", r"SYSTEM\CurrentControlSet\Services\Dnscache\Parameters", "MaxCacheTtl", 0),
                ("HKLM", r"SYSTEM\CurrentControlSet\Services\Dnscache\Parameters", "MaxNegativeCacheTtl", 0),
            ])
        }
        "disable_telemetry" => {
            let service_state = service::query("DiagTrack")
                .map(|s| s.exists && s.start_type == "disabled" && !s.running)
                .unwrap_or(false);
            service_state
                && registry::matches_u32(
                    &target(
                        "HKLM",
                        r"SOFTWARE\Policies\Microsoft\Windows\DataCollection",
                        "AllowTelemetry",
                    ),
                    0,
                )
        }
        "disable_ad_id" => {
            u32_values(&[
                ("HKCU", r"Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo", "Enabled", 0),
                ("HKLM", r"SOFTWARE\Policies\Microsoft\Windows\AdvertisingInfo", "DisabledByGroupPolicy", 1),
                ("HKCU", r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced", "Start_TrackProgs", 0),
                ("HKCU", r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced", "Start_TrackDocs", 0),
            ])
        }
        "diagnostic_tasks" => DIAGNOSTIC_TASKS.iter().all(|name| {
            scheduled_task::query(name)
                .map(|state| !state.enabled)
                .unwrap_or(true)
        }),
        "search_web" => {
            u32_values(&[
                ("HKCU", r"Software\Microsoft\Windows\CurrentVersion\Search", "BingSearchEnabled", 0),
                ("HKCU", r"Software\Microsoft\Windows\CurrentVersion\Search", "CortanaConsent", 0),
                ("HKLM", r"SOFTWARE\Policies\Microsoft\Windows\Windows Search", "DisableWebSearch", 1),
            ])
        }
        "location" => registry::matches_u32(
            &target(
                "HKLM",
                r"SOFTWARE\Policies\Microsoft\Windows\LocationAndSensors",
                "DisableLocation",
            ),
            1,
        ),
        "app_permissions" => {
            u32_values(&[
                ("HKLM", r"SOFTWARE\Policies\Microsoft\Windows\AppPrivacy", "LetAppsAccessCamera", 2),
                ("HKLM", r"SOFTWARE\Policies\Microsoft\Windows\AppPrivacy", "LetAppsAccessMicrophone", 2),
            ])
        }
        "copilot_button" => registry::matches_u32(
            &target(
                "HKCU",
                r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
                "ShowCopilotButton",
            ),
            0,
        ),
        "disable_copilot_policy" => {
            u32_values(&[
                ("HKCU", r"Software\Policies\Microsoft\Windows\WindowsCopilot", "TurnOffWindowsCopilot", 1),
                ("HKLM", r"SOFTWARE\Policies\Microsoft\Windows\WindowsCopilot", "TurnOffWindowsCopilot", 1),
            ])
        }
        "disable_defender_policy" => {
            u32_values(&[
                ("HKLM", r"SOFTWARE\Policies\Microsoft\Windows Defender", "DisableAntiSpyware", 1),
                ("HKLM", r"SOFTWARE\Policies\Microsoft\Windows Defender\Real-Time Protection", "DisableRealtimeMonitoring", 1),
            ])
        }
        "widgets" => registry::matches_u32(
            &target(
                "HKCU",
                r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
                "TaskbarDa",
            ),
            0,
        ),
        "start_suggestions" => {
            u32_values(&[
                ("HKCU", r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced", "SystemPaneSuggestionsEnabled", 0),
                ("HKCU", r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager", "SubscribedContent-338389Enabled", 0),
                ("HKCU", r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager", "SubscribedContent-353694Enabled", 0),
            ])
        }
        "consumer_features" => registry::matches_u32(
            &target(
                "HKLM",
                r"SOFTWARE\Policies\Microsoft\Windows\CloudContent",
                "DisableWindowsConsumerFeatures",
            ),
            1,
        ),
        "background_apps" => registry::matches_u32(
            &target(
                "HKCU",
                r"Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications",
                "GlobalUserDisabled",
            ),
            1,
        ),
        "clipboard_history" => registry::matches_u32(
            &target("HKCU", r"Software\Microsoft\Clipboard", "EnableClipboardHistory"),
            0,
        ),
        "nv_telemetry" => registry::matches_u32(
            &target(
                "HKLM",
                r"SYSTEM\CurrentControlSet\Services\nvlddmkm\Global\Startup",
                "SendTelemetryData",
            ),
            0,
        ),
        "nv_telemetry_tasks" => NVIDIA_TASKS.iter().all(|name| {
            scheduled_task::query(name)
                .map(|state| !state.enabled)
                .unwrap_or(true)
        }),
        "nv_dlss_indicator" => registry::matches_u32(
            &target(
                "HKLM",
                r"SOFTWARE\NVIDIA Corporation\Global\NGXCore",
                "ShowDlssIndicator",
            ),
            1024,
        ),
        "amd_ulps" => {
            let paths = amd_gpu_paths();
            !paths.is_empty()
                && paths.iter().all(|path| {
                    u32_values(&[
                        ("HKLM", path, "EnableUlps", 0),
                        ("HKLM", path, "EnableUlps_NA", 0),
                    ])
                })
        }
        "amd_uep_service" => service::query("AUEPLauncher")
            .map(|state| state.exists && state.start_type == "disabled" && !state.running)
            .unwrap_or(false),
        _ => false,
    }
}

pub(super) fn status_all() -> AppResult<Vec<TweakStatus>> {
    let dns_detail = dns::state().ok().map(|state| state.provider);
    let autotuning_detail = network_tuning::current("autotuninglevel");
    let ecn_detail = network_tuning::current("ecncapability");

    Ok(catalog::all()
        .into_iter()
        .map(|tweak| TweakStatus {
            id: tweak.id.to_string(),
            enabled: is_applied(tweak.id),
            detail: match tweak.id {
                "dns_provider" => {
                    Some(dns_detail.clone().unwrap_or_else(|| "unknown".into()))
                }
                "tcp_autotuning" => autotuning_detail.clone(),
                "tcp_ecn" => ecn_detail.clone(),
                _ => None,
            },
        })
        .collect())
}

// ── Применение ─────────────────────────────────────────────────────────────

pub(super) fn apply(id: &str) -> AppResult<()> {
    let meta = catalog::find(id).ok_or_else(|| AppError::new(format!("Твик {id} не найден.")))?;
    ensure_vendor(meta.tab)?;
    let mut state = lock()?;
    apply_locked(&mut state, id)?;
    state.backup.save()?;
    Ok(())
}

fn apply_locked(state: &mut EngineState, id: &str) -> AppResult<()> {
    let backup = &mut state.backup;

    match id {
        "disable_gamedvr" => {
            for (hive, path, name) in [
                ("HKCU", r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled"),
                ("HKCU", r"System\GameConfigStore", "GameDVR_Enabled"),
                ("HKLM", r"SOFTWARE\Policies\Microsoft\Windows\GameDVR", "AllowGameDVR"),
            ] {
                registry::write_u32(backup, id, &target(hive, path, name), 0)?;
            }
        }
        "gpu_priority" => {
            let path = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games";
            registry::write_u32(backup, id, &target("HKLM", path, "GPU Priority"), 8)?;
            registry::write_u32(backup, id, &target("HKLM", path, "Priority"), 6)?;
            registry::write_string(
                backup,
                id,
                &target("HKLM", path, "Scheduling Category"),
                "High",
            )?;
        }
        "ultimate_performance" => power::apply(backup, id)?,
        "mouse_1to1" => {
            for name in ["MouseSpeed", "MouseThreshold1", "MouseThreshold2"] {
                registry::write_u32(
                    backup,
                    id,
                    &target("HKCU", r"Control Panel\Mouse", name),
                    0,
                )?;
            }
        }
        "hw_gpu_scheduling" => {
            registry::write_u32(
                backup,
                id,
                &target(
                    "HKLM",
                    r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
                    "HwSchMode",
                ),
                2,
            )?;
        }
        "xbox_services" => {
            for name in XBOX_SERVICES {
                service::disable_with_backup(backup, id, name)?;
            }
        }
        "fast_startup" => {
            registry::write_u32(
                backup,
                id,
                &target(
                    "HKLM",
                    r"SYSTEM\CurrentControlSet\Control\Session Manager\Power",
                    "HiberbootEnabled",
                ),
                0,
            )?;
        }
        "tcp_nodelay" => {
            let path = r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters";
            registry::write_u32(backup, id, &target("HKLM", path, "TCPNoDelay"), 1)?;
            registry::write_u32(backup, id, &target("HKLM", path, "TcpAckFrequency"), 1)?;
        }
        "network_throttling" => {
            registry::write_u32(
                backup,
                id,
                &target(
                    "HKLM",
                    r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile",
                    "NetworkThrottlingIndex",
                ),
                u32::MAX,
            )?;
        }
        "dns_provider" => dns::apply(backup, id, "cloudflare")?,
        "tcp_autotuning" => network_tuning::apply(
            backup,
            id,
            "command://tcp-autotuning",
            "autotuninglevel",
            "normal",
        )?,
        "tcp_ecn" => network_tuning::apply(
            backup,
            id,
            "command://tcp-ecn",
            "ecncapability",
            "disabled",
        )?,
        "dns_ttl" => {
            let path = r"SYSTEM\CurrentControlSet\Services\Dnscache\Parameters";
            for name in ["MaxCacheTtl", "MaxNegativeCacheTtl"] {
                registry::write_u32(backup, id, &target("HKLM", path, name), 0)?;
            }
        }
        "disable_telemetry" => {
            service::disable_with_backup(backup, id, "DiagTrack")?;
            registry::write_u32(
                backup,
                id,
                &target(
                    "HKLM",
                    r"SOFTWARE\Policies\Microsoft\Windows\DataCollection",
                    "AllowTelemetry",
                ),
                0,
            )?;
        }
        "disable_ad_id" => {
            for (hive, path, name, value) in [
                ("HKCU", r"Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo", "Enabled", 0),
                ("HKLM", r"SOFTWARE\Policies\Microsoft\Windows\AdvertisingInfo", "DisabledByGroupPolicy", 1),
                ("HKCU", r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced", "Start_TrackProgs", 0),
                ("HKCU", r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced", "Start_TrackDocs", 0),
            ] {
                registry::write_u32(backup, id, &target(hive, path, name), value)?;
            }
        }
        "diagnostic_tasks" => {
            for name in DIAGNOSTIC_TASKS {
                scheduled_task::disable_with_backup(backup, id, name)?;
            }
        }
        "search_web" => {
            for (hive, path, name, value) in [
                ("HKCU", r"Software\Microsoft\Windows\CurrentVersion\Search", "BingSearchEnabled", 0),
                ("HKCU", r"Software\Microsoft\Windows\CurrentVersion\Search", "CortanaConsent", 0),
                ("HKLM", r"SOFTWARE\Policies\Microsoft\Windows\Windows Search", "DisableWebSearch", 1),
            ] {
                registry::write_u32(backup, id, &target(hive, path, name), value)?;
            }
        }
        "location" => {
            registry::write_u32(
                backup,
                id,
                &target(
                    "HKLM",
                    r"SOFTWARE\Policies\Microsoft\Windows\LocationAndSensors",
                    "DisableLocation",
                ),
                1,
            )?;
        }
        "app_permissions" => {
            for name in ["LetAppsAccessCamera", "LetAppsAccessMicrophone"] {
                registry::write_u32(
                    backup,
                    id,
                    &target("HKLM", r"SOFTWARE\Policies\Microsoft\Windows\AppPrivacy", name),
                    2,
                )?;
            }
        }
        "copilot_button" => {
            registry::write_u32(
                backup,
                id,
                &target(
                    "HKCU",
                    r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
                    "ShowCopilotButton",
                ),
                0,
            )?;
        }
        "disable_copilot_policy" => {
            for (hive, path) in [
                ("HKCU", r"Software\Policies\Microsoft\Windows\WindowsCopilot"),
                ("HKLM", r"SOFTWARE\Policies\Microsoft\Windows\WindowsCopilot"),
            ] {
                registry::write_u32(
                    backup,
                    id,
                    &target(hive, path, "TurnOffWindowsCopilot"),
                    1,
                )?;
            }
        }
        "disable_defender_policy" => {
            registry::write_u32(
                backup,
                id,
                &target(
                    "HKLM",
                    r"SOFTWARE\Policies\Microsoft\Windows Defender",
                    "DisableAntiSpyware",
                ),
                1,
            )?;
            registry::write_u32(
                backup,
                id,
                &target(
                    "HKLM",
                    r"SOFTWARE\Policies\Microsoft\Windows Defender\Real-Time Protection",
                    "DisableRealtimeMonitoring",
                ),
                1,
            )?;
        }
        "widgets" => {
            registry::write_u32(
                backup,
                id,
                &target(
                    "HKCU",
                    r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
                    "TaskbarDa",
                ),
                0,
            )?;
        }
        "start_suggestions" => {
            for (path, name) in [
                (
                    r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
                    "SystemPaneSuggestionsEnabled",
                ),
                (
                    r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager",
                    "SubscribedContent-338389Enabled",
                ),
                (
                    r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager",
                    "SubscribedContent-353694Enabled",
                ),
            ] {
                registry::write_u32(backup, id, &target("HKCU", path, name), 0)?;
            }
        }
        "consumer_features" => {
            registry::write_u32(
                backup,
                id,
                &target(
                    "HKLM",
                    r"SOFTWARE\Policies\Microsoft\Windows\CloudContent",
                    "DisableWindowsConsumerFeatures",
                ),
                1,
            )?;
        }
        "background_apps" => {
            registry::write_u32(
                backup,
                id,
                &target(
                    "HKCU",
                    r"Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications",
                    "GlobalUserDisabled",
                ),
                1,
            )?;
        }
        "clipboard_history" => {
            registry::write_u32(
                backup,
                id,
                &target("HKCU", r"Software\Microsoft\Clipboard", "EnableClipboardHistory"),
                0,
            )?;
        }
        "nv_telemetry" => {
            registry::write_u32(
                backup,
                id,
                &target(
                    "HKLM",
                    r"SYSTEM\CurrentControlSet\Services\nvlddmkm\Global\Startup",
                    "SendTelemetryData",
                ),
                0,
            )?;
        }
        "nv_telemetry_tasks" => {
            for name in NVIDIA_TASKS {
                scheduled_task::disable_with_backup(backup, id, name)?;
            }
        }
        "nv_dlss_indicator" => {
            registry::write_u32(
                backup,
                id,
                &target(
                    "HKLM",
                    r"SOFTWARE\NVIDIA Corporation\Global\NGXCore",
                    "ShowDlssIndicator",
                ),
                1024,
            )?;
        }
        "amd_ulps" => {
            for path in amd_gpu_paths() {
                for name in ["EnableUlps", "EnableUlps_NA"] {
                    registry::write_u32(backup, id, &target("HKLM", path, name), 0)?;
                }
            }
        }
        "amd_uep_service" => {
            service::disable_with_backup(backup, id, "AUEPLauncher")?;
        }
        other => return Err(AppError::new(format!("Твик {other} не найден."))),
    }

    Ok(())
}

pub(super) fn set_dns(provider_id: &str) -> AppResult<()> {
    let mut state = lock()?;
    dns::apply(&mut state.backup, "dns_provider", provider_id)?;
    state.backup.save()?;
    Ok(())
}

// ── Откат ──────────────────────────────────────────────────────────────────

pub(super) fn revert(id: &str) -> AppResult<()> {
    let mut state = lock()?;
    revert_locked(&mut state, id)?;
    state.backup.save()?;
    Ok(())
}

fn revert_locked(state: &mut EngineState, id: &str) -> AppResult<()> {
    let entries = state.backup.entries_for(id);
    let mut errors = Vec::new();

    for entry in &entries {
        if let Err(error) = restore_entry(entry) {
            errors.push(format!("{}: {}", entry.resource, error));
        }
    }

    state.backup.remove_tweak(id);
    state.backup.save()?;

    if errors.is_empty() {
        Ok(())
    } else {
        Err(AppError::new(errors.join("\n")))
    }
}

fn restore_entry(entry: &BackupEntry) -> AppResult<()> {
    match &entry.original {
        OriginalValue::Registry { .. } | OriginalValue::Missing => registry::restore(entry),
        OriginalValue::Service { .. } => service::restore(entry),
        OriginalValue::PowerScheme { .. } => power::restore(entry),
        OriginalValue::Dns { .. } => dns::restore(entry),
        OriginalValue::Command { program, args } => {
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            process::run(program, &args)?;
            Ok(())
        }
        OriginalValue::ScheduledTask { name, enabled } => {
            if *enabled {
                scheduled_task::enable(name)
            } else {
                scheduled_task::disable(name)
            }
        }
        OriginalValue::File { path, content, .. } => {
            if let Some(bytes) = content {
                if let Some(parent) = std::path::Path::new(path).parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::write(path, bytes)?;
            } else {
                let _ = std::fs::remove_file(path);
            }
            Ok(())
        }
    }
}

pub(super) fn revert_all() -> AppResult<()> {
    let mut state = lock()?;
    let ids = state.backup.tweak_ids();
    let mut errors = Vec::new();

    for id in ids {
        if let Err(error) = revert_locked(&mut state, &id) {
            errors.push(format!("{id}: {error}"));
        }
    }

    state.backup.clear();
    state.backup.save()?;

    if errors.is_empty() {
        Ok(())
    } else {
        Err(AppError::new(errors.join("\n")))
    }
}

pub(super) fn backup_path() -> AppResult<std::path::PathBuf> {
    lock().map(|state| state.backup.path().to_path_buf())
}
