use tl_landscape::{
    compute_core_interior_fraction, compute_hanski_metapopulation_capacity, HabitatPatchGeometry,
    LandscapePatchNode,
};

#[test]
fn hanski_capacity_and_patch_core_area_hold() {
    let patches = vec![
        LandscapePatchNode {
            patch_id: "P1".into(),
            lat_deg: 44.6,
            lon_deg: -110.5,
            area_km2: 80.0,
            quality_weight: 1.0,
        },
        LandscapePatchNode {
            patch_id: "P2".into(),
            lat_deg: 44.65,
            lon_deg: -110.42,
            area_km2: 45.0,
            quality_weight: 0.9,
        },
        LandscapePatchNode {
            patch_id: "P3".into(),
            lat_deg: 44.7,
            lon_deg: -110.35,
            area_km2: 25.0,
            quality_weight: 0.8,
        },
    ];
    let conn = compute_hanski_metapopulation_capacity(&patches, 30.0).unwrap();
    assert!(conn.metapopulation_capacity_lambda_m > 100.0);
    assert!(conn.effective_mesh_size_km2 > 20.0);

    let edge = compute_core_interior_fraction(
        &HabitatPatchGeometry {
            patch_id: "ForestBlock".into(),
            area_ha: 500.0,
            perimeter_m: 9500.0,
        },
        120.0,
    )
    .unwrap();
    assert!(edge.core_fraction > 0.7 && edge.core_fraction < 1.0);
    assert!(edge.patton_shape_index >= 1.0);
}
