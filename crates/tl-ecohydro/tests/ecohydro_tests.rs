use tl_ecohydro::{
    assess_coldwater_refuge_squeeze, compute_river_continuum_profile, evaluate_estuary_ecocline,
};

#[test]
fn river_continuum_estuary_remane_and_thermal_refuge_work() {
    let headwater = compute_river_continuum_profile(1, None).unwrap();
    let midreach = compute_river_continuum_profile(5, None).unwrap();
    assert!(headwater.shredder_fraction > midreach.shredder_fraction);
    assert!(midreach.production_to_respiration_ratio > headwater.production_to_respiration_ratio);

    let remane_min = evaluate_estuary_ecocline(7.0, 0.8).unwrap();
    let marine = evaluate_estuary_ecocline(34.0, 0.8).unwrap();
    assert!(marine.relative_richness_remane > remane_min.relative_richness_remane);
    assert!(marine.anadromous_d15n_subsidy_permil > 2.0);

    let opt = assess_coldwater_refuge_squeeze(12.0, 9.2).unwrap();
    let hot = assess_coldwater_refuge_squeeze(22.5, 4.8).unwrap();
    assert!(!opt.coldwater_salmonid_squeeze);
    assert!(hot.coldwater_salmonid_squeeze);
}
