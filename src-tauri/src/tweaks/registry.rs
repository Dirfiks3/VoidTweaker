use crate::{
    error::{AppError, AppResult},
    tweaks::backup::{BackupEntry, BackupStore, OriginalValue},
};
use std::io;
use winreg::{
    enums::{KEY_READ, RegType},
    RegKey, RegValue,
};

/// Адрес значения реестра: `HKLM\SOFTWARE\...` + имя значения.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryTarget {
    pub hive: String,
    pub path: String,
    pub name: String,
}

impl RegistryTarget {
    pub fn new(hive: &str, path: &str, name: &str) -> Self {
        Self {
            hive: hive.to_string(),
            path: path.to_string(),
            name: name.to_string(),
        }
    }

    pub fn resource(&self) -> String {
        format!("{}\\{}\\{}", self.hive, self.path, self.name)
    }

    pub fn from_resource(resource: &str) -> Option<Self> {
        let (tail, name) = resource.rsplit_once('\\')?;
        let (hive, path) = tail.split_once('\\')?;
        Some(Self::new(hive, path, name))
    }

    fn root_io(&self) -> io::Result<&'static RegKey> {
        match self.hive.to_ascii_uppercase().as_str() {
            "HKLM" | "HKEY_LOCAL_MACHINE" => Ok(winreg::HKLM),
            "HKCU" | "HKEY_CURRENT_USER" => Ok(winreg::HKCU),
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("Hive {} не поддерживается.", self.hive),
            )),
        }
    }

    fn open_io(&self, write: bool) -> io::Result<RegKey> {
        // Политические ветви часто отсутствуют. Создаём их при записи.
        if write {
            self.root_io()?.create_subkey(&self.path).map(|(key, _)| key)
        } else {
            self.root_io()?
                .open_subkey_with_flags(&self.path, KEY_READ)
        }
    }

    fn open(&self, write: bool) -> AppResult<RegKey> {
        self.open_io(write).map_err(|e| {
            AppError::new(format!(
                "Открытие {} не вышло: {e}. Нужны права администратора?",
                self.resource()
            ))
        })
    }
}

fn is_not_found(error: &io::Error) -> bool {
    error.raw_os_error() == Some(2) || error.kind() == io::ErrorKind::NotFound
}

/// `Ok(None)` означает: ключа или значения нет.
pub fn read_raw_io(target: &RegistryTarget) -> io::Result<Option<RegValue<'static>>> {
    let key = match target.open_io(false) {
        Ok(key) => key,
        Err(error) if is_not_found(&error) => return Ok(None),
        Err(error) => return Err(error),
    };

    match key.get_raw_value(&target.name) {
        Ok(value) => Ok(Some(value)),
        Err(error) if is_not_found(&error) => Ok(None),
        Err(error) => Err(error),
    }
}

pub fn read_raw(target: &RegistryTarget) -> AppResult<Option<RegValue<'static>>> {
    read_raw_io(target).map_err(AppError::from)
}

/// Проверяет существование ключа, не создавая его.
pub fn key_exists(target: &RegistryTarget) -> bool {
    target.open_io(false).is_ok()
}

pub fn raw_u32(value: &RegValue<'_>) -> Option<u32> {
    if value.vtype != RegType::REG_DWORD || value.bytes.len() < 4 {
        return None;
    }
    let bytes: [u8; 4] = value.bytes[..4].try_into().ok()?;
    Some(u32::from_le_bytes(bytes))
}

pub fn matches_u32(target: &RegistryTarget, expected: u32) -> bool {
    read_raw(target)
        .ok()
        .flatten()
        .as_ref()
        .and_then(raw_u32)
        == Some(expected)
}

fn record_original(
    backup: &mut BackupStore,
    tweak_id: &str,
    target: &RegistryTarget,
) -> AppResult<()> {
    let original = match read_raw_io(target)? {
        Some(value) => OriginalValue::Registry {
            vtype: value.vtype as u32,
            bytes: value.bytes.to_vec(),
        },
        None => OriginalValue::Missing,
    };
    backup.record(tweak_id, &target.resource(), original)
}

pub fn write_u32(
    backup: &mut BackupStore,
    tweak_id: &str,
    target: &RegistryTarget,
    value: u32,
) -> AppResult<()> {
    record_original(backup, tweak_id, target)?;
    let key = target.open(true)?;
    key.set_value(&target.name, &value)?;
    Ok(())
}

pub fn write_string(
    backup: &mut BackupStore,
    tweak_id: &str,
    target: &RegistryTarget,
    value: &str,
) -> AppResult<()> {
    record_original(backup, tweak_id, target)?;
    let key = target.open(true)?;
    key.set_value(&target.name, &value.to_string())?;
    Ok(())
}

fn reg_type_from_u32(raw: u32) -> AppResult<RegType> {
    match raw {
        0 => Ok(RegType::REG_NONE),
        1 => Ok(RegType::REG_SZ),
        2 => Ok(RegType::REG_EXPAND_SZ),
        3 => Ok(RegType::REG_BINARY),
        4 => Ok(RegType::REG_DWORD),
        5 => Ok(RegType::REG_MULTI_SZ),
        7 => Ok(RegType::REG_QWORD),
        other => Err(AppError::new(format!(
            "Тип REG_{other} не поддерживается"
        ))),
    }
}

pub fn restore(entry: &BackupEntry) -> AppResult<()> {
    let target = RegistryTarget::from_resource(&entry.resource).ok_or_else(|| {
        AppError::new(format!("Ресурс реестра неверный: {}", entry.resource))
    })?;

    match &entry.original {
        OriginalValue::Missing => delete_value_raw(&target),
        OriginalValue::Registry { vtype, bytes } => {
            let key = target.open(true)?;
            key.set_raw_value(
                &target.name,
                &RegValue {
                    vtype: reg_type_from_u32(*vtype)?,
                    bytes: bytes.clone().into(),
                },
            )?;
            Ok(())
        }
        other => Err(AppError::new(format!(
            "Бэкап реестра не найден. Получено: {other:?}"
        ))),
    }
}

fn delete_value_raw(target: &RegistryTarget) -> AppResult<()> {
    match target.open(true)?.delete_value(&target.name) {
        Ok(()) => Ok(()),
        Err(error) if is_not_found(&error) => Ok(()),
        Err(error) => Err(error.into()),
    }
}

