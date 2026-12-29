use tl_dynamics::stability::analyze_stability;
use tl_dynamics::{
    build_system_from_web, compute_robustness_curve, integrate_rk4, integrate_rk45,
    propagate_transfer_uncertainty, verify_stability_against_oracle, DynamicsFamily,
    DynamicsParameters, RemovalOrder,
};
use tl_graph::FoodWeb;

#[test]
fn glv_and_atn_integrate_and_pass_stability_oracle() {
    let web = FoodWeb::from_raw_edges(
        "tri-trophic",
        &["Basal", "Herbivore", "Predator"],
        &[(1, 0, 8.0, 0.5), (2, 1, 5.0, 0.4)],
    );

    let glv_params = DynamicsParameters {
        family: DynamicsFamily::GeneralizedLotkaVolterra,
        horizon_years: 20.0,
        dt_years: 0.02,
        ..Default::default()
    };
    let sys_glv = build_system_from_web(&web, glv_params).unwrap();
    let rep_glv = verify_stability_against_oracle(&sys_glv, 1e-2).unwrap();
    assert!(rep_glv.passed);

    let atn_params = DynamicsParameters {
        family: DynamicsFamily::AllometricTrophicNetwork,
        horizon_years: 20.0,
        dt_years: 0.02,
        ..Default::default()
    };
    let sys_atn = build_system_from_web(&web, atn_params).unwrap();
    let rep_atn = verify_stability_against_oracle(&sys_atn, 5e-2).unwrap();
    assert!(rep_atn.passed);
    let traj = integrate_rk45(&sys_atn, 1e-6, 1e-7).unwrap();
    let stab = analyze_stability(&sys_atn, &traj.final_biomass).unwrap();
    assert!(stab.surviving_fraction > 0.0);
}

#[test]
fn transfer_uncertainty_and_removal_robustness_differentiate_strategies() {
    let web = FoodWeb::from_raw_edges(
        "hub-web",
        &["Grass", "Shrub", "Hare", "Deer", "Fox", "Wolf"],
        &[
            (2, 0, 5.0, 0.5),
            (2, 1, 3.0, 0.4),
            (3, 0, 6.0, 0.6),
            (3, 1, 5.0, 0.5),
            (4, 2, 4.0, 0.4),
            (5, 2, 2.0, 0.3),
            (5, 3, 6.0, 0.5),
        ],
    );
    let params = DynamicsParameters {
        horizon_years: 12.0,
        dt_years: 0.05,
        ..Default::default()
    };
    let unc = propagate_transfer_uncertainty(&web, &params, 12, 77).unwrap();
    assert_eq!(unc.replicates, 12);
    assert!(unc.trait_total_biomass_mean > 0.0);

    let r_basal = compute_robustness_curve(&web, RemovalOrder::BasalFirst, 1);
    let r_apex = compute_robustness_curve(&web, RemovalOrder::ApexFirst, 1);
    // Removing basal species collapses consumers faster than removing apex predators first
    assert!(r_basal.r50_primary_fraction <= r_apex.r50_primary_fraction);
    let rk4 = integrate_rk4(&build_system_from_web(&web, params).unwrap()).unwrap();
    assert!(rk4.total_final_biomass > 0.0);
}

#[test]
fn rk4_ends_at_declared_horizon_and_integrates_fractional_last_step() {
    let web = FoodWeb::from_raw_edges("one-basal", &["Basal"], &[]);
    for horizon in [0.25, 0.2, 0.05, 0.0, 0.3] {
        let params = DynamicsParameters {
            family: DynamicsFamily::GeneralizedLotkaVolterra,
            horizon_years: horizon,
            dt_years: 0.1,
            ..Default::default()
        };
        let sys = build_system_from_web(&web, params).unwrap();
        let traj = integrate_rk4(&sys).unwrap();
        let b0 = sys.initial_biomass[0];
        let k = sys.carrying_capacity[0];
        let rate = sys.growth_or_mortality[0];
        let expected = k / (1.0 + (k / b0 - 1.0) * (-rate * horizon).exp());
        assert_eq!(traj.times.last().copied(), Some(horizon));
        assert!(traj.times.windows(2).all(|w| w[0] < w[1]));
        assert!((traj.final_biomass[0] - expected).abs() <= 2e-5 * expected.max(1.0),
                "actual {} expected {}", traj.final_biomass[0], expected);
    }
}

#[test]
fn rk4_rejects_invalid_time_parameters() {
    let web = FoodWeb::from_raw_edges("one-basal", &["Basal"], &[]);
    for (horizon, dt) in [(1.0, 0.0), (1.0, -0.1), (-1.0, 0.1), (f64::NAN, 0.1), (1.0, f64::INFINITY)] {
        let params = DynamicsParameters { horizon_years: horizon, dt_years: dt, ..Default::default() };
        let sys = build_system_from_web(&web, params).unwrap();
        assert!(integrate_rk4(&sys).is_err());
    }
}

#[test]
fn rk45_returns_exact_short_and_fractional_horizons() {
    let web = FoodWeb::from_raw_edges("one-basal", &["Basal"], &[]);
    for horizon in [0.0, 1e-15, 5e-13, 1e-12, 1e-10, 0.12345] {
        let params = DynamicsParameters {
            horizon_years: horizon,
            dt_years: 0.02,
            ..Default::default()
        };
        let sys = build_system_from_web(&web, params).unwrap();
        let trajectory = integrate_rk45(&sys, 1e-6, 1e-7).unwrap();
        assert_eq!(trajectory.times.last().copied(), Some(horizon));
        assert!(trajectory.times.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(trajectory.steps_taken == 0, horizon == 0.0);
        assert_eq!(trajectory.states.last(), Some(&trajectory.final_biomass));
    }
}

#[test]
fn rk45_rejects_nonfinite_negative_or_zero_time_and_invalid_tolerances() {
    let web = FoodWeb::from_raw_edges("one-basal", &["Basal"], &[]);
    // Zero horizon means the original implementation returned before validating
    // either tolerance or the initial step, even for impossible parameters.
    for (horizon, dt, rtol, atol) in [
        (0.0, 0.0, 1e-6, 1e-7),
        (-1.0, 0.02, 1e-6, 1e-7),
        (f64::NAN, 0.02, 1e-6, 1e-7),
        (0.0, 0.02, f64::NAN, 1e-7),
        (0.0, 0.02, -1e-6, 1e-7),
        (0.0, 0.02, 1e-6, 0.0),
        (0.0, f64::INFINITY, 1e-6, 1e-7),
    ] {
        let params = DynamicsParameters {
            horizon_years: horizon,
            dt_years: dt,
            ..Default::default()
        };
        let sys = build_system_from_web(&web, params).unwrap();
        assert!(integrate_rk45(&sys, rtol, atol).is_err());
    }
}
