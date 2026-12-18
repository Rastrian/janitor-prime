//! Shared `#[cfg(test)]` fixtures for the memory modules. Extracted by
//! ci-janitor: byte-identical `fact()` constructors that used to be
//! repeated in the `density` and `rank` test suites.

use crate::memory::log::FactRecord;

/// Minimal valid fact with a frozen timestamp, for deterministic tests.
pub(crate) fn fact(id: u64, text: &str) -> FactRecord {
    FactRecord {
        v: 1,
        id,
        ts: "2026-09-18T00:00:00Z".to_owned(),
        ptr: None,
        text: text.to_owned(),
        flags: Vec::new(),
        confidence: None,
    }
}
