use tl_graph::{compute_web_metrics, EdgeLayerFilter, FoodWeb};
use tl_ingest::{
    build_default_trait_catalog, build_multi_biome_synthetic_corpus, ShardedLedger,
    SyntheticCorpusSpec,
};
use tl_report::{
    export_darwin_core_eml_xml, export_darwin_core_occurrences_tsv, export_grid_geojson,
    format_biome_metrics_latex, render_food_web_svg,
};
use tl_spatial::GridCellSummary;
use tl_types::geo::Biome;
use tl_types::IngestionConfig;

#[test]
fn report_formatters_generate_valid_geojson_svg_dwc_and_latex() {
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
    let svg = render_food_web_svg(&web, 24).unwrap();
    assert!(svg.starts_with("<svg"));
    assert!(svg.contains("</svg>"));

    let metrics = compute_web_metrics(&web).unwrap();
    let tex = format_biome_metrics_latex(&[("Forest", "DirectFeeding", &metrics)]);
    assert!(tex.contains("\\begin{tabular}"));

    let cells = vec![GridCellSummary {
        grid_id: "G1.0_44.5_-110.5".into(),
        center_lat: 44.5,
        center_lon: -110.5,
        resolution_deg: 1.0,
        cell_area_km2: 8800.0,
        dominant_biome: Biome::TerrestrialForest,
        observation_count: 15,
        distinct_taxa_count: 6,
        total_effort_hours: 40.0,
        contains_sensitive_taxa: true,
    }];
    let geo = export_grid_geojson(&cells).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&geo).unwrap();
    assert_eq!(parsed["type"], "FeatureCollection");

    let dwc = export_darwin_core_occurrences_tsv(&ledger.interactions, 10);
    assert!(dwc.contains("occurrenceID\tlicense"));
    let eml = export_darwin_core_eml_xml("Trophic Ledger Test", ledger.interactions.len(), 20);
    assert!(eml.contains("<eml:eml"));
}
