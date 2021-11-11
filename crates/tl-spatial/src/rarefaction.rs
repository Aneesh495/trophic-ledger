use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tl_types::taxonomy::TaxonId;
use tl_types::{LedgerError, LedgerResult};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RarefactionPoint {
    pub sample_size_m: usize,
    pub expected_species_s_m: f64,
    pub marginal_new_species_per_sample: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RarefactionCurveReport {
    pub total_individuals_n: usize,
    pub observed_species_s: usize,
    pub points: Vec<RarefactionPoint>,
}

/// Computes analytical Hurlbert / Mao-Tau individual-based rarefaction expectations `E[S(m)]`
/// using binomial survival probabilities `1 - C(N - n_i, m) / C(N, m)` in log-gamma arithmetic.
pub fn compute_individual_rarefaction_curve(
    taxon_counts: &BTreeMap<TaxonId, usize>,
    step_count: usize,
) -> LedgerResult<RarefactionCurveReport> {
    let counts: Vec<usize> = taxon_counts.values().copied().filter(|&c| c > 0).collect();
    let n: usize = counts.iter().sum();
    if n < 4 || counts.is_empty() {
        return Err(LedgerError::InvalidConfigValue {
            field: "rarefaction".into(),
            reason: "rarefaction requires at least 4 total individuals across >= 1 taxon".into(),
        });
    }

    // Prefix sum of log(k) for exact O(1) log-binomial coefficients log(C(a, b))
    let mut log_fact = vec![0.0_f64; n + 1];
    for k in 1..=n {
        log_fact[k] = log_fact[k - 1] + (k as f64).ln();
    }
    let log_comb = |a: usize, b: usize| -> f64 {
        if b > a {
            f64::NEG_INFINITY
        } else {
            log_fact[a] - log_fact[b] - log_fact[a - b]
        }
    };

    let steps = step_count.clamp(4, 24);
    let mut points = Vec::with_capacity(steps);
    let mut prev_s = 0.0;
    let mut prev_m = 0usize;

    for s_idx in 1..=steps {
        let m = ((n * s_idx) / steps).max(1);
        if m == prev_m && s_idx < steps {
            continue;
        }
        let log_denom = log_comb(n, m);
        let mut expected_s = 0.0;
        for &ni in &counts {
            if n - ni < m {
                expected_s += 1.0;
            } else {
                let p_miss = (log_comb(n - ni, m) - log_denom).exp().clamp(0.0, 1.0);
                expected_s += 1.0 - p_miss;
            }
        }
        let dm = (m - prev_m).max(1) as f64;
        let marginal = ((expected_s - prev_s) / dm).max(0.0);
        points.push(RarefactionPoint {
            sample_size_m: m,
            expected_species_s_m: expected_s,
            marginal_new_species_per_sample: marginal,
        });
        prev_s = expected_s;
        prev_m = m;
    }

    Ok(RarefactionCurveReport {
        total_individuals_n: n,
        observed_species_s: counts.len(),
        points,
    })
}
