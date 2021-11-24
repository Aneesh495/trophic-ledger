use tl_dispersal::{
    dispersal_kernel_density, evaluate_island_equilibrium, expected_dispersal_reach_km,
    DispersalKernelKind,
};

#[test]
fn kernels_and_trophic_island_biogeography_hold() {
    let fat = expected_dispersal_reach_km(DispersalKernelKind::Clark2DtFatTailed, 10.0);
    let gauss = expected_dispersal_reach_km(DispersalKernelKind::Gaussian, 10.0);
    assert!(fat > gauss);
    let d0 = dispersal_kernel_density(DispersalKernelKind::Exponential, 0.0, 5.0, 0.5).unwrap();
    let d5 = dispersal_kernel_density(DispersalKernelKind::Exponential, 5.0, 5.0, 0.5).unwrap();
    assert!(d0 > d5);

    let big_near = evaluate_island_equilibrium(500.0, 10.0, 200, 2.0).unwrap();
    let small_far = evaluate_island_equilibrium(15.0, 150.0, 200, 3.2).unwrap();
    assert!(big_near.equilibrium_richness_s_star > small_far.equilibrium_richness_s_star * 2.0);
}
