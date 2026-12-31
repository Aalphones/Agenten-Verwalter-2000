//! Nur der Kopf verweist auf die gültigen Teile. Auch Leser halten die Sperre, bis sie alle Teile haben.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use uuid::Uuid;

use super::Record;
use crate::credential_store;
use crate::filesystem::workspace::DATA_DIR_NAME;
use crate::standalone::home_dir;

const PART_SIZE: usize = 2400;
const READ: &str = "Die gespeicherte Anmeldung ist nicht lesbar.";
const WRITE: &str = "Windows konnte die Anmeldung nicht speichern.";
const DELETE: &str = "Windows konnte die Anmeldung nicht vollständig löschen.";
const LOCK: &str = "Die Anmeldung lässt sich nicht sperren.";

#[derive(Deserialize, Serialize)]
struct Head {
    generation: String,
    count: usize,
}

pub(super) struct Store {
    _lock: File,
    key: String,
    head: Option<Head>,
}

impl Store {
    fn hash(resource: &str) -> String {
        Sha256::digest(resource.as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }

    // Wer auf einen anderen Erneuerer wartet, übernimmt auch ein kurzlebiges neues Token.
    // Ohne Anmeldung entsteht bei normalen MCP-Anfragen keine Sperrdatei.
    pub fn existing(resource: &str) -> Option<(Self, bool)> {
        let hash = Self::hash(resource);
        let before = Self::head(&format!("Verwalter/Mcp/{hash}")).ok()??;
        let store = Self::lock_hash(&hash).ok()?;
        let changed = before.generation != store.head.as_ref()?.generation;
        Some((store, changed))
    }

    pub fn lock(resource: &str) -> Result<Self, String> {
        Self::lock_hash(&Self::hash(resource))
    }

    fn lock_hash(hash: &str) -> Result<Self, String> {
        let folder = home_dir().ok_or(LOCK)?.join(DATA_DIR_NAME).join("locks");
        fs::create_dir_all(&folder).map_err(|_| LOCK)?;
        let file = File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(folder.join(format!("mcp-{hash}.lock")))
            .map_err(|_| LOCK)?;
        file.lock().map_err(|_| LOCK)?;
        let key = format!("Verwalter/Mcp/{hash}");
        let head = Self::head(&key)?;
        Ok(Self {
            _lock: file,
            key,
            head,
        })
    }

    fn head(key: &str) -> Result<Option<Head>, String> {
        let head = credential_store::read(key)
            .map_err(|_| READ)?
            .map(|bytes| serde_json::from_slice::<Head>(&bytes))
            .transpose()
            .map_err(|_| READ)?;
        if let Some(head) = &head
            && (Uuid::parse_str(&head.generation).is_err() || head.count == 0)
        {
            return Err(READ.into());
        }
        Ok(head)
    }

    fn part(&self, head: &Head, index: usize) -> String {
        format!("{}/{}/{index}", self.key, head.generation)
    }

    pub fn read(&self, resource: &str) -> Result<Option<Record>, String> {
        let Some(head) = &self.head else {
            return Ok(None);
        };
        let mut bytes = Vec::new();
        for index in 0..head.count {
            let part = credential_store::read(&self.part(head, index))
                .map_err(|_| READ)?
                .ok_or(READ)?;
            bytes.extend(part);
        }
        let record: Record = serde_json::from_slice(&bytes).map_err(|_| READ)?;
        if record.server_url != resource {
            return Err(READ.into());
        }
        Ok(Some(record))
    }

    fn remove_parts(&self, head: &Head) -> Result<(), String> {
        let mut result = Ok(());
        for index in 0..head.count {
            if credential_store::delete(&self.part(head, index)).is_err() {
                result = Err(DELETE.into());
            }
        }
        result
    }

    pub fn write(self, record: &Record) -> Result<(), String> {
        let bytes = serde_json::to_vec(record).map_err(|_| WRITE)?;
        let mut head = Head {
            generation: Uuid::new_v4().to_string(),
            count: 0,
        };
        let mut publish = || {
            for part in bytes.chunks(PART_SIZE) {
                credential_store::write(&self.part(&head, head.count), part)?;
                head.count += 1;
            }
            credential_store::write(&self.key, &serde_json::to_vec(&head).map_err(|_| ())?)
        };
        if publish().is_err() {
            let _ = self.remove_parts(&head);
            return Err(WRITE.into());
        }
        if let Some(old) = &self.head {
            self.remove_parts(old)?;
        }
        Ok(())
    }

    pub fn delete(self) -> Result<(), String> {
        if let Some(head) = &self.head {
            credential_store::delete(&self.key).map_err(|_| DELETE)?;
            self.remove_parts(head)?;
        }
        Ok(())
    }
}
