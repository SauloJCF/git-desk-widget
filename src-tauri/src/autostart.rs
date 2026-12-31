//! Registro de inicialização automática junto com o Windows (HKCU\...\Run).

#[cfg(windows)]
mod win {
    use std::ptr;
    use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW,
        RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_OPTION_NON_VOLATILE,
        REG_SZ,
    };

    const RUN_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
    const DEFAULT_VALUE_NAME: &str = "GitDeskWidget";

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub fn set_autostart_for(value_name: &str, enabled: bool) -> Result<(), String> {
        let subkey_w = to_wide(RUN_SUBKEY);
        let value_w = to_wide(value_name);
        let mut hkey: HKEY = ptr::null_mut();

        let status = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                subkey_w.as_ptr(),
                0,
                ptr::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_WRITE,
                ptr::null(),
                &mut hkey,
                ptr::null_mut(),
            )
        };

        if status != ERROR_SUCCESS {
            return Err(format!(
                "Não foi possível abrir chave Run do registro do Windows (erro {status})"
            ));
        }

        let result = if enabled {
            let exe_path = std::env::current_exe()
                .map_err(|e| format!("Não foi possível determinar caminho do executável: {e}"))?;
            let command = format!("\"{}\"", exe_path.display());
            let data_w = to_wide(&command);
            let byte_len = (data_w.len() * std::mem::size_of::<u16>()) as u32;

            let set_status = unsafe {
                RegSetValueExW(
                    hkey,
                    value_w.as_ptr(),
                    0,
                    REG_SZ,
                    data_w.as_ptr() as *const u8,
                    byte_len,
                )
            };

            if set_status != ERROR_SUCCESS {
                Err(format!(
                    "Falha ao gravar inicialização automática no registro (erro {set_status})"
                ))
            } else {
                Ok(())
            }
        } else {
            let del_status = unsafe { RegDeleteValueW(hkey, value_w.as_ptr()) };
            if del_status != ERROR_SUCCESS && del_status != ERROR_FILE_NOT_FOUND {
                Err(format!(
                    "Falha ao remover inicialização automática do registro (erro {del_status})"
                ))
            } else {
                Ok(())
            }
        };

        unsafe {
            RegCloseKey(hkey);
        }

        result
    }

    pub fn is_autostart_enabled_for(value_name: &str) -> bool {
        let subkey_w = to_wide(RUN_SUBKEY);
        let value_w = to_wide(value_name);
        let mut hkey: HKEY = ptr::null_mut();

        let status = unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                subkey_w.as_ptr(),
                0,
                KEY_READ,
                &mut hkey,
            )
        };

        if status != ERROR_SUCCESS {
            return false;
        }

        let mut value_type: u32 = 0;
        let mut data_len: u32 = 0;
        let query_status = unsafe {
            RegQueryValueExW(
                hkey,
                value_w.as_ptr(),
                ptr::null_mut(),
                &mut value_type,
                ptr::null_mut(),
                &mut data_len,
            )
        };

        unsafe {
            RegCloseKey(hkey);
        }

        query_status == ERROR_SUCCESS && value_type == REG_SZ && data_len > 0
    }

    pub fn set_autostart(enabled: bool) -> Result<(), String> {
        set_autostart_for(DEFAULT_VALUE_NAME, enabled)
    }

    pub fn is_autostart_enabled() -> bool {
        is_autostart_enabled_for(DEFAULT_VALUE_NAME)
    }
}

pub fn set_autostart(enabled: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        win::set_autostart(enabled)
    }
    #[cfg(not(windows))]
    {
        let _ = enabled;
        Ok(())
    }
}

pub fn is_autostart_enabled() -> bool {
    #[cfg(windows)]
    {
        win::is_autostart_enabled()
    }
    #[cfg(not(windows))]
    {
        false
    }
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg(windows)]
    fn windows_registry_autostart_roundtrip() {
        const TEST_KEY: &str = "GitDeskWidgetUnitTest";

        super::win::set_autostart_for(TEST_KEY, false).unwrap();
        assert!(!super::win::is_autostart_enabled_for(TEST_KEY));

        super::win::set_autostart_for(TEST_KEY, true).unwrap();
        assert!(super::win::is_autostart_enabled_for(TEST_KEY));

        super::win::set_autostart_for(TEST_KEY, false).unwrap();
        assert!(!super::win::is_autostart_enabled_for(TEST_KEY));
    }
}
