//! BDD backend.

use flamars_core::Backend;

/// Blazingly fast, memory safe and, for now, completely empty.
#[derive(Debug, Clone, Copy, Default)]
pub struct BddBackend;

impl Backend for BddBackend {
    fn name(&self) -> &'static str {
        "bdd"
    }

    fn powered_by(&self) -> &'static str {
        "flamapy-bdd"
    }
}
