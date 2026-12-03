//! Belegter Arbeitsspeicher plus Swap unter Linux aus `/proc/meminfo`.
use std::fs;

use super::model::MemorySnapshot;
use super::snapshot::{self, Reading};

const MEMINFO_PATH: &str = "/proc/meminfo";
/// `/proc/meminfo` nennt „kB“, gemeint sind 1024 Bytes.
const BYTES_PER_KIB: u64 = 1024;

pub struct Sampler;

impl Sampler {
    pub fn new() -> Sampler {
        Sampler
    }

    pub fn snapshot(&mut self) -> Option<MemorySnapshot> {
        let meminfo = fs::read_to_string(MEMINFO_PATH).ok()?;
        snapshot::build(reading(&meminfo)?)
    }
}

/// Grenze ist RAM plus Swap, nicht `CommitLimit`: Linux sagt in der Standardeinstellung mehr zu,
/// als da ist, und setzt die Grenze nicht durch.
fn reading(meminfo: &str) -> Option<Reading> {
    let ram_total_bytes = field_bytes(meminfo, "MemTotal")?;
    let ram_used_bytes = ram_total_bytes.saturating_sub(field_bytes(meminfo, "MemAvailable")?);
    let swap_total_bytes = field_bytes(meminfo, "SwapTotal").unwrap_or(0);
    let swap_used_bytes =
        swap_total_bytes.saturating_sub(field_bytes(meminfo, "SwapFree").unwrap_or(0));
    Some(Reading {
        commit_bytes: ram_used_bytes.saturating_add(swap_used_bytes),
        limit_bytes: ram_total_bytes.saturating_add(swap_total_bytes),
        ram_used_bytes,
        ram_total_bytes,
        swap_used_bytes,
        swap_measured: true,
        counts_reserved: false,
    })
}

fn field_bytes(meminfo: &str, name: &str) -> Option<u64> {
    let value = meminfo
        .lines()
        .find_map(|line: &str| line.strip_prefix(name)?.strip_prefix(':'))?;
    let kib = value.split_whitespace().next()?.parse::<u64>().ok()?;
    Some(kib.saturating_mul(BYTES_PER_KIB))
}
