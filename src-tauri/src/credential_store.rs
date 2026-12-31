use std::ptr;

use windows_sys::Win32::Foundation::{ERROR_NOT_FOUND, GetLastError};
use windows_sys::Win32::Security::Credentials::{
    CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC, CREDENTIALW, CredDeleteW, CredFree, CredReadW,
    CredWriteW,
};

fn target(reference: &str) -> Vec<u16> {
    reference.encode_utf16().chain([0]).collect()
}

pub(crate) fn write(reference: &str, key: &[u8]) -> Result<(), ()> {
    let mut target = target(reference);
    let mut blob = key.to_vec();
    let entry = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: target.as_mut_ptr(),
        CredentialBlobSize: u32::try_from(blob.len()).map_err(|_| ())?,
        CredentialBlob: blob.as_mut_ptr(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        ..Default::default()
    };
    // Beide Puffer leben bis zur Rückkehr. Windows kopiert den Wert in den Anmeldespeicher.
    if unsafe { CredWriteW(&entry, 0) } == 0 {
        return Err(());
    }
    Ok(())
}

pub(crate) fn read(reference: &str) -> Result<Option<Vec<u8>>, ()> {
    let target = target(reference);
    let mut entry = ptr::null_mut();
    // Bei Erfolg liefert Windows einen gültigen Puffer, der mit CredFree freigegeben wird.
    unsafe {
        if CredReadW(target.as_ptr(), CRED_TYPE_GENERIC, 0, &mut entry) == 0 {
            return if GetLastError() == ERROR_NOT_FOUND {
                Ok(None)
            } else {
                Err(())
            };
        }
        let size = (*entry).CredentialBlobSize as usize;
        let blob = if size == 0 {
            &[]
        } else {
            std::slice::from_raw_parts((*entry).CredentialBlob, size)
        };
        let result = blob.to_vec();
        CredFree(entry.cast());
        Ok(Some(result))
    }
}

pub(crate) fn delete(reference: &str) -> Result<(), ()> {
    let target = target(reference);
    // GetLastError wird unmittelbar nach einem Fehlschlag auf demselben Thread gelesen.
    if unsafe {
        CredDeleteW(target.as_ptr(), CRED_TYPE_GENERIC, 0) == 0 && GetLastError() != ERROR_NOT_FOUND
    } {
        return Err(());
    }
    Ok(())
}
