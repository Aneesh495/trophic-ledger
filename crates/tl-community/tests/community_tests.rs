use tl_community::{compute_web_network_centralities, evaluate_colonization_assembly_sequence};
use tl_graph::{EdgeLayerFilter, FoodWeb};
use tl_ingest::{
    build_default_trait_catalog, build_multi_biome_synthetic_corpus, ShardedLedger,
    SyntheticCorpusSpec,
};
use tl_types::geo::Biome;
use tl_types::IngestionConfig;

#[test]
fn assembly_rules_order_and_betweenness_centralities_hold() {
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

    // Reverse order puts top predators first, demonstrating dependency blocks until prey colonize
    let mut rev_order: Vec<_> = web.nodes.iter().map(|n| n.taxon_id.clone()).collect();
    rev_order.reverse();
    let seq = evaluate_colonization_assembly_sequence(&web, &rev_order);
    assert!(seq.established_count > 0);

    let cent = compute_web_network_centralities(&web);
    assert!(!cent.top_connectors.is_empty());
    let sum_pr: f64 = cent.top_connectors.iter().map(|c| c.flow_pagerank).sum();
    assert!(sum_pr > 0.0 && sum_pr <= 1.01);
}
