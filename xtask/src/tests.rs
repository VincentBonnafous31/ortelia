//! Tests of the command line of `xtask`.

use super::*;

/// The real workspace respects its layers (scenario "Le workspace livré respecte ses couches").
#[test]
fn real_workspace_has_no_violation() {
    let manifest = concat!(env!("CARGO_MANIFEST_DIR"), "/../Cargo.toml");
    let metadata = MetadataCommand::new()
        .manifest_path(manifest)
        .features(CargoOpt::AllFeatures)
        .exec()
        .expect("cargo metadata");
    let graph = graph_from_metadata(&metadata).expect("graph");
    let violations = layers::check(&graph);
    assert!(violations.is_empty(), "{violations:#?}");
}
