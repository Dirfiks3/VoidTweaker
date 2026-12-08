use super::TweakStatus;
use crate::{
    error::{AppError, AppResult},
    tweaks::{
        backup::{BackupStore, OriginalValue},
        catalog, dns,
    },
};
use std::{
    fs,
    path::Path,
    process::Command,
    sync::{Mutex, MutexGuard, OnceLock},
};

struct EngineState {
    backup: BackupStore,
}

static STATE: OnceLock<Mutex<EngineState>> = OnceLock::new();

fn lock() -> AppResult<MutexGuard<'static, EngineState>> {
    let state = STATE.get_or_init(|| Mutex::new(EngineState { backup: BackupStore::load().unwrap_or_default() }));
    state.lock().map_err(|_| AppError::new("Блокировка твиков повреждена."))
}

fn run(cmd: &str, args: &[&str]) -> Result<String, String> {
    let out = Command::new(cmd).args(args).output().map_err(|e| format!("{cmd}: {e}"))?;
    let mut s = String::from_utf8_lossy(&out.stdout).to_string();
    if s.trim().is_empty() { s = String::from_utf8_lossy(&out.stderr).to_string(); }
    if out.status.success() { Ok(s) } else { Err(s.trim().to_string()) }
}

fn run_ok(cmd: &str, args: &[&str]) -> bool {
    Command::new(cmd).args(args).output().map(|o| o.status.success()).unwrap_or(false)
}

fn sh(script: &str) -> Result<String, String> {
    run("sh", &["-c", script])
}

fn has(cmd: &str) -> bool {
    run_ok("sh", &["-c", &format!("command -v {} >/dev/null 2>&1", cmd)])
}

fn is_root() -> bool {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| s.lines().find(|l| l.starts_with("Uid:")).map(|l| l.split_whitespace().nth(1) == Some("0")))
        .unwrap_or(false)
}

fn ensure_root() -> AppResult<()> {
    if is_root() { Ok(()) } else { Err(AppError::new("Нужен root (запусти через sudo/pkexec).")) }
}

fn distro_id() -> String {
    let content = fs::read_to_string("/etc/os-release").unwrap_or_default();
    let mut id = String::new();
    let mut id_like = String::new();
    for line in content.lines() {
        if let Some(v) = line.strip_prefix("ID=") { id = v.trim().trim_matches('"').to_ascii_lowercase(); }
        else if let Some(v) = line.strip_prefix("ID_LIKE=") { id_like = v.trim().trim_matches('"').to_ascii_lowercase(); }
    }
    format!("{} {}", id, id_like)
}

fn is_apt_like() -> bool { has("apt-get") || distro_like(&["debian", "ubuntu", "mint", "pop", "zorin", "kali"]) }
fn is_fedora_like() -> bool { distro_like(&["fedora", "rhel", "centos", "steamos", "chimera"]) || has("dnf") }
fn is_arch_like() -> bool { distro_like(&["arch", "manjaro", "endeavouros", "steamos"]) || has("pacman") }
fn distro_like(tags: &[&str]) -> bool {
    let d = distro_id();
    tags.iter().any(|t| d.split(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_').any(|p| p == *t))
}

fn service_active(name: &str) -> bool { run_ok("systemctl", &["is-active", "--quiet", name]) }
fn service_enabled(name: &str) -> bool {
    // is-enabled returns 0 for enabled/static/generated/etc; treat enabled only
    Command::new("systemctl").args(["is-enabled", name]).output()
        .map(|o| {
            let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
            s == "enabled"
        }).unwrap_or(false)
}
fn service_exists(name: &str) -> bool {
    Command::new("systemctl").args(["status", name]).output()
        .map(|o| {
            let s = String::from_utf8_lossy(&o.stderr).to_string();
            !s.contains("could not be found") && !s.contains("not-found")
        }).unwrap_or(false)
}

fn backup_file(backup: &mut BackupStore, tweak_id: &str, path: &str) -> AppResult<()> {
    let p = Path::new(path);
    let content = if p.exists() { Some(fs::read(p)?) } else { None };
    let mode = file_mode(p);
    backup.record(tweak_id, &format!("file://{path}"), OriginalValue::File { path: path.to_string(), content, mode })?;
    Ok(())
}

fn file_mode(p: &Path) -> Option<u32> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        return fs::metadata(p).ok().map(|m| m.permissions().mode());
    }
    #[cfg(not(unix))]
    {
        let _ = p;
        None
    }
}

fn write_file_root(path: &str, content: &[u8]) -> AppResult<()> {
    let p = Path::new(path);
    if let Some(parent) = p.parent() { fs::create_dir_all(parent)?; }
    fs::write(p, content)?;
    Ok(())
}

fn restore_entry(entry: &crate::tweaks::backup::BackupEntry) -> AppResult<()> {
    match &entry.original {
        OriginalValue::File { path, content, mode } => {
            if let Some(bytes) = content {
                if let Some(parent) = Path::new(path).parent() { fs::create_dir_all(parent)?; }
                fs::write(path, bytes)?;
                #[cfg(unix)]
                if let Some(mode) = mode {
                    use std::os::unix::fs::PermissionsExt;
                    let _ = fs::set_permissions(path, fs::Permissions::from_mode(*mode));
                }
            } else {
                let _ = fs::remove_file(path);
            }
            Ok(())
        }
        OriginalValue::Command { program, args } => {
            let _ = run(program, &args.iter().map(String::as_str).collect::<Vec<_>>());
            Ok(())
        }
        OriginalValue::Dns { .. } => dns::restore(entry),
        OriginalValue::Missing => Ok(()),
        _ => Ok(()),
    }
}

fn cmd_backup(backup: &mut BackupStore, tweak_id: &str, resource: &str, program: &str, args: Vec<String>) -> AppResult<()> {
    backup.record(tweak_id, resource, OriginalValue::Command { program: program.to_string(), args })?;
    Ok(())
}

pub(super) fn is_applied(id: &str) -> bool {
    match id {
        "linux_swappiness" => {
            fs::read_to_string("/etc/sysctl.d/99-voidtweaker.conf")
                .map(|s| s.contains("vm.swappiness"))
                .unwrap_or(false)
        }
        "linux_cpu_performance" => {
            // check current governor
            fs::read_to_string("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor")
                .map(|s| s.trim() == "performance")
                .unwrap_or(false)
        }
        "linux_trim" => service_enabled("fstrim.timer"),
        "linux_dns_cloudflare" => dns::state().map(|s| s.provider == "cloudflare").unwrap_or(false),
        "linux_dns_quad9" => dns::state().map(|s| s.provider == "quad9").unwrap_or(false),
        "linux_ubuntu_telemetry" => {
            let apport_off = fs::read_to_string("/etc/default/apport").map(|s| s.contains("enabled=0")).unwrap_or(false);
            let whoopsie_off = !service_enabled("whoopsie") && !service_active("whoopsie");
            let popcon_off = fs::read_to_string("/etc/default/popularity-contest").map(|s| s.contains("PARTICIPATE=\"no\"") || s.contains("PARTICIPATE=no")).unwrap_or(!Path::new("/etc/default/popularity-contest").exists());
            (apport_off || whoopsie_off) && (popcon_off || !is_apt_like())
        }
        "linux_disable_apport" => {
            let apport_off = fs::read_to_string("/etc/default/apport").map(|s| s.contains("enabled=0")).unwrap_or(!Path::new("/etc/default/apport").exists());
            let whoopsie_off = !service_active("whoopsie");
            apport_off && whoopsie_off
        }
        "linux_fedora_telemetry" => {
            let countme = fs::read_to_string("/etc/dnf/dnf.conf").map(|s| s.to_lowercase().contains("countme=false")).unwrap_or(false);
            let timer = !service_enabled("dnf-makecache.timer");
            if !is_fedora_like() { return false; }
            countme || timer
        }
        "linux_pkgstats" => {
            if !is_arch_like() { return false; }
            Command::new("systemctl").args(["is-enabled", "pkgstats.timer"]).output()
                .map(|o| {
                    let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
                    s == "masked" || s == "disabled"
                }).unwrap_or(false)
        }
        "linux_snap_disable" => {
            if !Path::new("/run/systemd/system").exists() { return false; }
            !service_active("snapd.socket") && !service_active("snapd.service") && !service_enabled("snapd.socket")
        }
        "linux_snap_block" => Path::new("/etc/apt/preferences.d/nosnap.pref").exists(),
        "linux_motd_ads" => {
            let motd_news = fs::read_to_string("/etc/default/motd-news").map(|s| s.contains("ENABLED=0")).unwrap_or(false);
            let esms = Path::new("/etc/update-motd.d/10-help-text").exists() && !is_executable("/etc/update-motd.d/10-help-text");
            motd_news || esms
        }
        "linux_flatpak_cleanup" => false, // one-shot action
        "linux_firewall" => {
            if has("ufw") {
                sh("ufw status 2>/dev/null | head -n1 | grep -qi active").is_ok()
            } else if has("firewall-cmd") {
                service_active("firewalld")
            } else {
                false
            }
        }
        "linux_auto_updates" => {
            if is_fedora_like() {
                service_enabled("dnf-automatic.timer") || service_enabled("dnf5-automatic.timer")
            } else if is_apt_like() {
                Path::new("/etc/apt/apt.conf.d/20auto-upgrades").exists()
            } else {
                false
            }
        }
        "linux_sysctl_hardening" => Path::new("/etc/sysctl.d/99-voidtweaker-hardening.conf").exists(),
        _ => false,
    }
}

fn is_executable(path: &str) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::metadata(path).map(|m| m.permissions().mode() & 0o111 != 0).unwrap_or(false)
    }
    #[cfg(not(unix))]
    { let _ = path; false }
}

pub(super) fn status_all() -> AppResult<Vec<TweakStatus>> {
    let dns_state = dns::state().ok();
    Ok(catalog::all().into_iter().map(|t| TweakStatus {
        id: t.id.to_string(),
        enabled: is_applied(t.id),
        detail: match t.id {
            "linux_dns_cloudflare" | "linux_dns_quad9" => dns_state.as_ref().map(|s| s.provider.clone()),
            _ => None,
        }
    }).collect())
}

pub(super) fn apply(id: &str) -> AppResult<()> {
    ensure_root()?;
    let mut state = lock()?;
    apply_locked(&mut state, id)?;
    state.backup.save()?;
    Ok(())
}

fn apply_locked(state: &mut EngineState, id: &str) -> AppResult<()> {
    let backup = &mut state.backup;
    match id {
        "linux_swappiness" => {
            backup_file(backup, id, "/etc/sysctl.d/99-voidtweaker.conf")?;
            write_file_root("/etc/sysctl.d/99-voidtweaker.conf", b"vm.swappiness=10\nvm.vfs_cache_pressure=50\n")?;
            let _ = sh("sysctl --system >/dev/null 2>&1 || sysctl -p /etc/sysctl.d/99-voidtweaker.conf >/dev/null 2>&1");
        }
        "linux_cpu_performance" => {
            // store previous governor as command restore
            let prev = fs::read_to_string("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor").unwrap_or_else(|_| "schedutil".into());
            let prev = prev.trim().to_string();
            cmd_backup(backup, id, "cmd://cpu-governor", "sh", vec!["-c".into(), format!("for c in /sys/devices/system/cpu/cpu*/cpufreq/scaling_governor; do echo {} > \"$c\" 2>/dev/null; done", prev)])?;
            let r = sh("for c in /sys/devices/system/cpu/cpu*/cpufreq/scaling_governor; do echo performance > \"$c\"; done");
            if r.is_err() {
                return Err(AppError::new("Не удалось выставить governor (нет cpufreq/sysfs?)."));
            }
        }
        "linux_trim" => {
            if !service_exists("fstrim.timer") && !Path::new("/lib/systemd/system/fstrim.timer").exists() && !Path::new("/usr/lib/systemd/system/fstrim.timer").exists() {
                return Err(AppError::new("fstrim.timer не найден (нужен systemd + util-linux)."));
            }
            let was = service_enabled("fstrim.timer");
            cmd_backup(backup, id, "cmd://fstrim", "sh", vec!["-c".into(), if was { "systemctl enable --now fstrim.timer".into() } else { "systemctl disable --now fstrim.timer".into() }])?;
            sh("systemctl enable --now fstrim.timer").map_err(|e| AppError::new(e))?;
        }
        "linux_dns_cloudflare" => { dns::apply(backup, id, "cloudflare")?; }
        "linux_dns_quad9" => { dns::apply(backup, id, "quad9")?; }
        "linux_ubuntu_telemetry" => {
            // apport
            if Path::new("/etc/default/apport").exists() || is_apt_like() {
                backup_file(backup, id, "/etc/default/apport")?;
                write_file_root("/etc/default/apport", b"enabled=0\n")?;
            }
            // popularity-contest
            if Path::new("/etc/default/popularity-contest").exists() {
                backup_file(backup, id, "/etc/default/popularity-contest")?;
                write_file_root("/etc/default/popularity-contest", b"PARTICIPATE=\"no\"\n")?;
            }
            // ubuntu-report
            if has("ubuntu-report") {
                let _ = sh("ubuntu-report -f send no 2>/dev/null; true");
            }
            // disable services
            for svc in ["whoopsie.service", "apport.service", "apport-autoreport.service", "ua-messaging.timer", "ua-messaging.service"] {
                if service_exists(svc) || service_enabled(svc) || service_active(svc) {
                    let was_enabled = service_enabled(svc);
                    let was_active = service_active(svc);
                    cmd_backup(backup, id, &format!("cmd://svc-{}", svc), "sh", vec!["-c".into(), format!(
                        "{}{}",
                        if was_enabled { format!("systemctl enable {} 2>/dev/null; ", svc) } else { format!("systemctl disable {} 2>/dev/null; ", svc) },
                        if was_active { format!("systemctl start {} 2>/dev/null; ", svc) } else { format!("systemctl stop {} 2>/dev/null; ", svc) }
                    )])?;
                    let _ = sh(&format!("systemctl disable --now {} 2>/dev/null", svc));
                }
            }
        }
        "linux_disable_apport" => {
            if Path::new("/etc/default/apport").exists() || is_apt_like() {
                backup_file(backup, id, "/etc/default/apport")?;
                write_file_root("/etc/default/apport", b"enabled=0\n")?;
            }
            for svc in ["whoopsie.service", "apport.service"] {
                if service_exists(svc) || service_enabled(svc) || service_active(svc) {
                    let was_enabled = service_enabled(svc);
                    let was_active = service_active(svc);
                    cmd_backup(backup, id, &format!("cmd://svc-{}", svc), "sh", vec!["-c".into(), format!(
                        "{}{}",
                        if was_enabled { format!("systemctl enable {} 2>/dev/null; ", svc) } else { format!("systemctl disable {} 2>/dev/null; ", svc) },
                        if was_active { format!("systemctl start {} 2>/dev/null; ", svc) } else { format!("systemctl stop {} 2>/dev/null; ", svc) }
                    )])?;
                    let _ = sh(&format!("systemctl disable --now {} 2>/dev/null", svc));
                }
            }
        }
        "linux_fedora_telemetry" => {
            if !is_fedora_like() { return Err(AppError::new("Твик предназначен для Fedora/RHEL-подобных систем.")); }
            let conf = "/etc/dnf/dnf.conf";
            if Path::new(conf).exists() {
                backup_file(backup, id, conf)?;
                let mut content = fs::read_to_string(conf).unwrap_or_default();
                if content.to_lowercase().contains("countme=") {
                    // rough replace
                    let mut out = String::new();
                    for line in content.lines() {
                        if line.trim().to_lowercase().starts_with("countme") { out.push_str("countme=false\n"); }
                        else { out.push_str(line); out.push('\n'); }
                    }
                    content = out;
                } else {
                    if !content.ends_with('\n') { content.push('\n'); }
                    content.push_str("countme=false\n");
                }
                write_file_root(conf, content.as_bytes())?;
            }
            for svc in ["dnf-makecache.timer", "dnf-countme.timer"] {
                if service_exists(svc) || service_enabled(svc) {
                    let was_enabled = service_enabled(svc);
                    cmd_backup(backup, id, &format!("cmd://{}", svc), "sh", vec!["-c".into(), if was_enabled { format!("systemctl enable --now {} 2>/dev/null", svc) } else { format!("systemctl disable --now {} 2>/dev/null", svc) }])?;
                    let _ = sh(&format!("systemctl disable --now {} 2>/dev/null", svc));
                }
            }
        }
        "linux_pkgstats" => {
            if !is_arch_like() && !service_exists("pkgstats.timer") { return Err(AppError::new("pkgstats.timer не найден (актуально для Arch).")); }
            let was_enabled = service_enabled("pkgstats.timer");
            cmd_backup(backup, id, "cmd://pkgstats", "sh", vec!["-c".into(), if was_enabled { "systemctl unmask pkgstats.timer 2>/dev/null; systemctl enable pkgstats.timer 2>/dev/null".into() } else { "systemctl disable --now pkgstats.timer 2>/dev/null".into() }])?;
            let _ = sh("systemctl disable --now pkgstats.timer 2>/dev/null; systemctl mask pkgstats.timer 2>/dev/null");
        }
        "linux_snap_disable" => {
            if !is_apt_like() && !service_exists("snapd.service") { return Err(AppError::new("snapd не найден.")); }
            for svc in ["snapd.socket", "snapd.service", "snapd.seeded.service"] {
                if service_exists(svc) || service_enabled(svc) || service_active(svc) {
                    let was_enabled = service_enabled(svc);
                    let was_active = service_active(svc);
                    cmd_backup(backup, id, &format!("cmd://{}", svc), "sh", vec!["-c".into(), format!(
                        "{}{}",
                        if was_enabled { format!("systemctl enable {} 2>/dev/null; ", svc) } else { format!("systemctl disable {} 2>/dev/null; ", svc) },
                        if was_active { format!("systemctl start {} 2>/dev/null; ", svc) } else { format!("systemctl stop {} 2>/dev/null; ", svc) }
                    )])?;
                    let _ = sh(&format!("systemctl disable --now {} 2>/dev/null", svc));
                }
            }
        }
        "linux_snap_block" => {
            if !is_apt_like() { return Err(AppError::new("APT не найден (только для Debian/Ubuntu-подобных).")); }
            backup_file(backup, id, "/etc/apt/preferences.d/nosnap.pref")?;
            let content = b"Package: snapd\nPin: release a=*\nPin-Priority: -10\n";
            write_file_root("/etc/apt/preferences.d/nosnap.pref", content)?;
        }
        "linux_motd_ads" => {
            // motd-news
            if Path::new("/etc/default/motd-news").exists() {
                backup_file(backup, id, "/etc/default/motd-news")?;
                let mut content = fs::read_to_string("/etc/default/motd-news").unwrap_or_default();
                if content.contains("ENABLED=") {
                    let mut out = String::new();
                    for line in content.lines() {
                        if line.trim_start().starts_with("ENABLED=") { out.push_str("ENABLED=0\n"); } else { out.push_str(line); out.push('\n'); }
                    }
                    content = out;
                } else {
                    if !content.ends_with('\n') { content.push('\n'); }
                    content.push_str("ENABLED=0\n");
                }
                write_file_root("/etc/default/motd-news", content.as_bytes())?;
            }
            // disable motd-news timer
            for svc in ["motd-news.timer", "motd-news.service"] {
                if service_exists(svc) || service_enabled(svc) || service_active(svc) {
                    let was_enabled = service_enabled(svc);
                    let was_active = service_active(svc);
                    cmd_backup(backup, id, &format!("cmd://{}", svc), "sh", vec!["-c".into(), format!(
                        "{}{}",
                        if was_enabled { format!("systemctl enable {} 2>/dev/null; ", svc) } else { format!("systemctl disable {} 2>/dev/null; ", svc) },
                        if was_active { format!("systemctl start {} 2>/dev/null; ", svc) } else { format!("systemctl stop {} 2>/dev/null; ", svc) }
                    )])?;
                    let _ = sh(&format!("systemctl disable --now {} 2>/dev/null", svc));
                }
            }
            // chmod -x common ad hooks
            for hook in ["/etc/update-motd.d/10-help-text", "/etc/update-motd.d/50-motd-news", "/etc/update-motd.d/80-livepatch", "/etc/update-motd.d/91-contract-ua-esm-status", "/etc/update-motd.d/95-hwe-eol"] {
                if Path::new(hook).exists() {
                    let mode = file_mode(Path::new(hook)).unwrap_or(0o755);
                    cmd_backup(backup, id, &format!("cmd://chmod-{}", hook.replace('/', "_")), "sh", vec!["-c".into(), format!("chmod {:o} {}", mode, hook)])?;
                    let _ = sh(&format!("chmod -x {}", hook));
                }
            }
        }
        "linux_flatpak_cleanup" => {
            if !has("flatpak") { return Err(AppError::new("flatpak не найден.")); }
            let r = sh("flatpak uninstall --unused -y 2>/dev/null");
            if r.is_err() { return Err(AppError::new("Не удалось очистить Flatpak.")); }
            // no persistent backup needed
        }
        "linux_firewall" => {
            if has("ufw") {
                let status = sh("ufw status").unwrap_or_default();
                let was_active = status.to_lowercase().contains("status: active");
                cmd_backup(backup, id, "cmd://ufw", "sh", vec!["-c".into(), if was_active { "ufw --force enable".into() } else { "ufw --force disable".into() }])?;
                sh("ufw --force enable").map_err(|e| AppError::new(format!("ufw: {e}")))?;
            } else if has("firewall-cmd") || service_exists("firewalld.service") {
                let was_enabled = service_enabled("firewalld.service");
                let was_active = service_active("firewalld.service");
                cmd_backup(backup, id, "cmd://firewalld", "sh", vec!["-c".into(), format!(
                    "{}{}",
                    if was_enabled { "systemctl enable firewalld 2>/dev/null; " } else { "systemctl disable firewalld 2>/dev/null; " },
                    if was_active { "systemctl start firewalld 2>/dev/null; " } else { "systemctl stop firewalld 2>/dev/null; " }
                )])?;
                sh("systemctl enable --now firewalld").map_err(|e| AppError::new(e))?;
            } else {
                return Err(AppError::new("Не найден ufw/firewalld. Установи firewall и повтори."));
            }
        }
        "linux_auto_updates" => {
            if is_fedora_like() {
                let pkg = if has("dnf5") { "dnf5-automatic" } else { "dnf-automatic" };
                let timer = if service_exists("dnf5-automatic.timer") { "dnf5-automatic.timer" } else { "dnf-automatic.timer" };
                // best-effort install hint is not our job; just enable if present
                if !service_exists(timer) && !Path::new("/usr/lib/systemd/system/dnf-automatic.timer").exists() {
                    return Err(AppError::new(format!("{} не найден. Установи пакет {}.", timer, pkg)));
                }
                let was_enabled = service_enabled(timer);
                cmd_backup(backup, id, "cmd://auto-updates", "sh", vec!["-c".into(), if was_enabled { format!("systemctl enable --now {}", timer) } else { format!("systemctl disable --now {}", timer) }])?;
                sh(&format!("systemctl enable --now {}", timer)).map_err(|e| AppError::new(e))?;
            } else if is_apt_like() {
                backup_file(backup, id, "/etc/apt/apt.conf.d/20auto-upgrades")?;
                let content = b"APT::Periodic::Update-Package-Lists \"1\";\nAPT::Periodic::Unattended-Upgrade \"1\";\n";
                write_file_root("/etc/apt/apt.conf.d/20auto-upgrades", content)?;
                let _ = sh("systemctl enable --now unattended-upgrades.service 2>/dev/null");
            } else {
                return Err(AppError::new("Авто-обновления: поддерживаются Debian/Ubuntu и Fedora/RHEL (пока)."));
            }
        }
        "linux_sysctl_hardening" => {
            backup_file(backup, id, "/etc/sysctl.d/99-voidtweaker-hardening.conf")?;
            let content = b"kernel.kptr_restrict=1\nkernel.dmesg_restrict=1\nfs.protected_symlinks=1\nfs.protected_hardlinks=1\nkernel.kexec_load_disabled=1\nnet.ipv4.conf.all.rp_filter=1\nnet.ipv4.conf.default.rp_filter=1\n";
            write_file_root("/etc/sysctl.d/99-voidtweaker-hardening.conf", content)?;
            let _ = sh("sysctl --system >/dev/null 2>&1 || sysctl -p /etc/sysctl.d/99-voidtweaker-hardening.conf >/dev/null 2>&1");
        }
        other => return Err(AppError::new(format!("Твик {other} не найден."))),
    }
    Ok(())
}

pub(super) fn set_dns(provider_id: &str) -> AppResult<()> {
    ensure_root()?;
    let mut state = lock()?;
    dns::apply(&mut state.backup, "linux_dns_provider", provider_id)?;
    state.backup.save()?;
    Ok(())
}

pub(super) fn revert(id: &str) -> AppResult<()> {
    ensure_root()?;
    let mut state = lock()?;
    revert_locked(&mut state, id)?;
    state.backup.save()?;
    Ok(())
}

fn revert_locked(state: &mut EngineState, id: &str) -> AppResult<()> {
    let entries = state.backup.entries_for(id);
    let mut errors = Vec::new();
    for entry in &entries {
        if let Err(e) = restore_entry(entry) {
            errors.push(format!("{}: {}", entry.resource, e));
        }
    }
    state.backup.remove_tweak(id);
    state.backup.save()?;
    if errors.is_empty() { Ok(()) } else { Err(AppError::new(errors.join("\n"))) }
}

pub(super) fn revert_all() -> AppResult<()> {
    ensure_root()?;
    let mut state = lock()?;
    let ids = state.backup.tweak_ids();
    let mut errors = Vec::new();
    for id in ids {
        if let Err(e) = revert_locked(&mut state, &id) { errors.push(format!("{id}: {e}")); }
    }
    state.backup.clear();
    state.backup.save()?;
    if errors.is_empty() { Ok(()) } else { Err(AppError::new(errors.join("\n"))) }
}

pub(super) fn backup_path() -> AppResult<std::path::PathBuf> {
    lock().map(|state| state.backup.path().to_path_buf())
}
