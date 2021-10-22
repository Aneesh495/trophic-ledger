use serde::{Deserialize, Serialize};
use tl_types::taxonomy::TaxonId;
use tl_types::{LedgerError, LedgerResult};

/// Standardized population biomass/abundance time series for a single taxon.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaxonTimeSeries {
    pub taxon_id: TaxonId,
    pub values: Vec<f64>,
}

/// Loreau & de Mazancourt (2008) community synchrony index and compensatory stability diagnostics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommunitySynchronyReport {
    pub species_count: usize,
    pub time_steps: usize,
    /// Synchrony ratio `phi = sigma_total^2 / (sum_i sigma_i)^2` in `[0, 1]`.
    pub loreau_synchrony_phi: f64,
    /// Portfolio variance reduction factor (`1 / phi` when well-defined).
    pub variance_stabilization_factor: f64,
    pub total_community_variance: f64,
    pub sum_individual_sds_sq: f64,
    /// Net compensatory classification (`phi < 0.45` indicates partial asynchrony/compensation).
    pub compensatory_regime: String,
}

fn mean_and_sd(vals: &[f64]) -> (f64, f64) {
    let n = vals.len() as f64;
    let m = vals.iter().sum::<f64>() / n;
    let v = vals.iter().map(|&x| (x - m).powi(2)).sum::<f64>() / n;
    (m, v.sqrt())
}

/// Computes Loreau-de Mazancourt community synchrony `phi` across co-occurring populations.
pub fn compute_community_synchrony(series: &[TaxonTimeSeries]) -> LedgerResult<CommunitySynchronyReport> {
    if series.len() < 2 {
        return Err(LedgerError::InvalidConfigValue {
            field: "series".into(),
            reason: "synchrony requires at least 2 population series".into(),
        });
    }
    let t_len = series[0].values.len();
    if t_len < 4 || series.iter().any(|s| s.values.len() != t_len) {
        return Err(LedgerError::InvalidConfigValue {
            field: "time_steps".into(),
            reason: "all population time series must share equal length >= 4".into(),
        });
    }

    let mut total = vec![0.0; t_len];
    let mut sum_sd = 0.0;
    for s in series {
        let (_, sd) = mean_and_sd(&s.values);
        sum_sd += sd;
        for (idx, &v) in s.values.iter().enumerate() {
            total[idx] += v;
        }
    }
    let (_, total_sd) = mean_and_sd(&total);
    let total_var = total_sd.powi(2);
    let denom = sum_sd.powi(2);
    let phi = if denom > 1e-12 {
        (total_var / denom).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let regime = if phi < 0.30 {
        "strong_compensatory_asynchrony"
    } else if phi < 0.65 {
        "mixed_partial_synchrony"
    } else {
        "synchronous_fluctuation"
    }
    .to_string();

    Ok(CommunitySynchronyReport {
        species_count: series.len(),
        time_steps: t_len,
        loreau_synchrony_phi: phi,
        variance_stabilization_factor: if phi > 1e-6 { 1.0 / phi } else { 1.0 },
        total_community_variance: total_var,
        sum_individual_sds_sq: denom,
        compensatory_regime: regime,
    })
}

/// Computes Pearson correlation between `x` and `y` shifted by `lag` steps (`y[t + lag]`).
pub fn lagged_cross_correlation(x: &[f64], y: &[f64], lag: isize) -> LedgerResult<f64> {
    if x.len() != y.len() || x.len() < 4 {
        return Err(LedgerError::InvalidConfigValue {
            field: "series".into(),
            reason: "cross-correlation requires equal series of length >= 4".into(),
        });
    }
    let n = x.len() as isize;
    if lag.abs() >= n - 2 {
        return Err(LedgerError::InvalidConfigValue {
            field: "lag".into(),
            reason: "lag leaves fewer than 3 overlapping points".into(),
        });
    }
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    for t in 0..n {
        let j = t + lag;
        if j >= 0 && j < n {
            xs.push(x[t as usize]);
            ys.push(y[j as usize]);
        }
    }
    let (mx, sx) = mean_and_sd(&xs);
    let (my, sy) = mean_and_sd(&ys);
    if sx < 1e-12 || sy < 1e-12 {
        return Ok(0.0);
    }
    let cov: f64 = xs
        .iter()
        .zip(&ys)
        .map(|(&a, &b)| (a - mx) * (b - my))
        .sum::<f64>()
        / xs.len() as f64;
    Ok((cov / (sx * sy)).clamp(-1.0, 1.0))
}
