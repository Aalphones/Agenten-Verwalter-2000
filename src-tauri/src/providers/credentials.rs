use uuid::Uuid;

use super::ProviderError;

pub(super) fn reference() -> String {
    format!("Verwalter/ModelProviders/{}", Uuid::new_v4())
}

#[cfg(windows)]
mod windows {
    use uuid::Uuid;

    use super::ProviderError;
    use crate::credential_store;

    fn target(reference: &str) -> Result<&str, ProviderError> {
        reference
            .strip_prefix("Verwalter/ModelProviders/")
            .is_some_and(|suffix| Uuid::parse_str(suffix).is_ok_and(|id| id.to_string() == suffix))
            .then_some(reference)
            .ok_or(ProviderError::CredentialReference)
    }

    pub(crate) fn write(reference: &str, key: &str) -> Result<(), ProviderError> {
        credential_store::write(target(reference)?, key.as_bytes())
            .map_err(|_| ProviderError::KeyWrite)
    }

    fn bytes(reference: &str) -> Result<Option<Vec<u8>>, ProviderError> {
        credential_store::read(target(reference)?)
            .map(|key| key.filter(|value| !value.is_empty()))
            .map_err(|_| ProviderError::KeyRead)
    }

    pub(crate) fn exists(reference: &str) -> Result<bool, ProviderError> {
        Ok(bytes(reference)?.is_some())
    }

    pub(crate) fn read(reference: &str) -> Result<Option<String>, ProviderError> {
        bytes(reference)?
            .map(String::from_utf8)
            .transpose()
            .map_err(|_| ProviderError::KeyRead)
    }

    pub(crate) fn delete(reference: &str) -> Result<(), ProviderError> {
        credential_store::delete(target(reference)?).map_err(|_| ProviderError::KeyDelete)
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
