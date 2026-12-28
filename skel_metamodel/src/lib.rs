//! Skeleton of a flamars plugin.

use flamars_core::VariabilityModel;

pub struct SkelModel;

impl VariabilityModel for SkelModel {
    fn extension(&self) -> &'static str {
        "ext"
    }
}
