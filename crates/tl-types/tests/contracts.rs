use tl_types::geo::{GeneralizedLocation, SensitivityTier, SpatialCoordinate};
use tl_types::provenance::{EvidenceChannel, EvidenceEdgeBundle, LicenseKind, ProvenanceStamp};
use tl_types::units::{BiomassDensity, BiomassDensityUnit, MassGrams, MassUnit, TimestampUtc};
use tl_types::{ConfigV1, ErrorCode, CONFIG_SCHEMA_V1};

#[test]
fn config_rejects_bad_version_and_unbounded_storage() {
    let bad_ver = serde_json::json!({
        "schema_version": "trophic-ledger/v0",
        "project_name": "trophic-ledger",
        "resource_bounds": ConfigV1::default().resource_bounds,
        "ingestion": ConfigV1::default().ingestion,
        "model": ConfigV1::default().model,
    });
    let err = ConfigV1::from_json_str(&bad_ver.to_string()).unwrap_err();
    assert_eq!(err.code(), ErrorCode::InvalidConfigVersion);

    let mut cfg = ConfigV1::default();
    assert_eq!(cfg.schema_version, CONFIG_SCHEMA_V1);
    cfg.resource_bounds.max_storage_bytes = 6_000_000_000;
    let err = cfg.validate().unwrap_err();
    assert_eq!(err.code(), ErrorCode::InvalidConfigValue);
}

#[test]
fn provenance_prevents_confidence_laundering() {
    let mut bundle = EvidenceEdgeBundle::new(
        "E1".into(),
        "TL:Vulpes_vulpes".into(),
        "TL:Lepus_europaeus".into(),
    );
    bundle
        .push_stamp(ProvenanceStamp {
            record_id: "R1".into(),
            source_id: "globi:test".into(),
            license: LicenseKind::CcBy,
            channel: EvidenceChannel::CoOccurrence,
            feeding_method: None,
            citation: None,
            doi: None,
            recorded_year: Some(2020),
            weight: 3.0,
            is_hypothesis: false,
        })
        .unwrap();
    assert_eq!(bundle.feeding_support_score, 0.0);
    assert!(bundle.co_occurrence_score > 0.5);
    bundle.verify_separation().unwrap();

    // Tamper with feeding score without direct feeding evidence -> must fail
    bundle.feeding_support_score = 0.75;
    let err = bundle.verify_separation().unwrap_err();
    assert_eq!(err.code(), ErrorCode::ConfidenceLaundering);
}

#[test]
fn sensitive_species_generalization_strips_raw_coordinates() {
    let coord = SpatialCoordinate::new(44.4280, -110.5885, Some(15.0)).unwrap();
    let gen = GeneralizedLocation::from_coordinate(
        coord,
        SensitivityTier::Sensitive,
        0.1,
        Some("Yellowstone".into()),
    )
    .unwrap();
    assert!(gen.generalized);
    assert!(gen.resolution_deg >= 1.0);
    assert!(gen.raw_lat_redacted.is_none());
    assert!(gen.raw_lon_redacted.is_none());
    gen.verify_sensitivity_policy("Ursus arctos horribilis").unwrap();

    let mut leaked = gen.clone();
    leaked.raw_lat_redacted = Some(44.4280);
    let err = leaked.verify_sensitivity_policy("Ursus arctos horribilis").unwrap_err();
    assert_eq!(err.code(), ErrorCode::SensitiveCoordinateDisclosure);
}

#[test]
fn unit_and_timestamp_conversions_hold() {
    let m1 = MassGrams::from_unit(2.5, MassUnit::Kilogram).unwrap();
    let m2 = MassGrams::from_unit(2_500_000.0, MassUnit::Milligram).unwrap();
    assert!((m1.as_grams() - m2.as_grams()).abs() < 1e-9);

    let b = BiomassDensity::from_unit(45.0, BiomassDensityUnit::KilogramsPerHectare).unwrap();
    assert!((b.as_g_m2() - 4.5).abs() < 1e-9);

    let ts = TimestampUtc::parse_flexible("2018-07-14/2018-07-20").unwrap();
    assert_eq!(ts.year, 2018);
    assert_eq!(ts.month, 7);
    assert_eq!(ts.decade(), 2010);

    assert!(TimestampUtc::parse_flexible("2099-01-01").is_err());
}
