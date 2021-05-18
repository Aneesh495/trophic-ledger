use tl_graph::{
    compute_trophic_levels, compute_trophic_levels_with_uncertainty, compute_web_metrics,
    verify_graph_against_oracle, EdgeLayerFilter, FoodWeb,
};
use tl_ingest::{
    build_default_trait_catalog, build_multi_biome_synthetic_corpus, ShardedLedger,
    SyntheticCorpusSpec,
};
use tl_types::geo::Biome;
use tl_types::IngestionConfig;

#[test]
fn hand_computable_chain_and_omnivory_match_oracle() {
    // 0: Algae (basal, TL=1)
    // 1: Daphnid eats Algae (TL=2)
    // 2: Minnow eats 50% Algae, 50% Daphnid (TL = 1 + 0.5*1 + 0.5*2 = 2.5)
    // 3: Pike eats Minnow (TL = 3.5)
    // 4: Isolated beetle (TL = 1.0)
    let web = FoodWeb::from_raw_edges(
        "chain-omnivory",
        &["Algae", "Daphnid", "Minnow", "Pike", "IsolatedBeetle"],
        &[(1, 0, 10.0, 1.0), (2, 0, 5.0, 0.5), (2, 1, 5.0, 0.5), (3, 2, 4.0, 0.4)],
    );
    let tl = compute_trophic_levels(&web).unwrap();
    assert!((tl[0] - 1.0).abs() < 1e-10);
    assert!((tl[1] - 2.0).abs() < 1e-10);
    assert!((tl[2] - 2.5).abs() < 1e-10);
    assert!((tl[3] - 3.5).abs() < 1e-10);
    assert!((tl[4] - 1.0).abs() < 1e-10);

    let metrics = compute_web_metrics(&web).unwrap();
    assert_eq!(metrics.isolated_species_count, 1);
    assert_eq!(metrics.motifs.omnivory_triangles, 1);
    assert_eq!(metrics.motifs.tri_trophic_chains, 2);
    let report = verify_graph_against_oracle(&web, 1e-8).unwrap();
    assert!(report.passed);
}

#[test]
fn closed_cycle_and_uncertain_edges_agree_with_oracle() {
    // 0 -> 1 -> 2 -> 0 closed cycle + basal 3 eaten partially by 0
    let web = FoodWeb::from_raw_edges(
        "cycle-with-anchor",
        &["A", "B", "C", "Basal"],
        &[(0, 1, 2.0, 0.4), (1, 2, 3.0, 0.5), (2, 0, 1.0, 0.2), (0, 3, 2.0, 0.3)],
    );
    let report = verify_graph_against_oracle(&web, 1e-7).unwrap();
    assert!(report.passed);

    let pure_cycle = FoodWeb::from_raw_edges(
        "pure-closed-cycle",
        &["X", "Y"],
        &[(0, 1, 1.0, 0.2), (1, 0, 1.0, 0.2)],
    );
    let pure_report = verify_graph_against_oracle(&pure_cycle, 1e-6).unwrap();
    assert!(pure_report.passed);

    let mc = compute_trophic_levels_with_uncertainty(&web, 40, 42).unwrap();
    assert!(mc[0].ci95_high >= mc[0].ci95_low);
    assert!(mc[0].mc_sd_tl > 0.0);
}

#[test]
fn multi_biome_ledger_separates_feeding_from_citations() {
    let (resolver, interactions, observations, sources) =
        build_multi_biome_synthetic_corpus(&SyntheticCorpusSpec::default());
    let mut ledger = ShardedLedger::new(resolver.snapshot().clone(), build_default_trait_catalog());
    let cfg = IngestionConfig::default();
    for s in sources.into_values() {
        ledger.register_source(s, &cfg).unwrap();
    }
    ledger.append_interactions(interactions, &cfg).unwrap();
    ledger.append_observations(observations, &cfg).unwrap();

    let feeding_web = FoodWeb::from_ledger(
        &ledger,
        "forest-feeding-only",
        Some(Biome::TerrestrialForest),
        None,
        EdgeLayerFilter::DirectFeedingOnly,
    )
    .unwrap();
    let cit_web = FoodWeb::from_ledger(
        &ledger,
        "forest-with-citations",
        Some(Biome::TerrestrialForest),
        None,
        EdgeLayerFilter::FeedingPlusVerifiedCitations,
    )
    .unwrap();
    assert!(feeding_web.species_count() >= 8);
    assert!(cit_web.link_count() >= feeding_web.link_count());
    let oracle_res = verify_graph_against_oracle(&feeding_web, 1e-7).unwrap();
    assert!(oracle_res.passed);
}
