use tl_marine::{compute_dvm_biological_pump, fit_sheldon_size_spectrum};

#[test]
fn marine_pump_and_sheldon_size_spectrum_hold() {
    let cold = compute_dvm_biological_pump(900.0, 6.0, 0.45, 0.86).unwrap();
    let warm = compute_dvm_biological_pump(900.0, 26.0, 0.45, 0.86).unwrap();
    assert!(cold.eppley_f_ratio > warm.eppley_f_ratio);
    assert!(cold.flux_reaching_bathypelagic_1000m > warm.flux_reaching_bathypelagic_1000m);

    // Classic Sheldon spectrum: constant biomass per log mass bin => abundance N ~ M^{-1}
    let spec = fit_sheldon_size_spectrum(&[
        (0.01, 10.0),
        (1.0, 10.0),
        (100.0, 10.0),
        (10_000.0, 10.0),
    ])
    .unwrap();
    assert!((spec.log10_slope_b + 1.0).abs() < 1e-6);
    assert_eq!(spec.exploitation_status, "balanced_sheldon_equilibrium");
}
