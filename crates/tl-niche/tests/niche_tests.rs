use tl_graph::{EdgeLayerFilter, FoodWeb};
use tl_ingest::{
    build_default_trait_catalog, build_multi_biome_synthetic_corpus, ShardedLedger,
    SyntheticCorpusSpec,
};
use tl_niche::{
    build_competition_projection, compute_diet_niche_breadth_and_overlap,
    compute_functional_hypervolume, TraitCoordinate,
};
use tl_types::geo::Biome;
use tl_types::{IngestionConfig, TaxonId};

#[test]
fn niche_breadth_hypervolume_and_competition_work() {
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

    let niche = compute_diet_niche_breadth_and_overlap(&web).unwrap();
    assert!(niche.consumer_count > 3);
    assert!(!niche.top_overlaps.is_empty());

    let comp = build_competition_projection(&web, 0.01);
    assert!(comp.competition_links > 0);
    assert!(comp.competition_density > 0.0 && comp.competition_density <= 1.0);

    let coords = vec![
        TraitCoordinate {
            taxon_id: TaxonId("TL:A".into()),
            log10_body_mass_g: 0.5,
            trophic_level: 1.0,
            log10_dispersal_km: 0.1,
        },
        TraitCoordinate {
            taxon_id: TaxonId("TL:B".into()),
            log10_body_mass_g: 2.0,
            trophic_level: 2.2,
            log10_dispersal_km: 1.0,
        },
        TraitCoordinate {
            taxon_id: TaxonId("TL:C".into()),
            log10_body_mass_g: 4.5,
            trophic_level: 3.4,
            log10_dispersal_km: 2.1,
        },
        TraitCoordinate {
            taxon_id: TaxonId("TL:D".into()),
            log10_body_mass_g: 1.2,
            trophic_level: 2.0,
            log10_dispersal_km: 0.7,
        },
    ];
    let hv = compute_functional_hypervolume(&coords, 42, 1200).unwrap();
    assert!(hv.functional_richness_hypervolume > 0.0);
    assert!(hv.functional_evenness_feve >= 0.0 && hv.functional_evenness_feve <= 1.0);
}
