use flamars::{Feature, FeatureModel, VariabilityModel, backends, is_this_a_joke};

#[test]
fn counts_the_features_of_a_model() {
    let root = Feature::new("Pizza")
        .with_child(Feature::new("Dough"))
        .with_child(Feature::new("Topping").with_child(Feature::new("Pineapple")));
    let model = FeatureModel { root };
    assert_eq!(model.extension(), "fm");
    assert_eq!(model.root.count(), 4);
}

#[test]
fn every_backend_is_secretly_python() {
    assert!(backends().iter().all(|b| b.powered_by().contains("py")));
}

#[test]
fn it_is_only_a_joke_on_28_december() {
    assert!(is_this_a_joke(28, 12));
    assert!(!is_this_a_joke(29, 12));
}
