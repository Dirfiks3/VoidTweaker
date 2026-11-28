use crate::error::{AppError, AppResult};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{PathBuf, Path},
    time::{SystemTime, UNIX_EPOCH},
};

/// Что именно было до применения твика. Используется для точного отката.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum OriginalValue {
    Registry {
        vtype: u32,
        bytes: Vec<u8>,
    },
    Service {
        start_type: String,
        running: bool,
    },
    PowerScheme {
        guid: String,
    },
    Dns {
        interfaces: Vec<DnsInterfaceBackup>,
    },
    /// Состояние внешней утилиты восстанавливается повторным запуском команды.
    Command {
        program: String,
        args: Vec<String>,
    },
    /// Исходное состояние задачи планировщика Windows.
    ScheduledTask {
        name: String,
        enabled: bool,
    },
    /// Значения не было. При откате нужно удалить ключ или значение.
    Missing,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DnsInterfaceBackup {
    pub guid: String,
    pub name: String,
    pub name_server: String,
    pub dhcp_name_server: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupEntry {
    pub tweak_id: String,
    /// Стабильный идентификатор ресурса, например `HKLM\SOFTWARE\...\Value`
    /// или `service://DiagTrack`.
    pub resource: String,
    pub original: OriginalValue,
    pub saved_at: i64,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BackupFile {
    version: u32,
    entries: Vec<BackupEntry>,
}

/// Хранилище бэкапов в `%LOCALAPPDATA%\VoidTweaker\backup.json`.
#[derive(Debug)]
pub struct BackupStore {
    path: PathBuf,
    file: BackupFile,
}

impl BackupStore {
    pub fn load() -> AppResult<Self> {
        let path = backup_path()?;
        let file = match fs::read_to_string(&path) {
            Ok(raw) => serde_json::from_str::<BackupFile>(&raw).unwrap_or_default(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => BackupFile::default(),
            Err(error) => return Err(error.into()),
        };

        Ok(Self {
            path,
            file: BackupFile {
                version: 1,
                entries: file.entries,
            },
        })
    }

    pub fn save(&self) -> AppResult<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(&self.file)?;
        fs::write(&self.path, json)?;
        Ok(())
    }

    /// Бэкап пишется только один раз для конкретного ресурса.
    pub fn record(
        &mut self,
        tweak_id: &str,
        resource: &str,
        original: OriginalValue,
    ) -> AppResult<()> {
        if self.file.entries.iter().any(|e| e.resource == resource) {
            return Ok(());
        }

        self.file.entries.push(BackupEntry {
            tweak_id: tweak_id.to_string(),
            resource: resource.to_string(),
            original,
            saved_at: now_secs(),
        });
        self.save()
    }

    pub fn entry_for(&self, resource: &str) -> Option<BackupEntry> {
        self.file
            .entries
            .iter()
            .find(|entry| entry.resource == resource)
            .cloned()
    }

    pub fn entries_for(&self, tweak_id: &str) -> Vec<BackupEntry> {
        self.file
            .entries
            .iter()
            .filter(|entry| entry.tweak_id == tweak_id)
            .cloned()
            .collect()
    }

    pub fn tweak_ids(&self) -> Vec<String> {
        let mut ids: Vec<String> = self
            .file
            .entries
            .iter()
            .map(|entry| entry.tweak_id.clone())
            .collect();
        ids.sort();
        ids.dedup();
        ids
    }

    pub fn remove_tweak(&mut self, tweak_id: &str) {
        self.file.entries.retain(|e| e.tweak_id != tweak_id);
    }

    pub fn clear(&mut self) {
        self.file.entries.clear();
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Default for BackupStore {
    fn default() -> Self {
        Self {
            path: backup_path().unwrap_or_else(|_| PathBuf::from("backup.json")),
            file: BackupFile::default(),
        }
    }
}

pub fn backup_path() -> AppResult<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("USERPROFILE")
                .map(|p| PathBuf::from(p).join("AppData").join("Local"))
        })
        .ok_or_else(|| AppError::new("%LOCALAPPDATA% не найден."))?;

    Ok(local.join("VoidTweaker").join("backup.json"))
}

fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}
