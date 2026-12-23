use std::io::Cursor;
use tl_ingest::{
    build_default_trait_catalog, build_multi_biome_synthetic_corpus, ingest_globi_tsv_reader,
    parse_gbif_search_json, ShardedLedger, SyntheticCorpusSpec,
};
use tl_taxonomy::{build_curated_backbone, TaxonResolver};
use tl_types::{ErrorCode, IngestionConfig, LicenseKind, ResourceBounds, SourceMetadata};

#[test]
fn globi_tsv_ingestion_filters_noise_and_separates_channels() {
    let tsv = concat!(
        "sourceTaxonId\tsourceTaxonName\tsourceTaxonRank\tsourceTaxonPathNames\tsourceBasisOfRecordName\tinteractionTypeName\ttargetTaxonId\ttargetTaxonName\ttargetTaxonRank\ttargetTaxonPathNames\tdecimalLatitude\tdecimalLongitude\teventDate\treferenceCitation\treferenceDoi\tsourceNamespace\n",
        "no:match\thttps://academic.oup.com/article/1\t\t\t\tinteractsWith\t\tAuthor, A., Author, B., 2020\t\t\t\t\t\t\t\tSternerLab/sterner2023\n",
        "COL:1\tCanis lupus\tspecies\tEukaryota | Animalia | Chordata | Mammalia | Carnivora | Canidae\tgutContent\tpreysOn\tCOL:2\tCervus canadensis\tspecies\tEukaryota | Animalia | Chordata | Mammalia | Artiodactyla | Cervidae\t44.62\t-110.50\t2020-05-12\tWolf study\t10.1000/wolf\tglobi:test\n",
        "COL:3\tVulpes vulpes\tspecies\tEukaryota | Animalia | Chordata | Mammalia | Carnivora | Canidae\tliterature\tinteractsWith\tCOL:4\tLepus americanus\tspecies\tEukaryota | Animalia | Chordata | Mammalia | Lagomorpha | Leporidae\t44.60\t-110.48\t1985-03-01\tOld monograph\t\tglobi:test\n"
    );
    let snap = build_curated_backbone("2026.12", "2026-12-23T00:00:00Z");
    let mut resolver = TaxonResolver::new(snap, Default::default());
    let cfg = IngestionConfig::default();
    let (records, _sources, stats) =
        ingest_globi_tsv_reader(Cursor::new(tsv.as_bytes()), 100, &cfg, &mut resolver).unwrap();

    assert_eq!(stats.rows_scanned, 3);
    assert_eq!(stats.rows_rejected_noise, 1);
    assert_eq!(records.len(), 2);

    // First valid record is direct feeding and sensitive (Canis lupus), so raw coords must be stripped
    let r0 = &records[0];
    assert_eq!(r0.channel, tl_types::EvidenceChannel::DirectFeeding);
    let loc0 = r0.survey.location.as_ref().unwrap();
    assert!(loc0.generalized);
    assert!(loc0.raw_lat_redacted.is_none());

    // Second valid record is literature citation only
    let r1 = &records[1];
    assert_eq!(r1.channel, tl_types::EvidenceChannel::LiteratureCitation);
}

#[test]
fn gbif_parser_redacts_iucn_sensitive_species() {
    let payload = serde_json::json!({
        "results": [
            {
                "key": 998877,
                "datasetKey": "ds-123",
                "scientificName": "Gulo gulo (Linnaeus, 1758)",
                "species": "Gulo gulo",
                "kingdom": "Animalia",
                "basisOfRecord": "HUMAN_OBSERVATION",
                "individualCount": 2,
                "decimalLatitude": 63.4567,
                "decimalLongitude": -145.1234,
                "eventDate": "2021-06-15",
                "locality": "Alaska boreal forest",
                "license": "CC_BY_4_0",
                "iucnRedListCategory": "VU"
            }
        ]
    });
    let snap = build_curated_backbone("2026.12", "2026-12-23T00:00:00Z");
    let mut resolver = TaxonResolver::new(snap, Default::default());
    let obs = parse_gbif_search_json(&payload.to_string(), &IngestionConfig::default(), &mut resolver).unwrap();
    assert_eq!(obs.len(), 1);
    let loc = obs[0].survey.location.as_ref().unwrap();
    assert!(loc.generalized);
    assert!(loc.raw_lat_redacted.is_none());
    assert!(loc.resolution_deg >= 1.0);
}

#[test]
fn sharded_ledger_save_load_and_rejects_restricted_license() {
    let (resolver, interactions, observations, sources) =
        build_multi_biome_synthetic_corpus(&SyntheticCorpusSpec::default());
    let traits = build_default_trait_catalog();
    let cfg = IngestionConfig::default();
    let bounds = ResourceBounds::default();

    let mut ledger = ShardedLedger::new(resolver.snapshot().clone(), traits);
    for s in sources.into_values() {
        ledger.register_source(s, &cfg).unwrap();
    }
    ledger.append_interactions(interactions, &cfg).unwrap();
    ledger.append_observations(observations, &cfg).unwrap();

    // Restricted source must be rejected
    let restricted = SourceMetadata {
        source_id: "prop:1".into(),
        dataset_name: "Private".into(),
        source_url: "https://example.com".into(),
        doi: None,
        license: LicenseKind::Restricted,
        retrieved_utc: "2026-12-23T00:00:00Z".into(),
        source_revision: "1".into(),
        payload_sha256: None,
    };
    assert_eq!(
        ledger.register_source(restricted, &cfg).unwrap_err().code(),
        ErrorCode::LicenseRejected
    );

    let tmp_dir = std::env::temp_dir().join("tl_ingest_ledger_test");
    let _ = std::fs::remove_dir_all(&tmp_dir);
    let (manifest, summary) = ledger.save_sharded(&tmp_dir, &bounds, "test-rev").unwrap();
    assert!(summary.total_interactions > 100);
    assert!(summary.total_observations > 50);
    manifest.verify_aggregate().unwrap();

    let reloaded = ShardedLedger::load_verified(&tmp_dir, &cfg).unwrap();
    assert_eq!(reloaded.interactions.len(), ledger.interactions.len());
    let _ = std::fs::remove_dir_all(&tmp_dir);
}
