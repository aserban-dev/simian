//! `simian-seed`: the only seeding code path. Commands arrive in story 1-5.

use std::process::ExitCode;

// Declared per AD-1 so the dependency direction is fixed before code uses them.
use simian_domain as _;
use simian_integrations as _;
use simian_store as _;

fn main() -> ExitCode {
    eprintln!("simian-seed: no commands yet");
    ExitCode::from(2)
}
