//! Armazenamento seguro de tokens usando o Gerenciador de Credenciais do Windows (Credential Manager).

pub const GITHUB_TOKEN_TARGET: &str = "git-desk-widget:github_token";
pub const GITLAB_TOKEN_TARGET: &str = "git-desk-widget:gitlab_token";

#[cfg(windows)]
mod win {
    use std::ffi::c_void;
    use std::ptr;
    use windows_sys::Win32::Foundation::{GetLastError, ERROR_NOT_FOUND, FILETIME};
    use windows_sys::Win32::Security::Credentials::{
        CredDeleteW, CredFree, CredReadW, CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE,
        CRED_TYPE_GENERIC,
    };

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub fn get_secret(target: &str) -> Result<Option<String>, String> {
        let target_w = to_wide(target);
        let mut cred_ptr: *mut CREDENTIALW = ptr::null_mut();

        let ok = unsafe { CredReadW(target_w.as_ptr(), CRED_TYPE_GENERIC, 0, &mut cred_ptr) };
        if ok == 0 {
            let err = unsafe { GetLastError() };
            if err == ERROR_NOT_FOUND {
                return Ok(None);
            }
            return Err(format!(
                "Falha ao ler credencial '{target}' do Windows (erro {err})"
            ));
        }

        if cred_ptr.is_null() {
            return Ok(None);
        }

        let secret = unsafe {
            let cred = &*cred_ptr;
            let result = if cred.CredentialBlob.is_null() || cred.CredentialBlobSize == 0 {
                Ok(Some(String::new()))
            } else {
                let slice =
                    std::slice::from_raw_parts(cred.CredentialBlob, cred.CredentialBlobSize as usize);
                String::from_utf8(slice.to_vec())
                    .map(Some)
                    .map_err(|e| format!("Credencial '{target}' não é UTF-8 válido: {e}"))
            };
            CredFree(cred_ptr as *const c_void);
            result
        };

        secret
    }

    pub fn set_secret(target: &str, username: &str, secret: &str) -> Result<(), String> {
        let trimmed = secret.trim();
        if trimmed.is_empty() {
            return delete_secret(target);
        }

        let mut target_w = to_wide(target);
        let mut user_w = to_wide(username);
        let mut comment_w = to_wide("Token armazenado com segurança pelo Git Desk Widget");
        let mut blob = trimmed.as_bytes().to_vec();

        let blob_len = u32::try_from(blob.len())
            .map_err(|_| "Token excede o tamanho máximo suportado".to_string())?;

        let cred = CREDENTIALW {
            Flags: 0,
            Type: CRED_TYPE_GENERIC,
            TargetName: target_w.as_mut_ptr(),
            Comment: comment_w.as_mut_ptr(),
            LastWritten: FILETIME {
                dwLowDateTime: 0,
                dwHighDateTime: 0,
            },
            CredentialBlobSize: blob_len,
            CredentialBlob: blob.as_mut_ptr(),
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            AttributeCount: 0,
            Attributes: ptr::null_mut(),
            TargetAlias: ptr::null_mut(),
            UserName: user_w.as_mut_ptr(),
        };

        let ok = unsafe { CredWriteW(&cred, 0) };
        if ok == 0 {
            let err = unsafe { GetLastError() };
            return Err(format!(
                "Falha ao salvar credencial '{target}' no Windows (erro {err})"
            ));
        }

        Ok(())
    }

    pub fn delete_secret(target: &str) -> Result<(), String> {
        let target_w = to_wide(target);
        let ok = unsafe { CredDeleteW(target_w.as_ptr(), CRED_TYPE_GENERIC, 0) };
        if ok == 0 {
            let err = unsafe { GetLastError() };
            if err == ERROR_NOT_FOUND {
                return Ok(());
            }
            return Err(format!(
                "Falha ao remover credencial '{target}' do Windows (erro {err})"
            ));
        }
        Ok(())
    }
}

pub fn get_secret(target: &str) -> Result<Option<String>, String> {
    #[cfg(windows)]
    {
        win::get_secret(target)
    }
    #[cfg(not(windows))]
    {
        let _ = target;
        Ok(None)
    }
}

pub fn set_secret(target: &str, username: &str, secret: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        win::set_secret(target, username, secret)
    }
    #[cfg(not(windows))]
    {
        let _ = (target, username, secret);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(windows)]
    fn windows_credential_manager_roundtrip() {
        const TEST_TARGET: &str = "git-desk-widget:unit_test_secret";
        const SAMPLE: &str = "ghp_test_token_1234567890";

        // Garante estado limpo
        let _ = win::delete_secret(TEST_TARGET);
        assert_eq!(get_secret(TEST_TARGET).unwrap(), None);

        // Salva e lê de volta do Cofre de Credenciais do Windows
        set_secret(TEST_TARGET, "test-user", SAMPLE).unwrap();
        assert_eq!(get_secret(TEST_TARGET).unwrap().as_deref(), Some(SAMPLE));

        // Limpar passando string vazia remove a credencial
        set_secret(TEST_TARGET, "test-user", "").unwrap();
        assert_eq!(get_secret(TEST_TARGET).unwrap(), None);
    }
}
