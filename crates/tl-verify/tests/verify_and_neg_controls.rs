use tl_ingest::{
    build_default_trait_catalog, build_multi_biome_synthetic_corpus, ShardedLedger,
    SyntheticCorpusSpec,
};
use tl_types::{IngestionConfig, ModelConfig, ResourceBounds};
use tl_verify::{
    generate_acceptance_bundle, run_semantic_negative_controls, verify_acceptance_bundle,
};

#[test]
fn acceptance_bundle_passes_verification_and_rejects_all_5_negative_controls() {
    let (resolver, interactions, observations, sources) =
        build_multi_biome_synthetic_corpus(&SyntheticCorpusSpec::default());
    let mut ledger = ShardedLedger::new(resolver.snapshot().clone(), build_default_trait_catalog());
    let icfg = IngestionConfig::default();
    for s in sources.into_values() {
        ledger.register_source(s, &icfg).unwrap();
    }
    ledger.append_interactions(interactions, &icfg).unwrap();
    ledger.append_observations(observations, &icfg).unwrap();

    let tmp_dir = std::env::temp_dir().join("tl_verify_full_test");
    let _ = std::fs::remove_dir_all(&tmp_dir);

    let mcfg = ModelConfig {
        max_epochs: 30,
        ..Default::default()
    };
    let bounds = ResourceBounds::default();

    let bundle = generate_acceptance_bundle(
        &mut ledger,
        &tmp_dir,
        &mcfg,
        &bounds,
        "test-rev-01",
        None,
    )
    .unwrap();
    assert!(bundle.gates.iter().take(5).all(|g| g.passed));

    let vreport = verify_acceptance_bundle(&tmp_dir).unwrap();
    assert!(vreport.all_passed);

    let nc_report = run_semantic_negative_controls(&tmp_dir).unwrap();
    assert_eq!(nc_report.total_controls, 5);
    assert_eq!(nc_report.rejected_controls, 5);
    assert!(nc_report.all_rejected);

    let _ = std::fs::remove_dir_all(&tmp_dir);
}
