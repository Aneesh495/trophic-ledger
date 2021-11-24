use tl_dynamics::DynamicsParameters;
use tl_graph::{EdgeLayerFilter, FoodWeb};
use tl_ingest::{
    build_default_trait_catalog, build_multi_biome_synthetic_corpus, ShardedLedger,
    SyntheticCorpusSpec,
};
use tl_stability::{compute_yodzis_press_sensitivity, evaluate_may_complexity_criterion};
use tl_types::geo::Biome;
use tl_types::IngestionConfig;

#[test]
fn may_criterion_and_yodzis_press_inverse_work() {
    let (res, ints, obs, srcs) = build_multi_biome_synthetic_corpus(&SyntheticCorpusSpec::default());
    let mut ledger = ShardedLedger::new(res.snapshot().clone(), build_default_trait_catalog());
    let icfg = IngestionConfig::default();
    for s in srcs.into_values() {
        ledger.register_source(s, &icfg).unwrap();
    }
    ledger.append_interactions(ints, &icfg).unwrap();
    ledger.append_observations(obs, &icfg).unwrap();

    let web = FoodWeb::from_ledger(
        &ledger,
        "Forest",
        Some(Biome::TerrestrialForest),
        None,
        EdgeLayerFilter::DirectFeedingOnly,
    )
    .unwrap();

    let may = evaluate_may_complexity_criterion(&web, &DynamicsParameters::default()).unwrap();
    assert!(may.species_s >= 5);
    assert!(may.may_complexity_product >= 0.0);

    let yod = compute_yodzis_press_sensitivity(&web, &DynamicsParameters::default()).unwrap();
    assert_eq!(yod.matrix_dim, may.species_s);
    assert!(!yod.dominant_indirect_effects.is_empty());
}
