//! Typen der Aufbewahrung (ADR 078).

/// Was ein Ausdünnen tatsächlich gelöscht hat.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TrimStats {
    pub files: u64,
    pub bytes: u64,
}
