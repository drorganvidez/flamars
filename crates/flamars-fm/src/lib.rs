//! Feature models.

use flamars_core::VariabilityModel;

/// A feature and its children.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Feature {
    pub name: String,
    pub children: Vec<Feature>,
}

impl Feature {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            children: Vec::new(),
        }
    }

    pub fn with_child(mut self, child: Feature) -> Self {
        self.children.push(child);
        self
    }

    /// Number of features in this subtree, itself included.
    pub fn count(&self) -> usize {
        1 + self.children.iter().map(Feature::count).sum::<usize>()
    }
}

/// A feature model, a tree of features under a root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatureModel {
    pub root: Feature,
}

impl VariabilityModel for FeatureModel {
    fn extension(&self) -> &'static str {
        "fm"
    }
}
