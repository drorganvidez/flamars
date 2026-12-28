//! The core of flamars: the traits that connect models, operations and backends.

/// A model that can be analysed.
pub trait VariabilityModel {
    /// Extension the model is registered with, for example `"fm"`.
    fn extension(&self) -> &'static str;
}

/// A solver able to analyse feature models.
pub trait Backend {
    /// Name of the backend, as given to `--backend`.
    fn name(&self) -> &'static str;

    /// The Python package that does the real work.
    fn powered_by(&self) -> &'static str;
}
