use tl_graph::{EdgeLayerFilter, FoodWeb};
use tl_ingest::{
    build_default_trait_catalog, build_multi_biome_synthetic_corpus, ShardedLedger,
    SyntheticCorpusSpec,
};
use tl_metaweb::{build_guild_flux_transfer_matrix, compute_metaweb_realization};
use tl_types::geo::Biome;
use tl_types::IngestionConfig;

#[test]
fn metaweb_realization_and_guild_transfer_work() {
    let (res, ints, obs, srcs) = build_multi_biome_synthetic_corpus(&SyntheticCorpusSpec::default());
    let mut ledger = ShardedLedger::new(res.snapshot().clone(), build_default_trait_catalog());
    let icfg = IngestionConfig::default();
    for s in srcs.into_values() {
        ledger.register_source(s, &icfg).unwrap();
    }
    ledger.append_interactions(ints, &icfg).unwrap();
    ledger.append_observations(obs, &icfg).unwrap();

    let meta = FoodWeb::from_ledger(&ledger, "Metaweb", None, None, EdgeLayerFilter::DirectFeedingOnly).unwrap();
    let local = FoodWeb::from_ledger(&ledger, "Forest", Some(Biome::TerrestrialForest), None, EdgeLayerFilter::DirectFeedingOnly).unwrap();
    let real = compute_metaweb_realization(&local, &meta);
    assert!(real.link_realization_fraction > 0.5);

    let guild_mat = build_guild_flux_transfer_matrix(&local);
    assert!(!guild_mat.guild_buckets.is_empty());
}
