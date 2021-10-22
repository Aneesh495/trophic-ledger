use serde::{Deserialize, Serialize};
use tl_types::{LedgerError, LedgerResult};

/// Output of non-parametric Pettitt and CUSUM regime-shift detection on ecological indices.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChangepointResult {
    pub sample_count: usize,
    pub pettitt_index: usize,
    pub pettitt_k_statistic: f64,
    pub pettitt_p_value: f64,
    pub cusum_peak_index: usize,
    pub cusum_range: f64,
    pub pre_shift_mean: f64,
    pub post_shift_mean: f64,
    pub significant_at_alpha_05: bool,
}

/// Mann-Kendall monotonic trend test with Sen's non-parametric median slope.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MannKendallResult {
    pub n: usize,
    pub s_statistic: i64,
    pub kendall_tau: f64,
    pub z_score: f64,
    pub two_sided_p_value: f64,
    pub sens_slope_per_step: f64,
}

/// Complementary error function approximation for standard normal two-sided p-value.
fn norm_two_sided_p(z_abs: f64) -> f64 {
    let t = 1.0 / (1.0 + 0.2316419 * z_abs);
    let poly = t
        * (0.319381530
            + t * (-0.356563782 + t * (1.781477937 + t * (-1.821255978 + t * 1.330274429))));
    let pdf = (-0.5 * z_abs * z_abs).exp() / (2.0 * std::f64::consts::PI).sqrt();
    let tail = (pdf * poly).clamp(0.0, 0.5);
    (2.0 * tail).clamp(0.0, 1.0)
}

/// Runs Pettitt (1979) rank-based changepoint test alongside CUSUM deviation diagnostics.
pub fn detect_regime_changepoint(series: &[f64]) -> LedgerResult<ChangepointResult> {
    let n = series.len();
    if n < 6 {
        return Err(LedgerError::InvalidConfigValue {
            field: "series".into(),
            reason: "changepoint detection requires at least 6 time points".into(),
        });
    }
    if series.iter().any(|v| !v.is_finite()) {
        return Err(LedgerError::InvalidConfigValue {
            field: "series".into(),
            reason: "series contains NaN or infinity".into(),
        });
    }

    let mean = series.iter().sum::<f64>() / n as f64;
    let mut cusum = Vec::with_capacity(n);
    let mut acc = 0.0;
    for &x in series {
        acc += x - mean;
        cusum.push(acc);
    }
    let min_c = cusum.iter().copied().fold(f64::INFINITY, f64::min);
    let max_c = cusum.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let mut cusum_peak_idx = 0usize;
    let mut peak_abs = -1.0;
    for (idx, &c) in cusum.iter().enumerate() {
        if c.abs() > peak_abs {
            peak_abs = c.abs();
            cusum_peak_idx = idx;
        }
    }

    // Pettitt U_{t, T} statistic via pairwise sign counts.
    let mut best_k = 0.0_f64;
    let mut best_idx = 1usize;
    for t in 1..(n - 1) {
        let mut u_t: f64 = 0.0;
        for &xi in &series[..=t] {
            for &xj in &series[(t + 1)..] {
                if xi > xj {
                    u_t += 1.0;
                } else if xi < xj {
                    u_t -= 1.0;
                }
            }
        }
        if u_t.abs() > best_k {
            best_k = u_t.abs();
            best_idx = t;
        }
    }

    let nf = n as f64;
    let p_val = (2.0 * (-6.0 * best_k.powi(2) / (nf.powi(3) + nf.powi(2))).exp()).clamp(0.0, 1.0);
    let pre_mean = series[..=best_idx].iter().sum::<f64>() / (best_idx + 1) as f64;
    let post_mean = series[(best_idx + 1)..].iter().sum::<f64>() / (n - best_idx - 1) as f64;

    Ok(ChangepointResult {
        sample_count: n,
        pettitt_index: best_idx,
        pettitt_k_statistic: best_k,
        pettitt_p_value: p_val,
        cusum_peak_index: cusum_peak_idx,
        cusum_range: max_c - min_c,
        pre_shift_mean: pre_mean,
        post_shift_mean: post_mean,
        significant_at_alpha_05: p_val < 0.05,
    })
}

/// Evaluates Mann-Kendall monotonic trend test and Sen's median slope.
pub fn mann_kendall_sen(series: &[f64]) -> LedgerResult<MannKendallResult> {
    let n = series.len();
    if n < 4 {
        return Err(LedgerError::InvalidConfigValue {
            field: "series".into(),
            reason: "Mann-Kendall requires at least 4 observations".into(),
        });
    }
    let mut s: i64 = 0;
    let mut slopes = Vec::with_capacity(n * (n - 1) / 2);

    for i in 0..(n - 1) {
        for j in (i + 1)..n {
            let diff = series[j] - series[i];
            if diff > 1e-12 {
                s += 1;
            } else if diff < -1e-12 {
                s -= 1;
            }
            slopes.push(diff / ((j - i) as f64));
        }
    }

    slopes.sort_by(|a, b| a.total_cmp(b));
    let mid = slopes.len() / 2;
    let sens = if slopes.len() % 2 == 1 {
        slopes[mid]
    } else {
        0.5 * (slopes[mid - 1] + slopes[mid])
    };

    let nf = n as f64;
    let var_s = (nf * (nf - 1.0) * (2.0 * nf + 5.0)) / 18.0;
    let z = if s > 0 {
        (s as f64 - 1.0) / var_s.sqrt()
    } else if s < 0 {
        (s as f64 + 1.0) / var_s.sqrt()
    } else {
        0.0
    };

    Ok(MannKendallResult {
        n,
        s_statistic: s,
        kendall_tau: s as f64 / (0.5 * nf * (nf - 1.0)),
        z_score: z,
        two_sided_p_value: norm_two_sided_p(z.abs()),
        sens_slope_per_step: sens,
    })
}
