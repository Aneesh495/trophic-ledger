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

#[test]
fn abstract_path_centrality_counts_all_sources_after_two_hundred() {
    use tl_graph::{WebEdge, WebNode};
    use tl_types::taxonomy::TaxonId;
    use tl_types::traits::TrophicGuild;

    let n = 203usize;
    let nodes: Vec<_> = (0..n)
        .map(|i| WebNode {
            index: i,
            taxon_id: TaxonId(format!("synthetic:{i}")),
            accepted_name: format!("abstract node {i}"),
            guild: TrophicGuild::Omnivore,
            body_mass_g: 1.0,
            sensitive: false,
            isolated: false,
            observation_count: 0,
            mean_biomass_g_m2: 0.0,
        })
        .collect();
    let edges = (1..n)
        .map(|i| WebEdge {
            consumer_idx: i,
            resource_idx: i - 1,
            consumer_id: nodes[i].taxon_id.clone(),
            resource_id: nodes[i - 1].taxon_id.clone(),
            weight: 1.0,
            weight_sd: 0.0,
            feeding_records: 0,
            citation_records: 0,
            co_occurrence_records: 0,
            hypothesis_probability: None,
        })
        .collect();
    let web = FoodWeb {
        label: "abstract path topology".into(),
        taxon_to_idx: nodes.iter().map(|node| (node.taxon_id.clone(), node.index)).collect(),
        nodes,
        edges,
        diet_matrix: vec![vec![0.0; n]; n],
        diet_sd_matrix: vec![vec![0.0; n]; n],
    };
    let report = compute_web_network_centralities(&web);
    assert_eq!(report.species_evaluated, n);
    assert_eq!(report.top_connectors[0].taxon_id, TaxonId("synthetic:101".into()));
    // Ordered source-target pairs whose unique path crosses vertex i.
    let denom = ((n - 1) * (n - 2)) as f64;
    for row in report.top_connectors {
        let i: usize = row.taxon_id.as_str().split(':').nth(1).unwrap().parse().unwrap();
        let expected = (2 * i * (n - 1 - i)) as f64 / denom;
        assert!((row.betweenness_centrality - expected).abs() < 1e-12);
    }
}
