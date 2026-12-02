//! Windows-Speicherzusage und Auslagerungsdatei-Zähler.
use std::mem::size_of;
use std::ptr::{null, null_mut};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use windows_sys::Win32::System::Performance::{
    PDH_CSTATUS_NEW_DATA, PDH_CSTATUS_VALID_DATA, PDH_FMT_COUNTERVALUE, PDH_FMT_DOUBLE,
    PdhAddCounterW, PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData,
    PdhGetFormattedCounterValue, PdhLookupPerfNameByIndexW, PdhOpenQueryW,
};
use windows_sys::Win32::System::ProcessStatus::{GetPerformanceInfo, PERFORMANCE_INFORMATION};

use super::model::{MemoryLevel, MemorySnapshot};
use super::{CAUTION_PERCENT, CRITICAL_PERCENT};

const PAGEFILE_COUNTER: &[u16] = &[
    92, 80, 97, 105, 103, 105, 110, 103, 32, 70, 105, 108, 101, 40, 95, 84, 111, 116, 97, 108, 41,
    92, 37, 32, 85, 115, 97, 103, 101, 0,
];
/// Index-Nummern von „Paging File“ und „% Usage“ in der Leistungszähler-Registry (sprachunabhängig).
const PAGING_FILE_INDEX: u32 = 700;
const PAGING_USAGE_INDEX: u32 = 702;
const SECONDS_PER_MINUTE: u64 = 60;
const DEFAULT_IDLE_SECONDS: u64 = 1800;

pub struct Sampler {
    query: *mut core::ffi::c_void,
    counter: Option<*mut core::ffi::c_void>,
}

impl Sampler {
    pub fn new() -> Sampler {
        // SAFETY: PDH writes a query handle to this valid out-parameter.
        let mut query = null_mut();
        // SAFETY: No data source is used; query points to writable storage.
        let query_status = unsafe { PdhOpenQueryW(null(), 0, &mut query) };
        let mut sampler = Sampler {
            query: if query_status == 0 { query } else { null_mut() },
            counter: None,
        };
        if query_status == 0 {
            let mut counter = null_mut();
            // SAFETY: The counter path is NUL-terminated UTF-16 and the output is valid.
            let status = unsafe {
                PdhAddEnglishCounterW(sampler.query, PAGEFILE_COUNTER.as_ptr(), 0, &mut counter)
            };
            let status = if status == 0 {
                status
            } else {
                // Englische Namen fehlen auf manchen Systemen: lokalisierten Pfad über die Index-Nummern bilden.
                match localized_pagefile_path() {
                    // SAFETY: path is NUL-terminated UTF-16 and the output is valid.
                    Some(path) => unsafe {
                        PdhAddCounterW(sampler.query, path.as_ptr(), 0, &mut counter)
                    },
                    None => status,
                }
            };
            if status == 0 {
                sampler.counter = Some(counter);
                // Erste Probe; der nächste Messwert folgt nach einem vollständigen Messtakt.
                // SAFETY: sampler.query is the valid handle returned by PdhOpenQueryW.
                let _ = unsafe { PdhCollectQueryData(sampler.query) };
            }
        }
        sampler
    }

    pub fn snapshot(&mut self) -> Option<MemorySnapshot> {
        let mut performance = PERFORMANCE_INFORMATION {
            cb: u32::try_from(size_of::<PERFORMANCE_INFORMATION>()).ok()?,
            ..Default::default()
        };
        // SAFETY: performance is writable and cb is its exact structure size.
        if unsafe { GetPerformanceInfo(&mut performance, performance.cb) } == 0
            || performance.PageSize == 0
            || performance.CommitLimit == 0
        {
            return None;
        }

        let page_size = performance.PageSize as u64;
        let commit_bytes = (performance.CommitTotal as u64).saturating_mul(page_size);
        let limit_bytes = (performance.CommitLimit as u64).saturating_mul(page_size);
        let ram_total_bytes = (performance.PhysicalTotal as u64).saturating_mul(page_size);
        let ram_used_bytes = (performance
            .PhysicalTotal
            .saturating_sub(performance.PhysicalAvailable) as u64)
            .saturating_mul(page_size);
        let percent =
            ((commit_bytes.saturating_mul(100) + limit_bytes / 2) / limit_bytes).min(100) as u8;
        let level = if percent >= CRITICAL_PERCENT {
            MemoryLevel::Critical
        } else if percent >= CAUTION_PERCENT {
            MemoryLevel::Caution
        } else {
            MemoryLevel::Ok
        };
        let (swap_used_bytes, swap_measured) =
            self.swap_used_bytes(limit_bytes.saturating_sub(ram_total_bytes));
        let idle_seconds = std::env::var("VERWALTER_IDLE_SECONDS")
            .ok()
            .and_then(|value: String| value.parse::<u64>().ok())
            .filter(|value: &u64| *value > 0)
            .unwrap_or(DEFAULT_IDLE_SECONDS);
        let idle_minutes = if level == MemoryLevel::Caution || level == MemoryLevel::Critical {
            (idle_seconds / 2 / SECONDS_PER_MINUTE).max(1)
        } else {
            (idle_seconds / SECONDS_PER_MINUTE).max(1)
        };

        Some(MemorySnapshot {
            commit_bytes,
            limit_bytes,
            ram_used_bytes,
            ram_total_bytes,
            swap_used_bytes,
            swap_measured,
            percent,
            level,
            idle_minutes: u32::try_from(idle_minutes).unwrap_or(u32::MAX),
            measured_at: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0.0, |elapsed: Duration| elapsed.as_secs_f64() * 1000.0),
        })
    }

    fn swap_used_bytes(&mut self, swap_capacity: u64) -> (u64, bool) {
        let Some(counter) = self.counter else {
            return (0, false);
        };
        // SAFETY: query is the valid handle returned by PdhOpenQueryW.
        if unsafe { PdhCollectQueryData(self.query) } != 0 {
            self.counter = None;
            return (0, false);
        }
        let mut value = PDH_FMT_COUNTERVALUE::default();
        // SAFETY: value and counter type are valid writable output locations.
        let status =
            unsafe { PdhGetFormattedCounterValue(counter, PDH_FMT_DOUBLE, null_mut(), &mut value) };
        if status != 0
            || (value.CStatus != PDH_CSTATUS_VALID_DATA && value.CStatus != PDH_CSTATUS_NEW_DATA)
        {
            self.counter = None;
            return (0, false);
        }
        // SAFETY: PDH_FMT_DOUBLE asks PDH to populate the union's doubleValue field.
        let percent = unsafe { value.Anonymous.doubleValue };
        if !percent.is_finite() || percent < 0.0 {
            self.counter = None;
            return (0, false);
        }
        (
            ((percent.min(100.0) / 100.0) * swap_capacity as f64).round() as u64,
            true,
        )
    }
}

fn perf_name(index: u32) -> Option<String> {
    let mut buffer = [0u16; 256];
    let mut size = 256u32;
    // SAFETY: buffer is writable for size UTF-16 units; size is updated by PDH.
    let status =
        unsafe { PdhLookupPerfNameByIndexW(null(), index, buffer.as_mut_ptr(), &mut size) };
    if status != 0 {
        return None;
    }
    let length = buffer
        .iter()
        .position(|unit: &u16| *unit == 0)
        .unwrap_or(buffer.len());
    Some(String::from_utf16_lossy(&buffer[..length]))
}

fn localized_pagefile_path() -> Option<Vec<u16>> {
    let object = perf_name(PAGING_FILE_INDEX)?;
    let counter = perf_name(PAGING_USAGE_INDEX)?;
    let mut path: Vec<u16> = format!("\\{object}(_Total)\\{counter}")
        .encode_utf16()
        .collect();
    path.push(0);
    Some(path)
}

impl Drop for Sampler {
    fn drop(&mut self) {
        if !self.query.is_null() {
            // SAFETY: The query was opened by this sampler and is closed exactly once here.
            let _ = unsafe { PdhCloseQuery(self.query) };
        }
    }
}
