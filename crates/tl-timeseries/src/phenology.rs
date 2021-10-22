use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use tl_types::taxonomy::TaxonId;
use tl_types::{LedgerError, LedgerResult};

/// Seasonal phenology timing observation in day-of-year (`1..=366`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PhenologyObservation {
    pub taxon_id: TaxonId,
    pub year: i32,
    pub day_of_year: f64,
    pub abundance_weight: f64,
    pub spring_temp_anomaly_c: Option<f64>,
}

/// Annual consumer-resource phenological mismatch record and decade trend summary.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnnualPhenologyPair {
    pub year: i32,
    pub consumer_mean_doy: f64,
    pub resource_mean_doy: f64,
    pub mismatch_days: f64,
    pub gaussian_overlap: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PhenologyMismatchReport {
    pub consumer_taxon_id: TaxonId,
    pub resource_taxon_id: TaxonId,
    pub annual_pairs: Vec<AnnualPhenologyPair>,
    pub consumer_shift_days_per_decade: f64,
    pub resource_shift_days_per_decade: f64,
    pub mismatch_trend_days_per_decade: f64,
    pub mean_abs_mismatch_days: f64,
}

/// Computes weighted circular mean day-of-year and resultant concentration `R in [0, 1]`.
pub fn circular_mean_day_of_year(doys_and_weights: &[(f64, f64)]) -> LedgerResult<(f64, f64)> {
    if doys_and_weights.is_empty() {
        return Err(LedgerError::InvalidConfigValue {
            field: "phenology".into(),
            reason: "cannot compute circular mean of empty series".into(),
        });
    }
    let mut sum_sin = 0.0;
    let mut sum_cos = 0.0;
    let mut w_tot = 0.0;
    for &(doy, w) in doys_and_weights {
        let weight = w.max(0.0);
        if weight == 0.0 {
            continue;
        }
        let theta = 2.0 * PI * (doy - 1.0) / 365.25;
        sum_sin += weight * theta.sin();
        sum_cos += weight * theta.cos();
        w_tot += weight;
    }
    if w_tot <= 1e-12 {
        return Err(LedgerError::InvalidConfigValue {
            field: "weights".into(),
            reason: "total observation weight must be positive".into(),
        });
    }
    let r = (sum_sin.powi(2) + sum_cos.powi(2)).sqrt() / w_tot;
    let mut angle = sum_sin.atan2(sum_cos);
    if angle < 0.0 {
        angle += 2.0 * PI;
    }
    let mean_doy = 1.0 + angle * 365.25 / (2.0 * PI);
    Ok((mean_doy, r.clamp(0.0, 1.0)))
}

fn ordinary_least_squares_slope(xs: &[f64], ys: &[f64]) -> f64 {
    if xs.len() < 2 {
        return 0.0;
    }
    let n = xs.len() as f64;
    let mx = xs.iter().sum::<f64>() / n;
    let my = ys.iter().sum::<f64>() / n;
    let num: f64 = xs.iter().zip(ys).map(|(x, y)| (x - mx) * (y - my)).sum();
    let den: f64 = xs.iter().map(|x| (x - mx).powi(2)).sum();
    if den.abs() < 1e-12 {
        0.0
    } else {
        num / den
    }
}

/// Evaluates consumer vs resource phenological overlap and shifts across years.
pub fn compute_phenological_mismatch(
    consumer_taxon_id: TaxonId,
    resource_taxon_id: TaxonId,
    observations: &[PhenologyObservation],
    consumer_window_sd_days: f64,
    resource_window_sd_days: f64,
) -> LedgerResult<PhenologyMismatchReport> {
    let mut by_year_con: BTreeMap<i32, Vec<(f64, f64)>> = BTreeMap::new();
    let mut by_year_res: BTreeMap<i32, Vec<(f64, f64)>> = BTreeMap::new();

    for obs in observations {
        if obs.taxon_id == consumer_taxon_id {
            by_year_con
                .entry(obs.year)
                .or_default()
                .push((obs.day_of_year, obs.abundance_weight));
        } else if obs.taxon_id == resource_taxon_id {
            by_year_res
                .entry(obs.year)
                .or_default()
                .push((obs.day_of_year, obs.abundance_weight));
        }
    }

    let mut annual_pairs = Vec::new();
    let sc = consumer_window_sd_days.max(1.0);
    let sr = resource_window_sd_days.max(1.0);

    for (&year, con_pts) in &by_year_con {
        let Some(res_pts) = by_year_res.get(&year) else {
            continue;
        };
        let (con_mean, _) = circular_mean_day_of_year(con_pts)?;
        let (res_mean, _) = circular_mean_day_of_year(res_pts)?;
        // Wrap difference into [-182.6, 182.6] days across year boundaries.
        let mut diff = con_mean - res_mean;
        if diff > 182.625 {
            diff -= 365.25;
        } else if diff < -182.625 {
            diff += 365.25;
        }
        // Analytical Weitzman / Pianka Gaussian overlap index.
        let overlap = ((2.0 * sc * sr) / (sc.powi(2) + sr.powi(2))).sqrt()
            * (-diff.powi(2) / (2.0 * (sc.powi(2) + sr.powi(2)))).exp();

        annual_pairs.push(AnnualPhenologyPair {
            year,
            consumer_mean_doy: con_mean,
            resource_mean_doy: res_mean,
            mismatch_days: diff,
            gaussian_overlap: overlap.clamp(0.0, 1.0),
        });
    }

    if annual_pairs.is_empty() {
        return Err(LedgerError::InvalidConfigValue {
            field: "observations".into(),
            reason: "no overlapping years found for consumer and resource phenology".into(),
        });
    }

    let years: Vec<f64> = annual_pairs.iter().map(|p| p.year as f64).collect();
    let con_doys: Vec<f64> = annual_pairs.iter().map(|p| p.consumer_mean_doy).collect();
    let res_doys: Vec<f64> = annual_pairs.iter().map(|p| p.resource_mean_doy).collect();
    let diffs: Vec<f64> = annual_pairs.iter().map(|p| p.mismatch_days).collect();

    let con_slope = ordinary_least_squares_slope(&years, &con_doys) * 10.0;
    let res_slope = ordinary_least_squares_slope(&years, &res_doys) * 10.0;
    let mismatch_slope = ordinary_least_squares_slope(&years, &diffs) * 10.0;
    let mean_abs = diffs.iter().map(|d| d.abs()).sum::<f64>() / diffs.len() as f64;

    Ok(PhenologyMismatchReport {
        consumer_taxon_id,
        resource_taxon_id,
        annual_pairs,
        consumer_shift_days_per_decade: con_slope,
        resource_shift_days_per_decade: res_slope,
        mismatch_trend_days_per_decade: mismatch_slope,
        mean_abs_mismatch_days: mean_abs,
    })
}
