use tl_spatial::{
    audit_spatial_k_anonymity, classify_coordinate_biome, compute_effort_kde_surface,
    compute_getis_ord_hotspots, compute_morans_i, mask_sensitive_grid_batch, DiscreteGridIndex,
};
use tl_types::geo::{Biome, GeneralizedLocation, SensitivityTier, SpatialCoordinate};
use tl_types::TaxonId;

#[test]
fn spatial_grid_kde_morans_i_and_k_anonymity_work() {
    let coords = [
        (44.6, -110.5, 12.0, true, "TL:Canis_lupus"),
        (44.8, -110.2, 18.0, false, "TL:Cervus_canadensis"),
        (36.6, -121.9, 25.0, true, "TL:Enhydra_lutris"),
        (38.3, -76.3, 40.0, false, "TL:Morone_saxatilis"),
    ];

    let mut index = DiscreteGridIndex::new();
    let mut audit_recs = Vec::new();
    for (lat, lon, eff, sens, tid) in coords {
        let tier = if sens {
            SensitivityTier::Sensitive
        } else {
            SensitivityTier::Public
        };
        let sc = SpatialCoordinate::new(lat, lon, Some(20.0)).unwrap();
        let loc = GeneralizedLocation::from_coordinate(sc, tier, 0.25, None).unwrap();
        let biome = classify_coordinate_biome(lat, lon, None);
        assert_ne!(biome, Biome::Unknown);
        index.insert_observation(&loc, &TaxonId(tid.into()), biome, eff, sens);
        audit_recs.push((TaxonId(tid.into()), tid.to_string(), loc));
    }

    let cells = index.summarize_cells();
    assert!(!cells.is_empty());
    let kde = compute_effort_kde_surface(&cells, 400.0);
    assert_eq!(kde.cell_count, cells.len());
    assert!(kde.gini_inequality >= 0.0 && kde.gini_inequality <= 1.0);

    let moran = compute_morans_i(&cells, 3000.0, |c| c.total_effort_hours).unwrap();
    assert!(moran.is_finite());

    let audit = audit_spatial_k_anonymity(&audit_recs, 1).unwrap();
    assert!(audit.passed);
    assert!(audit.min_grid_deg_observed >= 1.0);

    // Verify mask_sensitive_grid_batch redacts an intentionally unmasked sensitive coordinate
    let mut batch = vec![(
        "Canis lupus".to_string(),
        GeneralizedLocation {
            grid_id: "G0.10_44.65_-110.55".into(),
            resolution_deg: 0.1,
            cell_center_lat: 44.65,
            cell_center_lon: -110.55,
            cell_area_km2: 80.0,
            generalized: false,
            sensitivity_tier: SensitivityTier::Sensitive,
            raw_lat_redacted: Some(44.62),
            raw_lon_redacted: Some(-110.52),
            locality_label: None,
        },
    )];
    let masked = mask_sensitive_grid_batch(&mut batch).unwrap();
    assert_eq!(masked, 1);
    assert!(batch[0].1.raw_lat_redacted.is_none());
    assert!(batch[0].1.resolution_deg >= 1.0);

    let hotspots = compute_getis_ord_hotspots(&cells, 2500.0, |c| c.total_effort_hours).unwrap();
    assert_eq!(hotspots.cell_count, cells.len());
}
