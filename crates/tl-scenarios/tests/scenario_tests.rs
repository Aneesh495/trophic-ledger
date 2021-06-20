use tl_graph::{EdgeLayerFilter, FoodWeb};
use tl_ingest::{
    build_default_trait_catalog, build_multi_biome_synthetic_corpus, ShardedLedger,
    SyntheticCorpusSpec,
};
use tl_predict::run_full_benchmark_suite;
use tl_scenarios::{
    compute_observation_gaps, run_conflicting_edge_demonstration, run_counterfactual_campaign,
    ScenarioIntervention,
};
use tl_types::geo::Biome;
use tl_types::{IngestionConfig, ModelConfig, TaxonId};

#[test]
fn counterfactual_campaign_tests_two_families_and_preserves_nulls() {
    let (resolver, interactions, observations, sources) =
        build_multi_biome_synthetic_corpus(&SyntheticCorpusSpec::default());
    let mut ledger = ShardedLedger::new(resolver.snapshot().clone(), build_default_trait_catalog());
    let cfg = IngestionConfig::default();
    for s in sources.into_values() {
        ledger.register_source(s, &cfg).unwrap();
    }
    ledger.append_interactions(interactions, &cfg).unwrap();
    ledger.append_observations(observations, &cfg).unwrap();

    let web = FoodWeb::from_ledger(
        &ledger,
        "forest",
        Some(Biome::TerrestrialForest),
        None,
        EdgeLayerFilter::DirectFeedingOnly,
    )
    .unwrap();

    let interventions = vec![
        ScenarioIntervention::Baseline,
        ScenarioIntervention::SpeciesRemoval {
            taxon_id: TaxonId("TL:Canis_lupus".into()),
            label: "Remove Gray Wolf".into(),
        },
        ScenarioIntervention::WarmingMetabolicShift {
            delta_celsius: 3.0,
            label: "+3C Metabolic Shift".into(),
        },
    ];
    let report = run_counterfactual_campaign(&web, &interventions, 8, 17).unwrap();
    assert_eq!(report.parameter_families.len(), 2);
    assert_eq!(report.outcomes.len(), 6);

    let gaps = compute_observation_gaps(&ledger).unwrap();
    assert!(!gaps.is_empty());
    // Ensure sensitive grid cells stay generalized (>= 1.0 deg)
    for g in &gaps {
        if g.generalized_for_sensitivity {
            assert!(g.resolution_deg >= 1.0);
        }
    }
}

#[test]
fn portfolio_demonstration_varies_effort_and_removal_scenarios() {
    let (resolver, interactions, observations, sources) =
        build_multi_biome_synthetic_corpus(&SyntheticCorpusSpec::default());
    let mut ledger = ShardedLedger::new(resolver.snapshot().clone(), build_default_trait_catalog());
    let icfg = IngestionConfig::default();
    for s in sources.into_values() {
        ledger.register_source(s, &icfg).unwrap();
    }
    ledger.append_interactions(interactions, &icfg).unwrap();
    ledger.append_observations(observations, &icfg).unwrap();

    let mcfg = ModelConfig {
        max_epochs: 35,
        ..Default::default()
    };
    let bench = run_full_benchmark_suite(&ledger, &mcfg).unwrap();
    let model = bench.best_model_for_inference.unwrap();

    let receipt = run_conflicting_edge_demonstration(
        &ledger,
        &model,
        &TaxonId("TL:Vulpes_vulpes".into()),
        &TaxonId("TL:Odocoileus_hemionus".into()),
    )
    .unwrap();
    assert_eq!(receipt.direct_feeding_count, 1);
    assert_eq!(receipt.co_occurrence_count, 6);
    assert_eq!(receipt.literature_citation_count, 4);
    assert_eq!(receipt.effort_sweep.len(), 4);
    assert_eq!(receipt.removal_projections.len(), 6);
    assert!(receipt.receipt_sha256.is_some());
}
