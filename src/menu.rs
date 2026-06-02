use crate::error::{RcmError, Result};
use std::fmt;
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_READ, REG_SZ, RegCloseKey, RegCreateKeyW, RegDeleteTreeW,
    RegOpenKeyExW, RegSetValueExW,
};
use windows::core::PCWSTR;

const CLASSIC_MENU_CLSID_PATH: &str =
    r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}";
/// Classic context menu CLSID → InprocServer32 registry path.
const CLASSIC_MENU_INPROC_PATH: &str =
    r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "cli", derive(clap::ValueEnum))]
pub enum MenuStyle {
    Windows11,
    Classic,
}

impl MenuStyle {
    /// Apply this menu style to the system.
    pub fn set(self) -> Result<()> {
        match self {
            Self::Classic => enable_classic_context_menu(),
            Self::Windows11 => restore_windows11_context_menu(),
        }
    }

    /// Query the current system menu style (falls back to Windows 11).
    pub fn current() -> Self {
        Self::try_current().unwrap_or(Self::Windows11)
    }

    pub fn toggled(self) -> Self {
        match self {
            Self::Windows11 => Self::Classic,
            Self::Classic => Self::Windows11,
        }
    }

    pub fn is_classic(self) -> bool {
        matches!(self, Self::Classic)
    }

    /// Check whether this style is currently active on the system.
    pub fn is_enabled(self) -> bool {
        Self::current() == self
    }

    /// Query the current system menu style (fallible).
    pub fn try_current() -> Result<Self> {
        if is_classic_key_present()? {
            Ok(Self::Classic)
        } else {
            Ok(Self::Windows11)
        }
    }
}

impl fmt::Display for MenuStyle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Windows11 => write!(f, "Windows 11"),
            Self::Classic => write!(f, "Classic"),
        }
    }
}

/// Alias for `MenuStyle`.
pub type ContextMenuStyle = MenuStyle;

// ---------------------------------------------------------------------------
// Internal helpers
// ---------------------------------------------------------------------------

fn is_classic_key_present() -> Result<bool> {
    match open_registry_key(CLASSIC_MENU_INPROC_PATH) {
        Ok(_) => Ok(true),
        Err(error) if error.is_registry_not_found() => Ok(false),
        Err(error) => Err(error),
    }
}

fn enable_classic_context_menu() -> Result<()> {
    let key = create_registry_key(CLASSIC_MENU_INPROC_PATH)?;
    let empty_wide_string: [u8; 2] = [0, 0];

    unsafe {
        RegSetValueExW(
            key.raw(),
            PCWSTR::null(),
            Some(0),
            REG_SZ,
            Some(&empty_wide_string),
        )
        .ok()
        .map_err(|error| {
            RcmError::Registry(format!(
                "Failed to set the default InprocServer32 value: {error}"
            ))
        })?;
    }

    Ok(())
}

fn restore_windows11_context_menu() -> Result<()> {
    delete_registry_tree(CLASSIC_MENU_INPROC_PATH)?;
    delete_registry_tree(CLASSIC_MENU_CLSID_PATH)?;
    Ok(())
}

fn open_registry_key(path: &str) -> Result<RegistryKey> {
    let wide_path = to_wide_null(path);
    let mut key = HKEY::default();

    unsafe {
        let result = RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(wide_path.as_ptr()),
            Some(0),
            KEY_READ,
            &mut key,
        );

        if result.0 == 2 {
            return Err(RcmError::RegistryKeyNotFound(path.to_owned()));
        }

        result.ok().map_err(|error| {
            RcmError::Registry(format!("Failed to open registry key '{path}': {error}"))
        })?;
    }

    Ok(RegistryKey(key))
}

fn create_registry_key(path: &str) -> Result<RegistryKey> {
    let wide_path = to_wide_null(path);
    let mut key = HKEY::default();

    unsafe {
        RegCreateKeyW(HKEY_CURRENT_USER, PCWSTR(wide_path.as_ptr()), &mut key)
            .ok()
            .map_err(|error| {
                RcmError::Registry(format!("Failed to create registry key '{path}': {error}"))
            })?;
    }

    Ok(RegistryKey(key))
}

fn delete_registry_tree(path: &str) -> Result<()> {
    let wide_path = to_wide_null(path);

    unsafe {
        let result = RegDeleteTreeW(HKEY_CURRENT_USER, PCWSTR(wide_path.as_ptr()));
        if result.is_ok() || result.0 == 2 {
            Ok(())
        } else {
            result.ok().map_err(|error| {
                RcmError::Registry(format!("Failed to delete registry key '{path}': {error}"))
            })
        }
    }
}

fn to_wide_null(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

struct RegistryKey(HKEY);

impl RegistryKey {
    fn raw(&self) -> HKEY {
        self.0
    }
}

impl Drop for RegistryKey {
    fn drop(&mut self) {
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggles_styles() {
        assert_eq!(MenuStyle::Windows11.toggled(), MenuStyle::Classic);
        assert_eq!(MenuStyle::Classic.toggled(), MenuStyle::Windows11);
    }

    #[test]
    fn builds_inproc_registry_path() {
        assert_eq!(
            CLASSIC_MENU_INPROC_PATH,
            r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32"
        );
    }
}
