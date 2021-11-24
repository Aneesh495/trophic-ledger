use tl_ecophy::{
    arrhenius_mte_rate, evaluate_functional_response, evaluate_thermal_mismatch_risk,
    FunctionalResponseKind, ThermalPerformanceCurve,
};

#[test]
fn mte_arrhenius_and_deutsch_tpc_behave_cleanly() {
    let r10 = arrhenius_mte_rate(500.0, 10.0, 0.65, 1.0).unwrap();
    let r20 = arrhenius_mte_rate(500.0, 20.0, 0.65, 1.0).unwrap();
    assert!(r20.whole_organism_rate_watts > r10.whole_organism_rate_watts * 1.8);
    assert!(r20.bergmann_projected_mass_g < r10.bergmann_projected_mass_g);

    let pred = ThermalPerformanceCurve {
        t_opt_c: 16.0,
        ct_max_c: 24.0,
        ct_min_c: 0.0,
        sigma_low_c: 4.5,
    };
    let prey = ThermalPerformanceCurve {
        t_opt_c: 21.0,
        ct_max_c: 31.0,
        ct_min_c: 2.0,
        sigma_low_c: 5.0,
    };
    let (p_hot, r_hot, gap) = evaluate_thermal_mismatch_risk(&pred, &prey, 22.5).unwrap();
    assert!(p_hot.relative_performance < r_hot.relative_performance);
    assert!(gap < 0.0);

    let t2 = evaluate_functional_response(FunctionalResponseKind::HollingTypeII, 10.0, 2.0, 0.25, 0.35, 0.2, 2.0).unwrap();
    let bd = evaluate_functional_response(FunctionalResponseKind::BeddingtonDeAngelis, 10.0, 4.0, 0.25, 0.35, 0.25, 2.0).unwrap();
    assert!(t2.ingestion_rate_per_day > bd.ingestion_rate_per_day);
}
