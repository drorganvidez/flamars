//! SAT backend.

use flamars_core::Backend;

/// Blazingly fast, memory safe and, for now, completely empty.
#[derive(Debug, Clone, Copy, Default)]
pub struct SatBackend;

impl Backend for SatBackend {
    fn name(&self) -> &'static str {
        "sat"
    }

    fn powered_by(&self) -> &'static str {
        "flamapy-sat"
    }
}
