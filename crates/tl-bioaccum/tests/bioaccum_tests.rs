use tl_bioaccum::{
    evaluate_web_biomagnification, fit_trophic_magnification_factor, ChemicalCompoundProfile,
    TrophicResiduePoint,
};
use tl_graph::{EdgeLayerFilter, FoodWeb};
use tl_ingest::{
    build_default_trait_catalog, build_multi_biome_synthetic_corpus, ShardedLedger,
    SyntheticCorpusSpec,
};
use tl_types::geo::Biome;
use tl_types::{IngestionConfig, TaxonId};

#[test]
fn tmf_regression_and_web_biomagnification_scale_monotonically() {
    let reg = fit_trophic_magnification_factor(
        "PCB-153",
        &[
            TrophicResiduePoint {
                taxon_id: TaxonId("TL:Algae".into()),
                trophic_level: 1.0,
                concentration_ug_g: 0.05,
            },
            TrophicResiduePoint {
                taxon_id: TaxonId("TL:Zooplankton".into()),
                trophic_level: 2.0,
                concentration_ug_g: 0.25,
            },
            TrophicResiduePoint {
                taxon_id: TaxonId("TL:Trout".into()),
                trophic_level: 3.5,
                concentration_ug_g: 2.8,
            },
        ],
    )
    .unwrap();
    assert!(reg.tmf > 4.0);
    assert!(reg.biomagnifying);
    assert!(reg.r_squared > 0.99);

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
        "Lake",
        Some(Biome::FreshwaterLake),
        None,
        EdgeLayerFilter::DirectFeedingOnly,
    )
    .unwrap();

    let report =
        evaluate_web_biomagnification(&web, &ChemicalCompoundProfile::methylmercury(), 0.08)
            .unwrap();
    assert!(report.regression.tmf > 1.0);
    assert!(!report.top_exposed_taxa.is_empty());
}
