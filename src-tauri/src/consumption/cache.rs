//! Zwischenspeicher der Session-Rechnungen; Vergleich und Kassenbuch werden beim Abruf ergänzt.
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

use super::model::ConsumptionReceipt;
use super::summary::{SummaryRow, TranscriptMeta};

#[derive(Default)]
pub struct ConsumptionCache {
    entries: Mutex<HashMap<String, CachedAnalysis>>,
}

#[derive(Clone)]
struct CachedAnalysis {
    transcript: TranscriptMeta,
    receipt: ConsumptionReceipt,
    summary: SummaryRow,
}

impl ConsumptionCache {
    pub fn get_or_compute<F>(
        &self,
        session_id: &str,
        path: &Path,
        compute: F,
    ) -> Result<(ConsumptionReceipt, SummaryRow), String>
    where
        F: FnOnce() -> Result<(ConsumptionReceipt, SummaryRow), String>,
    {
        let transcript = super::transcript_meta(path)
            .map_err(|error| format!("Verlauf nicht lesbar: {error}"))?;
        if let Some(cached) = self.lock_entries().get(session_id)
            && cached.transcript == transcript
        {
            return Ok((cached.receipt.clone(), cached.summary.clone()));
        }

        let (receipt, summary) = compute()?;
        self.lock_entries().insert(
            session_id.to_owned(),
            CachedAnalysis {
                transcript,
                receipt: receipt.clone(),
                summary: summary.clone(),
            },
        );
        Ok((receipt, summary))
    }

    fn lock_entries(&self) -> MutexGuard<'_, HashMap<String, CachedAnalysis>> {
        self.entries.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
