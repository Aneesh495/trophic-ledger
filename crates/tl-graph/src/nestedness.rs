use crate::web::FoodWeb;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Almeida-Neto et al. (2008) NODF nestedness metrics on bipartite/unipartite trophic incidence.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NestednessReport {
    pub web_label: String,
    pub consumer_rows: usize,
    pub resource_cols: usize,
    pub nodf_rows: f64,
    pub nodf_cols: f64,
    pub nodf_total: f64,
    pub connectance_incidence: f64,
}

/// Evaluates NODF (Nestedness metric based on Overlap and Decreasing Fill) in `[0, 100]`
/// over the consumer x resource trophic incidence matrix.
pub fn compute_nodf_nestedness(web: &FoodWeb) -> NestednessReport {
    let mut consumers: Vec<usize> = web
        .edges
        .iter()
        .map(|e| e.consumer_idx)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .take(80)
        .collect();
    let mut resources: Vec<usize> = web
        .edges
        .iter()
        .map(|e| e.resource_idx)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .take(80)
        .collect();

    let edge_set: BTreeSet<(usize, usize)> = web
        .edges
        .iter()
        .map(|e| (e.consumer_idx, e.resource_idx))
        .collect();

    let row_deg = |c: usize, res: &[usize]| -> usize {
        res.iter().filter(|&&r| edge_set.contains(&(c, r))).count()
    };
    let col_deg = |r: usize, cons: &[usize]| -> usize {
        cons.iter().filter(|&&c| edge_set.contains(&(c, r))).count()
    };

    let row_degs_init: std::collections::BTreeMap<usize, usize> =
        consumers.iter().map(|&c| (c, row_deg(c, &resources))).collect();
    let col_degs_init: std::collections::BTreeMap<usize, usize> =
        resources.iter().map(|&r| (r, col_deg(r, &consumers))).collect();

    consumers.sort_by(|a, b| row_degs_init[b].cmp(&row_degs_init[a]));
    resources.sort_by(|a, b| col_degs_init[b].cmp(&col_degs_init[a]));

    let r_n = consumers.len();
    let c_n = resources.len();
    if r_n < 2 || c_n < 2 {
        return NestednessReport {
            web_label: web.label.clone(),
            consumer_rows: r_n,
            resource_cols: c_n,
            nodf_rows: 0.0,
            nodf_cols: 0.0,
            nodf_total: 0.0,
            connectance_incidence: 0.0,
        };
    }

    let mut row_sum = 0.0;
    let mut row_pairs = 0usize;
    for i in 0..r_n {
        let di = row_degs_init[&consumers[i]];
        for j in (i + 1)..r_n {
            let dj = row_degs_init[&consumers[j]];
            row_pairs += 1;
            if di > dj && dj > 0 {
                let shared = resources
                    .iter()
                    .filter(|&&r| edge_set.contains(&(consumers[i], r)) && edge_set.contains(&(consumers[j], r)))
                    .count();
                row_sum += 100.0 * (shared as f64 / dj as f64);
            }
        }
    }

    let mut col_sum = 0.0;
    let mut col_pairs = 0usize;
    for i in 0..c_n {
        let di = col_degs_init[&resources[i]];
        for j in (i + 1)..c_n {
            let dj = col_degs_init[&resources[j]];
            col_pairs += 1;
            if di > dj && dj > 0 {
                let shared = consumers
                    .iter()
                    .filter(|&&c| edge_set.contains(&(c, resources[i])) && edge_set.contains(&(c, resources[j])))
                    .count();
                col_sum += 100.0 * (shared as f64 / dj as f64);
            }
        }
    }

    let nodf_rows = row_sum / row_pairs.max(1) as f64;
    let nodf_cols = col_sum / col_pairs.max(1) as f64;
    let nodf_total = (row_sum + col_sum) / (row_pairs + col_pairs).max(1) as f64;

    let filled = consumers
        .iter()
        .map(|c| row_degs_init[c])
        .sum::<usize>();

    NestednessReport {
        web_label: web.label.clone(),
        consumer_rows: r_n,
        resource_cols: c_n,
        nodf_rows,
        nodf_cols,
        nodf_total,
        connectance_incidence: filled as f64 / (r_n * c_n) as f64,
    }
}
