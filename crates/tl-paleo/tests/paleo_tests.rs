use tl_graph::{EdgeLayerFilter, FoodWeb};
use tl_ingest::{
    build_default_trait_catalog, build_multi_biome_synthetic_corpus, ShardedLedger,
    SyntheticCorpusSpec,
};
use tl_paleo::{
    compare_modern_vs_quaternary_mass, compute_guild_response_diversity,
    simulate_size_selective_defaunation,
};
use tl_types::geo::Biome;
use tl_types::IngestionConfig;

#[test]
fn downsizing_cascades_and_guild_redundancy_work() {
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

    let down = compare_modern_vs_quaternary_mass(&web);
    assert!(down.quaternary_max_mass_g > down.modern_max_mass_g);
    assert!(down.megafauna_pct_extirpated > 25.0);

    let cascade = simulate_size_selective_defaunation(&web).unwrap();
    assert!(!cascade.steps.is_empty());
    assert!(cascade.r50_size_selective > 0.0 && cascade.r50_size_selective <= 1.0);

    let guilds = compute_guild_response_diversity(&web);
    assert!(!guilds.is_empty());
}
