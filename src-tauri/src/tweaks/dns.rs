use crate::{
    error::{AppError, AppResult},
    tweaks::backup::{BackupEntry, BackupStore, DnsInterfaceBackup, OriginalValue},
};
use serde::Serialize;

const RESOURCE: &str = "dns://interfaces";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DnsProvider {
    pub id: String,
    pub label: String,
    pub servers: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DnsInterfaceView {
    pub guid: String,
    pub name: String,
    pub name_server: String,
    pub dhcp_name_server: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DnsState {
    pub provider: String,
    pub servers: String,
    pub interfaces: Vec<DnsInterfaceView>,
}

pub fn providers() -> Vec<DnsProvider> {
    vec![
        DnsProvider { id: "system".into(), label: "Системный".into(), servers: String::new() },
        DnsProvider { id: "cloudflare".into(), label: "Cloudflare 1.1.1.1".into(), servers: "1.1.1.1,1.0.0.1".into() },
        DnsProvider { id: "quad9".into(), label: "Quad9 9.9.9.9".into(), servers: "9.9.9.9,149.112.112.112".into() },
    ]
}

fn provider_by_id(id: &str) -> AppResult<DnsProvider> {
    providers()
        .into_iter()
        .find(|p| p.id == id)
        .ok_or_else(|| AppError::new(format!("DNS-провайдер {id} не найден.")))
}

#[cfg(windows)]
mod imp {
    use super::*;
    use crate::tweaks::process;
    use winreg::RegKey;

    const INTERFACES_KEY: &str = r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces";
    const CONNECTION_KEY: &str =
        r"SYSTEM\CurrentControlSet\Control\Network\{4D36E972-E325-11CE-BFC1-08002BE10318}";

    fn value_string(key: &RegKey, name: &str) -> String {
        key.get_value::<String, _>(name).unwrap_or_default()
    }

    pub fn interfaces() -> AppResult<Vec<DnsInterfaceBackup>> {
        let root = winreg::HKLM.open_subkey(INTERFACES_KEY)?;
        let mut result = Vec::new();

        for guid in root.enum_keys().flatten() {
            if !guid.starts_with('{') {
                continue;
            }
            let Ok(key) = root.open_subkey(&guid) else { continue; };
            let name_server = value_string(&key, "NameServer");
            let dhcp_name_server = value_string(&key, "DhcpNameServer");
            let name = interface_name(&guid).unwrap_or_default();
            if name.is_empty() && name_server.is_empty() && dhcp_name_server.is_empty() {
                continue;
            }
            result.push(DnsInterfaceBackup { guid: guid.clone(), name, name_server, dhcp_name_server });
        }
        Ok(result)
    }

    fn interface_name(guid: &str) -> AppResult<String> {
        let path = format!(r"{CONNECTION_KEY}\{guid}\Connection");
        let key = winreg::HKLM.open_subkey(path)?;
        Ok(value_string(&key, "Name"))
    }

    pub fn state() -> AppResult<DnsState> {
        let list = interfaces()?;
        let joined = list.iter().map(|iface| iface.name_server.as_str()).collect::<Vec<_>>().join(",");
        let mut provider = "system".to_string();
        for candidate in providers() {
            if candidate.servers.is_empty() { continue; }
            let primary = candidate.servers.split(',').next().unwrap_or_default();
            if joined.contains(primary) { provider = candidate.id; break; }
        }
        let servers = provider_by_id(&provider)?.servers;
        Ok(DnsState {
            provider,
            servers,
            interfaces: list.into_iter().map(|iface| DnsInterfaceView {
                guid: iface.guid, name: iface.name, name_server: iface.name_server, dhcp_name_server: iface.dhcp_name_server,
            }).collect(),
        })
    }

    pub fn apply(backup: &mut BackupStore, tweak_id: &str, provider_id: &str) -> AppResult<()> {
        let provider = provider_by_id(provider_id)?;
        let list = interfaces()?;
        backup.record(tweak_id, RESOURCE, OriginalValue::Dns { interfaces: list.clone() })?;

        if provider.servers.is_empty() {
            if let Some(entry) = backup.entry_for(RESOURCE) {
                if let OriginalValue::Dns { interfaces } = &entry.original {
                    return restore_interfaces(interfaces);
                }
            }
            return restore_interfaces(&list);
        }

        let mut parts = provider.servers.split(',');
        let primary = parts.next().unwrap_or_default();
        let secondary = parts.next();
        for iface in list.iter().filter(|i| !i.name.is_empty()) {
            process::run_relaxed("netsh.exe", &["interface", "ipv4", "set", "dnsservers", &format!("name={}", iface.name), "static", primary, "primary"])?;
            if let Some(secondary) = secondary {
                process::run_relaxed("netsh.exe", &["interface", "ipv4", "add", "dnsservers", &format!("name={}", iface.name), secondary, "index=2"])?;
            }
        }
        Ok(())
    }

    pub fn restore(entry: &BackupEntry) -> AppResult<()> {
        let OriginalValue::Dns { interfaces } = &entry.original else {
            return Err(AppError::new("Бэкап DNS не найден."));
        };
        restore_interfaces(interfaces)
    }

    fn restore_interfaces(interfaces: &[DnsInterfaceBackup]) -> AppResult<()> {
        for iface in interfaces.iter().filter(|i| !i.name.is_empty()) {
            let originals = split_servers(&iface.name_server);
            if originals.is_empty() {
                process::run_relaxed("netsh.exe", &["interface", "ipv4", "set", "dnsservers", &format!("name={}", iface.name), "source=dhcp"])?;
                continue;
            }
            process::run_relaxed("netsh.exe", &["interface", "ipv4", "set", "dnsservers", &format!("name={}", iface.name), "static", &originals[0], "primary"])?;
            for (index, server) in originals.iter().skip(1).enumerate() {
                process::run_relaxed("netsh.exe", &["interface", "ipv4", "add", "dnsservers", &format!("name={}", iface.name), server, &format!("index={}", index + 2)])?;
            }
        }
        Ok(())
    }

    fn split_servers(raw: &str) -> Vec<String> {
        raw.split([',', ' ']).map(str::trim).filter(|s| !s.is_empty()).map(|s| s.to_string()).collect()
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;
    use std::process::Command;

    fn run(cmd: &str, args: &[&str]) -> Result<String, String> {
        let out = Command::new(cmd).args(args).output().map_err(|e| e.to_string())?;
        let mut s = String::from_utf8_lossy(&out.stdout).to_string();
        if s.trim().is_empty() { s = String::from_utf8_lossy(&out.stderr).to_string(); }
        if out.status.success() { Ok(s) } else { Err(s.trim().to_string()) }
    }

    fn default_iface() -> Option<String> {
        let out = run("sh", &["-c", "ip route show default 2>/dev/null | awk '{print $5; exit}'"]).ok()?;
        let name = out.trim().to_string();
        if name.is_empty() { None } else { Some(name) }
    }

    fn current_dns() -> String {
        // try resolvectl
        if let Ok(out) = run("sh", &["-c", "resolvectl status 2>/dev/null | awk -F': ' '/DNS Servers/{print $2; exit}'"]) {
            let v = out.trim().to_string();
            if !v.is_empty() { return v; }
        }
        if let Ok(out) = run("sh", &["-c", "awk '/^nameserver/{print $2}' /etc/resolv.conf 2>/dev/null | head -n2 | paste -sd, -"]) {
            return out.trim().to_string();
        }
        String::new()
    }

    pub fn state() -> AppResult<DnsState> {
        let servers_now = current_dns();
        let mut provider = "system".to_string();
        for candidate in providers() {
            if candidate.servers.is_empty() { continue; }
            let primary = candidate.servers.split(',').next().unwrap_or_default();
            if servers_now.contains(primary) { provider = candidate.id; break; }
        }
        let servers = provider_by_id(&provider)?.servers;
        let iface = default_iface().unwrap_or_else(|| "default".into());
        Ok(DnsState {
            provider,
            servers,
            interfaces: vec![DnsInterfaceView {
                guid: iface.clone(),
                name: iface,
                name_server: servers_now,
                dhcp_name_server: String::new(),
            }],
        })
    }

    pub fn apply(backup: &mut BackupStore, tweak_id: &str, provider_id: &str) -> AppResult<()> {
        let provider = provider_by_id(provider_id)?;
        let iface = default_iface().ok_or_else(|| AppError::new("Не найден сетевой интерфейс по умолчанию."))?;
        let prev = current_dns();
        backup.record(tweak_id, RESOURCE, OriginalValue::Command {
            program: "voidtweaker-dns".into(),
            args: vec![prev],
        })?;

        if provider.servers.is_empty() {
            // revert to automatic
            let _ = run("resolvectl", &["revert", &iface]);
            return Ok(());
        }
        let servers: Vec<&str> = provider.servers.split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
        let mut args = vec!["dns", iface.as_str()];
        args.extend(servers.iter().copied());
        run("resolvectl", &args).map_err(|e| AppError::new(format!("resolvectl dns: {e}")))?;
        let _ = run("resolvectl", &["domain", &iface, "~."]); 
        Ok(())
    }

    pub fn restore(entry: &BackupEntry) -> AppResult<()> {
        let iface = default_iface().ok_or_else(|| AppError::new("Не найден сетевой интерфейс по умолчанию."))?;
        match &entry.original {
            OriginalValue::Command { args, .. } => {
                let prev = args.get(0).cloned().unwrap_or_default();
                if prev.trim().is_empty() {
                    let _ = run("resolvectl", &["revert", &iface]);
                } else {
                    let servers: Vec<&str> = prev.split([',',' ']).map(str::trim).filter(|s| !s.is_empty()).collect();
                    if servers.is_empty() {
                        let _ = run("resolvectl", &["revert", &iface]);
                    } else {
                        let mut cmd = vec!["dns", iface.as_str()];
                        cmd.extend(servers);
                        let _ = run("resolvectl", &cmd);
                    }
                }
                Ok(())
            }
            OriginalValue::Dns { .. } => {
                // shouldn't happen on linux, but be safe
                let _ = run("resolvectl", &["revert", &iface]);
                Ok(())
            }
            _ => Err(AppError::new("Бэкап DNS не найден.")),
        }
    }
}

pub fn state() -> AppResult<DnsState> { imp::state() }
pub fn apply(backup: &mut BackupStore, tweak_id: &str, provider_id: &str) -> AppResult<()> { imp::apply(backup, tweak_id, provider_id) }
pub fn restore(entry: &BackupEntry) -> AppResult<()> { imp::restore(entry) }
