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
    // The established analysis caps each selected side at 80 active IDs.
    // A u128 mask stores every selected incidence exactly; duplicates collapse
    // as they did in the original ordered edge set.
    let consumers: Vec<usize> = web.edges.iter().map(|e| e.consumer_idx)
        .collect::<BTreeSet<_>>().into_iter().take(80).collect();
    let resources: Vec<usize> = web.edges.iter().map(|e| e.resource_idx)
        .collect::<BTreeSet<_>>().into_iter().take(80).collect();
    let r_n = consumers.len();
    let c_n = resources.len();
    if r_n < 2 || c_n < 2 {
        return NestednessReport {
            web_label: web.label.clone(), consumer_rows: r_n, resource_cols: c_n,
            nodf_rows: 0.0, nodf_cols: 0.0, nodf_total: 0.0, connectance_incidence: 0.0,
        };
    }

    let mut rows = vec![0u128; r_n];
    let mut cols = vec![0u128; c_n];
    for edge in &web.edges {
        if let (Ok(i), Ok(j)) = (consumers.binary_search(&edge.consumer_idx),
                                resources.binary_search(&edge.resource_idx)) {
            rows[i] |= 1u128 << j;
            cols[j] |= 1u128 << i;
        }
    }
    let filled: u32 = rows.iter().map(|mask| mask.count_ones()).sum();
    let (row_sum, row_pairs) = overlap_sum(&mut rows);
    let (col_sum, col_pairs) = overlap_sum(&mut cols);
    NestednessReport {
        web_label: web.label.clone(),
        consumer_rows: r_n,
        resource_cols: c_n,
        nodf_rows: row_sum / row_pairs.max(1) as f64,
        nodf_cols: col_sum / col_pairs.max(1) as f64,
        nodf_total: (row_sum + col_sum) / (row_pairs + col_pairs).max(1) as f64,
        connectance_incidence: filled as f64 / (r_n * c_n) as f64,
    }
}

fn overlap_sum(masks: &mut [u128]) -> (f64, usize) {
    // Stable descending degree order preserves the old floating summation
    // even for tied degrees (initial order is increasing vertex ID).
    masks.sort_by_key(|mask| std::cmp::Reverse(mask.count_ones()));
    let degrees: Vec<u32> = masks.iter().map(|mask| mask.count_ones()).collect();
    let mut sum = 0.0;
    let mut pairs = 0usize;
    for i in 0..masks.len() {
        for j in (i + 1)..masks.len() {
            pairs += 1;
            if degrees[i] > degrees[j] && degrees[j] > 0 {
                let shared = (masks[i] & masks[j]).count_ones();
                sum += 100.0 * (shared as f64 / degrees[j] as f64);
            }
        }
    }
    (sum, pairs)
}

#[cfg(test)]
mod exact_overlap_tests {
    use super::*;
    use std::hint::black_box;
    use std::time::Instant;

    // Independent literal previous routine retained only as a test oracle.
fn literal_nodf(web: &FoodWeb) -> NestednessReport {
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

    fn generated(size: usize, seed: usize) -> FoodWeb {
        let names: Vec<String> = (0..size).map(|i| format!("synthetic-{i}")).collect();
        let labels: Vec<&str> = names.iter().map(String::as_str).collect();
        let mut raw = Vec::new();
        for i in 0..size {
            for j in 0..size {
                if (i * 11 + j * 7 + seed * 3) % 37 < (i + seed) % 31 + 1 {
                    raw.push((i, j, 1.0, 0.1));
                    if (i + j + seed) % 19 == 0 {
                        raw.push((i, j, 2.0, 0.1));
                    }
                }
            }
        }
        if seed % 2 == 0 { raw.reverse(); }
        FoodWeb::from_raw_edges("abstract incidence", &labels, &raw)
    }

    #[test]
    fn bitset_nestedness_exact_overlap_and_native_measurement() {
        let mut checked = 0;
        for size in [0, 1, 2, 5, 13, 31, 85, 90] {
            for seed in 0..12 {
                let web = generated(size, seed);
                assert_eq!(compute_nodf_nestedness(&web), literal_nodf(&web));
                checked += 1;
            }
        }
        assert_eq!(checked, 96);

        let labels = ["a", "b", "c"];
        let tied = FoodWeb::from_raw_edges("tied degrees", &labels,
            &[(0, 1, 1.0, 0.1), (1, 2, 1.0, 0.1), (2, 0, 1.0, 0.1)]);
        let tied_report = compute_nodf_nestedness(&tied);
        assert_eq!(tied_report, literal_nodf(&tied));
        assert_eq!(tied_report.nodf_total, 0.0);

        let web = generated(90, 3);
        let expected = literal_nodf(&web);
        let mut old = Vec::new();
        let mut new = Vec::new();
        let measure_old = || {
            let begin = Instant::now();
            let value = literal_nodf(black_box(&web));
            let ns = begin.elapsed().as_nanos();
            assert_eq!(value, expected);
            ns
        };
        let measure_new = || {
            let begin = Instant::now();
            let value = compute_nodf_nestedness(black_box(&web));
            let ns = begin.elapsed().as_nanos();
            assert_eq!(value, expected);
            ns
        };
        for trial in 0..5 {
            if trial % 2 == 0 {
                old.push(measure_old());
                new.push(measure_new());
            } else {
                new.push(measure_new());
                old.push(measure_old());
            }
        }
        old.sort_unstable();
        new.sort_unstable();
        println!("NODF native exact: {checked} abstract incidence webs plus tied-degree control; median ns {} -> {}", old[2], new[2]);
    }
}
