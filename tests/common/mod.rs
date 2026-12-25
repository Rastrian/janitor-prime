//! Shared helpers for the integration suites. Extracted by ci-janitor:
//! these were byte-identical copies repeated across the `*_e2e.rs` files.
#![allow(dead_code)] // each test crate imports only the helpers it needs

use std::path::Path;
use std::process::Command;

use serde_json::Value;

pub fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_janitor")
}

/// Strip `data.stats.wall_ms` from a scan envelope for byte comparison
/// (ADR-0016: wall-clock is the only field allowed to vary across thread
/// counts); asserts the field exists before stripping it. Extracted
/// verbatim from the determinism fences.
pub fn strip_wall(raw: &str) -> String {
    let mut envelope: serde_json::Value =
        serde_json::from_str(raw).unwrap_or_else(|err| panic!("not JSON: {err}"));
    assert!(
        envelope["data"]["stats"]["wall_ms"].as_u64().is_some(),
        "wall_ms must exist (and be stripped for comparison)"
    );
    envelope["data"]["stats"]["wall_ms"].take();
    serde_json::to_string(&envelope).expect("re-serialize")
}

/// One `janitor` invocation in `dir` (env-isolated: the XDG override
/// cannot leak this machine's config into the global-layer assertions).
pub fn janitor(dir: &Path, args: &[&str]) -> (Option<i32>, Value) {
    let out = Command::new(bin())
        .current_dir(dir)
        .env("XDG_CONFIG_HOME", dir.join("xdg-absent"))
        .args(args)
        .output()
        .expect("binary runs");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let envelope: Value = serde_json::from_str(&stdout).unwrap_or(Value::Null);
    assert_eq!(
        envelope["schema"], "janitor.v1",
        "every stdout payload is a versioned envelope: {stdout}"
    );
    (out.status.code(), envelope)
}

/// Drive the wake->nap settle handshake until `wake` answers, then return
/// that final wake envelope. Extracted verbatim from the language suites.
pub fn settle_nap(dir: &Path, budget: u64) -> (Option<i32>, Value) {
    let mut guard = 0;
    loop {
        guard += 1;
        assert!(guard < 32, "the nap loop must converge");
        let (_, plan) = janitor(dir, &["nap"]);
        if plan["data"]["pending"] == false {
            break janitor(dir, &["wake", "--budget", &budget.to_string()]);
        }
        let slot = plan["data"]["request"]["slot"]
            .as_str()
            .expect("actionable slot")
            .to_owned();
        let text = format!("{slot}: the early anchored facts, compressed");
        let (code, done) = janitor(dir, &["nap", "--slot", &slot, "--text", &text]);
        assert_eq!(code, Some(0), "{done}");
        let (code, woke) = janitor(dir, &["wake", "--budget", &budget.to_string()]);
        if code == Some(0) {
            break (Some(0), woke);
        }
    }
}
