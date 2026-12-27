use uuid::Uuid;

use super::ProviderError;

pub(super) fn reference() -> String {
    format!("Verwalter/ModelProviders/{}", Uuid::new_v4())
}

#[cfg(windows)]
mod windows {
    use std::ptr;

    use uuid::Uuid;
    use windows_sys::Win32::Foundation::{ERROR_NOT_FOUND, GetLastError};
    use windows_sys::Win32::Security::Credentials::{
        CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC, CREDENTIALW, CredDeleteW, CredFree,
        CredReadW, CredWriteW,
    };

    use super::ProviderError;

    fn target(reference: &str) -> Result<Vec<u16>, ProviderError> {
        let valid = reference
            .strip_prefix("Verwalter/ModelProviders/")
            .is_some_and(|suffix| Uuid::parse_str(suffix).is_ok_and(|id| id.to_string() == suffix));
        if !valid {
            return Err(ProviderError::CredentialReference);
        }
        Ok(reference.encode_utf16().chain([0]).collect())
    }

    pub(crate) fn write(reference: &str, key: &str) -> Result<(), ProviderError> {
        let mut target = target(reference)?;
        let mut blob = key.as_bytes().to_vec();
        let entry = CREDENTIALW {
            Type: CRED_TYPE_GENERIC,
            TargetName: target.as_mut_ptr(),
            CredentialBlobSize: u32::try_from(blob.len()).map_err(|_| ProviderError::KeyWrite)?,
            CredentialBlob: blob.as_mut_ptr(),
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            ..Default::default()
        };
        // Beide Puffer leben bis zur Rückkehr. Windows kopiert den Wert in den Anmeldespeicher.
        if unsafe { CredWriteW(&entry, 0) } == 0 {
            return Err(ProviderError::KeyWrite);
        }
        Ok(())
    }

    pub(crate) fn exists(reference: &str) -> Result<bool, ProviderError> {
        with_blob(reference, |blob| Ok(!blob.is_empty())).map(|present| present.unwrap_or(false))
    }

    pub(crate) fn read(reference: &str) -> Result<Option<String>, ProviderError> {
        with_blob(reference, |blob| {
            std::str::from_utf8(blob)
                .map(str::to_owned)
                .map_err(|_| ProviderError::KeyRead)
        })
        .map(|key| key.filter(|value| !value.is_empty()))
    }

    fn with_blob<T>(
        reference: &str,
        read: impl FnOnce(&[u8]) -> Result<T, ProviderError>,
    ) -> Result<Option<T>, ProviderError> {
        let target = target(reference)?;
        let mut entry = ptr::null_mut();
        // Bei Erfolg liefert Windows einen gültigen Puffer, der mit CredFree freigegeben wird.
        unsafe {
            if CredReadW(target.as_ptr(), CRED_TYPE_GENERIC, 0, &mut entry) == 0 {
                return if GetLastError() == ERROR_NOT_FOUND {
                    Ok(None)
                } else {
                    Err(ProviderError::KeyRead)
                };
            }
            let size = (*entry).CredentialBlobSize as usize;
            let blob = if size == 0 {
                &[]
            } else {
                std::slice::from_raw_parts((*entry).CredentialBlob, size)
            };
            let result = read(blob);
            CredFree(entry.cast());
            result.map(Some)
        }
    }

    pub(crate) fn delete(reference: &str) -> Result<(), ProviderError> {
        let target = target(reference)?;
        // GetLastError wird unmittelbar nach einem Fehlschlag auf demselben Thread gelesen.
        if unsafe {
            CredDeleteW(target.as_ptr(), CRED_TYPE_GENERIC, 0) == 0
                && GetLastError() != ERROR_NOT_FOUND
        } {
            return Err(ProviderError::KeyDelete);
        }
        Ok(())
    }
}

#[cfg(not(windows))]
mod unsupported {
    use super::ProviderError;

    pub(crate) fn write(_reference: &str, _key: &str) -> Result<(), ProviderError> {
        Err(ProviderError::Unsupported)
    }

    pub(crate) fn exists(_reference: &str) -> Result<bool, ProviderError> {
        Err(ProviderError::Unsupported)
    }

    pub(crate) fn read(_reference: &str) -> Result<Option<String>, ProviderError> {
        Err(ProviderError::Unsupported)
    }

    pub(crate) fn delete(_reference: &str) -> Result<(), ProviderError> {
        Err(ProviderError::Unsupported)
    }
}

#[cfg(not(windows))]
pub(super) use unsupported::{delete, exists, read, write};
#[cfg(windows)]
pub(super) use windows::{delete, exists, read, write};
