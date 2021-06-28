use std::thread;
use std::time::Duration;
use tl_ingest::{
    build_default_trait_catalog, build_multi_biome_synthetic_corpus, ShardedLedger,
    SyntheticCorpusSpec,
};
use tl_server::{export_web_csv, export_web_graphml, serve_atlas, AtlasState};
use tl_types::IngestionConfig;

#[test]
fn atlas_server_serves_health_graph_attribution_demo_and_exports() {
    let (resolver, interactions, observations, sources) =
        build_multi_biome_synthetic_corpus(&SyntheticCorpusSpec::default());
    let mut ledger = ShardedLedger::new(resolver.snapshot().clone(), build_default_trait_catalog());
    let cfg = IngestionConfig::default();
    for s in sources.into_values() {
        ledger.register_source(s, &cfg).unwrap();
    }
    ledger.append_interactions(interactions, &cfg).unwrap();
    ledger.append_observations(observations, &cfg).unwrap();

    let state = AtlasState::from_ledger(ledger, None).unwrap();
    let port = 18765u16;
    let handle = thread::spawn(move || {
        serve_atlas(state, port, Some(5)).unwrap();
    });
    thread::sleep(Duration::from_millis(120));

    let health: serde_json::Value = ureq::get(&format!("http://127.0.0.1:{}/api/health", port))
        .call()
        .unwrap()
        .into_json()
        .unwrap();
    assert_eq!(health["status"], "ok");

    let graph: serde_json::Value =
        ureq::get(&format!("http://127.0.0.1:{}/api/web/graph?biome=forest", port))
            .call()
            .unwrap()
            .into_json()
            .unwrap();
    assert!(graph["nodes"].as_array().unwrap().len() >= 8);

    let attr: serde_json::Value = ureq::get(&format!(
        "http://127.0.0.1:{}/api/edge/attribution?consumer=TL:Vulpes_vulpes&resource=TL:Odocoileus_hemionus",
        port
    ))
    .call()
    .unwrap()
    .into_json()
    .unwrap();
    assert_eq!(attr["bundle"]["feeding_evidence"].as_array().unwrap().len(), 1);
    assert_eq!(attr["bundle"]["literature_citations"].as_array().unwrap().len(), 4);

    let demo: serde_json::Value = ureq::post(&format!("http://127.0.0.1:{}/api/demonstration/run", port))
        .send_json(serde_json::json!({
            "consumer_taxon_id": "TL:Vulpes_vulpes",
            "resource_taxon_id": "TL:Odocoileus_hemionus"
        }))
        .unwrap()
        .into_json()
        .unwrap();
    assert_eq!(demo["effort_sweep"].as_array().unwrap().len(), 4);

    let csv = ureq::get(&format!("http://127.0.0.1:{}/api/export?format=csv&biome=forest", port))
        .call()
        .unwrap()
        .into_string()
        .unwrap();
    assert!(csv.contains("consumer_id,consumer_name"));

    handle.join().unwrap();

    // Also test export helpers directly
    let web = tl_graph::FoodWeb::from_raw_edges("x", &["A", "B"], &[(0, 1, 2.0, 0.2)]);
    assert!(export_web_csv(&web).contains("TL:A"));
    assert!(export_web_graphml(&web).unwrap().contains("<graphml"));
}
