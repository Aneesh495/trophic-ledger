use std::collections::BTreeSet;
use tl_timeseries::{
    circular_mean_day_of_year, compute_community_synchrony, compute_phenological_mismatch,
    detect_regime_changepoint, lagged_cross_correlation, mann_kendall_sen, partition_beta_diversity,
    PhenologyObservation, TaxonTimeSeries,
};
use tl_types::taxonomy::TaxonId;

#[test]
fn phenology_mismatch_detects_warming_drift_across_decades() {
    let con = TaxonId("TL:Parus_major".into());
    let res = TaxonId("TL:Operophtera_brumata".into());
    let mut obs = Vec::new();
    for y in 2000..=2020 {
        let dt = (y - 2000) as f64;
        // Moth caterpillar advances 0.5 days/year, bird only 0.15 days/year -> growing mismatch
        obs.push(PhenologyObservation {
            taxon_id: res.clone(),
            year: y,
            day_of_year: 135.0 - 0.5 * dt,
            abundance_weight: 10.0,
            spring_temp_anomaly_c: Some(0.04 * dt),
        });
        obs.push(PhenologyObservation {
            taxon_id: con.clone(),
            year: y,
            day_of_year: 135.0 - 0.15 * dt,
            abundance_weight: 5.0,
            spring_temp_anomaly_c: Some(0.04 * dt),
        });
    }
    let report = compute_phenological_mismatch(con, res, &obs, 7.0, 6.0).unwrap();
    assert_eq!(report.annual_pairs.len(), 21);
    assert!(report.mismatch_trend_days_per_decade > 2.5);
    let (mean_wrap, conc) = circular_mean_day_of_year(&[(364.0, 1.0), (2.0, 1.0)]).unwrap();
    assert!(mean_wrap > 360.0 || mean_wrap < 5.0);
    assert!(conc > 0.99);
}

#[test]
fn regime_changepoint_mann_kendall_synchrony_and_beta_work() {
    let step_series = [1.0, 1.1, 0.9, 1.05, 1.0, 1.02, 4.2, 4.0, 4.3, 4.1, 4.25, 4.15];
    let cp = detect_regime_changepoint(&step_series).unwrap();
    assert_eq!(cp.pettitt_index, 5);
    assert!(cp.significant_at_alpha_05);
    assert!(cp.post_shift_mean > cp.pre_shift_mean + 2.5);

    let mk = mann_kendall_sen(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]).unwrap();
    assert!((mk.kendall_tau - 1.0).abs() < 1e-6);
    assert!((mk.sens_slope_per_step - 1.0).abs() < 1e-6);
    assert!(mk.two_sided_p_value < 0.01);

    // Opposite-phase oscillations demonstrate strong compensatory asynchrony
    let sync = compute_community_synchrony(&[
        TaxonTimeSeries {
            taxon_id: TaxonId("TL:A".into()),
            values: vec![10.0, 2.0, 10.0, 2.0, 10.0, 2.0],
        },
        TaxonTimeSeries {
            taxon_id: TaxonId("TL:B".into()),
            values: vec![2.0, 10.0, 2.0, 10.0, 2.0, 10.0],
        },
    ])
    .unwrap();
    assert!(sync.loreau_synchrony_phi < 0.05);
    assert!(lagged_cross_correlation(&[1.0, 2.0, 3.0, 4.0, 5.0], &[0.0, 1.0, 2.0, 3.0, 4.0], 1).unwrap() > 0.99);

    let a: BTreeSet<&str> = ["sp1", "sp2", "sp3"].into_iter().collect();
    let b: BTreeSet<&str> = ["sp1", "sp2", "sp4", "sp5"].into_iter().collect();
    let beta = partition_beta_diversity(&a, &b);
    assert_eq!(beta.shared_items, 2);
    assert!(beta.beta_sim_turnover > 0.0 && beta.beta_sne_nestedness >= 0.0);
}
