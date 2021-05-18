use crate::metrics::compute_web_metrics;
use crate::trophic_level::compute_trophic_levels;
use crate::web::FoodWeb;
use serde::{Deserialize, Serialize};
use tl_types::{LedgerError, LedgerResult};

/// Comparison report between the primary food-web engine and an independent
/// fixed-point / brute-force graph oracle (Gate G02).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphOracleReport {
    pub web_label: String,
    pub species_count: usize,
    pub link_count: usize,
    pub max_tl_abs_diff: f64,
    pub connectance_abs_diff: f64,
    pub isolated_count_match: bool,
    pub cycle_count_match: bool,
    pub passed: bool,
}

/// Independent graph oracle using fixed-point Jacobi power iteration (`TL_{k+1} = 1 + D * TL_k`)
/// and direct adjacency enumeration to verify `tl-graph` primary linear solvers.
pub fn verify_graph_against_oracle(web: &FoodWeb, tol: f64) -> LedgerResult<GraphOracleReport> {
    let n = web.species_count();
    let primary_tl = compute_trophic_levels(web)?;
    let primary_metrics = compute_web_metrics(web)?;

    // Independent fixed-point iteration with identical cycle-damping threshold if needed
    let oracle_tl = oracle_fixed_point_tl(&web.diet_matrix, 2500, 1e-11);
    let max_tl_abs_diff = primary_tl
        .iter()
        .zip(oracle_tl.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0_f64, f64::max);

    // Independent edge and isolated-node count directly from raw diet_matrix
    let mut raw_links = 0usize;
    let mut raw_isolated = 0usize;
    for i in 0..n {
        let mut has_incident = false;
        for j in 0..n {
            if web.diet_matrix[i][j] > 0.0 {
                raw_links += 1;
                has_incident = true;
            }
            if web.diet_matrix[j][i] > 0.0 {
                has_incident = true;
            }
        }
        if !has_incident {
            raw_isolated += 1;
        }
    }
    let oracle_conn = if n > 0 {
        (raw_links as f64) / ((n * n) as f64)
    } else {
        0.0
    };
    let connectance_abs_diff = (primary_metrics.directed_connectance - oracle_conn).abs();
    let isolated_count_match = primary_metrics.isolated_species_count == raw_isolated;

    // Independent Floyd-Warshall reachability check for directed cycles >= 2
    let mut reach = vec![vec![false; n]; n];
    for i in 0..n {
        for j in 0..n {
            if web.diet_matrix[i][j] > 0.0 {
                reach[i][j] = true;
            }
        }
    }
    for k in 0..n {
        for i in 0..n {
            if !reach[i][k] {
                continue;
            }
            for j in 0..n {
                if reach[k][j] {
                    reach[i][j] = true;
                }
            }
        }
    }
    let has_cycle_oracle = (0..n).any(|i| (0..n).any(|j| i != j && reach[i][j] && reach[j][i]));
    let has_cycle_primary = primary_metrics.motifs.non_trivial_sccs > 0;
    let cycle_count_match = has_cycle_oracle == has_cycle_primary;

    let passed = max_tl_abs_diff <= tol
        && connectance_abs_diff <= 1e-12
        && isolated_count_match
        && cycle_count_match;

    if !passed {
        return Err(LedgerError::VerificationMismatch {
            check: format!("graph_oracle:{}", web.label),
            reason: format!(
                "tl_diff={:.3e}, conn_diff={:.3e}, iso_ok={}, cycle_ok={}",
                max_tl_abs_diff, connectance_abs_diff, isolated_count_match, cycle_count_match
            ),
        });
    }

    Ok(GraphOracleReport {
        web_label: web.label.clone(),
        species_count: n,
        link_count: raw_links,
        max_tl_abs_diff,
        connectance_abs_diff,
        isolated_count_match,
        cycle_count_match,
        passed,
    })
}

fn oracle_fixed_point_tl(diet: &[Vec<f64>], max_iters: usize, eps: f64) -> Vec<f64> {
    let n = diet.len();
    if n == 0 {
        return Vec::new();
    }
    let mut tl = vec![1.0; n];
    // Try undamped first; if diverging (pure closed cycle without basal anchor), damp by 0.98
    let mut damped = false;
    for _ in 0..2 {
        tl.fill(1.0);
        let factor = if damped { 0.98 } else { 1.0 };
        let mut converged = false;
        for _ in 0..max_iters {
            let mut next = vec![1.0; n];
            let mut max_delta = 0.0_f64;
            for i in 0..n {
                let row_sum: f64 = diet[i].iter().sum();
                if row_sum > 0.0 {
                    let contrib: f64 = (0..n)
                        .map(|j| (diet[i][j] / row_sum) * tl[j])
                        .sum();
                    next[i] = 1.0 + factor * contrib;
                }
                max_delta = max_delta.max((next[i] - tl[i]).abs());
            }
            tl = next;
            if max_delta < eps {
                converged = true;
                break;
            }
        }
        if converged {
            return tl;
        }
        damped = true;
    }
    tl
}
