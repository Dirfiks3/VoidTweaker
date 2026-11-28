mod error;
mod tweaks;

use error::AppResult;
use tweaks::{
    cleanup, config, dns, engine, ping, system_info, AppConfig, CleanupRunResult, CleanupTarget,
    DnsProvider, DnsState, PingResult, SystemInfo, TweakMeta, TweakStatus,
};

#[tauri::command]
fn get_tweak_catalog() -> Vec<TweakMeta> {
    tweaks::catalog::all()
}

#[tauri::command]
fn get_tweaks_status() -> AppResult<Vec<TweakStatus>> {
    engine::status_all()
}

#[tauri::command]
fn apply_tweak(id: String) -> AppResult<()> {
    engine::apply(&id)
}

#[tauri::command]
fn revert_tweak(id: String) -> AppResult<()> {
    engine::revert(&id)
}

#[tauri::command]
fn revert_all() -> AppResult<()> {
    engine::revert_all()
}

#[tauri::command]
fn get_dns_providers() -> Vec<DnsProvider> {
    dns::providers()
}

#[tauri::command]
fn get_dns_state() -> AppResult<DnsState> {
    dns::state()
}

#[tauri::command]
fn set_dns_provider(id: String) -> AppResult<()> {
    engine::set_dns(&id)
}

#[tauri::command]
fn measure_ping(host: String) -> AppResult<PingResult> {
    ping::measure(&host)
}

#[tauri::command]
fn get_cleanup_report() -> AppResult<Vec<CleanupTarget>> {
    Ok(cleanup::report())
}

#[tauri::command]
fn run_cleanup(ids: Vec<String>) -> AppResult<CleanupRunResult> {
    cleanup::run(&ids)
}

#[tauri::command]
fn get_system_info() -> AppResult<SystemInfo> {
    system_info::get()
}

#[tauri::command]
fn get_backup_path() -> AppResult<String> {
    Ok(engine::backup_path()?.display().to_string())
}

#[tauri::command]
fn get_app_config() -> AppResult<AppConfig> {
    config::load()
}

#[tauri::command]
fn save_app_config(config: AppConfig) -> AppResult<()> {
    config::save(&config)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            get_tweak_catalog,
            get_tweaks_status,
            apply_tweak,
            revert_tweak,
            revert_all,
            get_dns_providers,
            get_dns_state,
            set_dns_provider,
            measure_ping,
            get_cleanup_report,
            run_cleanup,
            get_system_info,
            get_backup_path,
            get_app_config,
            save_app_config,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
