use tl_experiments::{
    compare_press_vs_pulse, estimate_detection_power, minimum_survey_effort_curve,
    run_factorial_removal_design,
};
use tl_dynamics::DynamicsParameters;
use tl_graph::{EdgeLayerFilter, FoodWeb};
use tl_ingest::{build_default_trait_catalog, build_multi_biome_synthetic_corpus, ShardedLedger, SyntheticCorpusSpec};
use tl_types::geo::Biome;
use tl_types::{IngestionConfig, TaxonId};

#[test]
fn power_curve_press_pulse_and_factorial_design_work() {
    let pwr = estimate_detection_power(20, 0.25, 0.04, 0.05, 42, 400).unwrap();
    assert!(pwr.simulated_power > 0.70);
    let curve = minimum_survey_effort_curve(0.20, 0.04, &[5, 15, 30, 60], 42).unwrap();
    assert_eq!(curve.len(), 4);
    assert!(curve[3].power >= curve[0].power);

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
        "forest",
        Some(Biome::TerrestrialForest),
        None,
        EdgeLayerFilter::DirectFeedingOnly,
    )
    .unwrap();

    let pp = compare_press_vs_pulse(&web, &DynamicsParameters::default(), 0.45).unwrap();
    assert!(pp.pulse.resistance_index < 0.99);
    assert!(pp.pulse.terminal_biomass_g_m2 >= pp.press.terminal_biomass_g_m2 - 1e-3);

    let fact = run_factorial_removal_design(
        &web,
        &[TaxonId("TL:Canis_lupus".into()), TaxonId("TL:Vulpes_vulpes".into())],
        &DynamicsParameters::default(),
        true,
    )
    .unwrap();
    assert_eq!(fact.treatments.len(), 8);
    assert!(fact.non_additive_interaction_g_m2.is_some());
}
