use std::collections::BTreeSet;
use tl_conservation::{
    assess_trophic_viability, compute_pauly_mean_trophic_level, select_minimum_reserve_set,
    CandidatePlanningUnit, HarvestCatchRecord,
};
use tl_graph::{EdgeLayerFilter, FoodWeb};
use tl_ingest::{
    build_default_trait_catalog, build_multi_biome_synthetic_corpus, ShardedLedger,
    SyntheticCorpusSpec,
};
use tl_types::geo::Biome;
use tl_types::{IngestionConfig, TaxonId};

#[test]
fn reserve_complementarity_pauly_mtl_and_viability_work() {
    let targets: BTreeSet<TaxonId> = ["TL:A", "TL:B", "TL:C", "TL:D"]
        .into_iter()
        .map(|s| TaxonId(s.into()))
        .collect();
    let units = vec![
        CandidatePlanningUnit {
            unit_id: "U1".into(),
            area_km2: 400.0,
            annual_management_cost: 50.0,
            contains_sensitive_taxa: true,
            taxa_present: vec![TaxonId("TL:A".into()), TaxonId("TL:B".into())],
        },
        CandidatePlanningUnit {
            unit_id: "U2".into(),
            area_km2: 350.0,
            annual_management_cost: 45.0,
            contains_sensitive_taxa: false,
            taxa_present: vec![TaxonId("TL:C".into()), TaxonId("TL:D".into())],
        },
        CandidatePlanningUnit {
            unit_id: "U3".into(),
            area_km2: 900.0,
            annual_management_cost: 120.0,
            contains_sensitive_taxa: false,
            taxa_present: vec![TaxonId("TL:A".into())],
        },
    ];
    let plan = select_minimum_reserve_set(&units, &targets, 5).unwrap();
    assert_eq!(plan.covered_taxa_count, 4);
    assert_eq!(plan.selected_units.len(), 2);

    let catches = vec![
        HarvestCatchRecord { year: 1990, taxon_id: TaxonId("TL:Cod".into()), trophic_level: 4.1, biomass_tonnes: 100.0 },
        HarvestCatchRecord { year: 1990, taxon_id: TaxonId("TL:Sardine".into()), trophic_level: 2.5, biomass_tonnes: 40.0 },
        HarvestCatchRecord { year: 2010, taxon_id: TaxonId("TL:Cod".into()), trophic_level: 4.1, biomass_tonnes: 20.0 },
        HarvestCatchRecord { year: 2010, taxon_id: TaxonId("TL:Sardine".into()), trophic_level: 2.5, biomass_tonnes: 140.0 },
    ];
    let mtl = compute_pauly_mean_trophic_level(&catches, 0.10).unwrap();
    assert!(mtl.fishing_down_detected);

    let (res, ints, obs, srcs) = build_multi_biome_synthetic_corpus(&SyntheticCorpusSpec::default());
    let mut ledger = ShardedLedger::new(res.snapshot().clone(), build_default_trait_catalog());
    let icfg = IngestionConfig::default();
    for s in srcs.into_values() {
        ledger.register_source(s, &icfg).unwrap();
    }
    ledger.append_interactions(ints, &icfg).unwrap();
    ledger.append_observations(obs, &icfg).unwrap();
    let web = FoodWeb::from_ledger(&ledger, "Forest", Some(Biome::TerrestrialForest), None, EdgeLayerFilter::DirectFeedingOnly).unwrap();
    let viab = assess_trophic_viability(&web);
    assert!(viab.mean_viability > 0.0);
}
