//! SMT backend.

use flamars_core::Backend;

/// Blazingly fast, memory safe and, for now, completely empty.
#[derive(Debug, Clone, Copy, Default)]
pub struct Z3Backend;

impl Backend for Z3Backend {
    fn name(&self) -> &'static str {
        "z3"
    }

    fn powered_by(&self) -> &'static str {
        "flamapy-z3"
    }
}
