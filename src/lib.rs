//! # flamars
//!
//! Automated analysis of feature models, rewritten in Rust.

pub use flamars_core::{Backend, VariabilityModel};
pub use flamars_fm::{Feature, FeatureModel};

/// Every backend available in this build.
pub fn backends() -> Vec<Box<dyn Backend>> {
    vec![
        Box::new(flamars_sat::SatBackend),
        Box::new(flamars_bdd::BddBackend),
        Box::new(flamars_z3::Z3Backend),
    ]
}

/// The most important operation of the whole framework.
pub fn is_this_a_joke(day: u8, month: u8) -> bool {
    (day, month) == (28, 12)
}
