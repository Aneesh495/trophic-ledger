use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tl_graph::FoodWeb;
use tl_types::taxonomy::TaxonId;
use tl_types::{LedgerError, LedgerResult};

/// Standardized Levins and Shannon dietary niche breadth metrics for one consumer taxon.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaxonNicheBreadth {
    pub taxon_id: TaxonId,
    pub accepted_name: String,
    pub prey_count: usize,
    pub levins_b: f64,
    pub levins_standardized_ba: f64,
    pub shannon_diet_h: f64,
    pub specialization_role: String,
}

/// Pairwise dietary overlap between two consumer taxa across shared resources.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NicheOverlapPair {
    pub consumer_a: TaxonId,
    pub consumer_b: TaxonId,
    pub pianka_overlap: f64,
    pub schoener_overlap: f64,
    pub shared_prey_count: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NicheReport {
    pub web_label: String,
    pub consumer_count: usize,
    pub mean_standardized_breadth: f64,
    pub mean_pianka_overlap: f64,
    pub specialist_count: usize,
    pub generalist_count: usize,
    pub breadths: Vec<TaxonNicheBreadth>,
    pub top_overlaps: Vec<NicheOverlapPair>,
}

/// Computes Levins B, Hurlbert normalized B_A, Shannon H', Pianka O_{jk}, and Schoener D
/// from empirical or weighted feeding diet vectors across a `FoodWeb`.
pub fn compute_diet_niche_breadth_and_overlap(web: &FoodWeb) -> LedgerResult<NicheReport> {
    if web.nodes.is_empty() {
        return Err(LedgerError::InvalidConfigValue {
            field: "web".into(),
            reason: "niche breadth requires a non-empty FoodWeb".into(),
        });
    }

    let n = web.nodes.len();
    let mut diets: BTreeMap<usize, BTreeMap<usize, f64>> = BTreeMap::new();
    for e in &web.edges {
        if e.weight > 0.0 {
            *diets
                .entry(e.consumer_idx)
                .or_default()
                .entry(e.resource_idx)
                .or_insert(0.0) += e.weight;
        }
    }

    let mut norm_vecs: BTreeMap<usize, Vec<(usize, f64)>> = BTreeMap::new();
    let mut breadths = Vec::new();
    let mut spec_cnt = 0usize;
    let mut gen_cnt = 0usize;

    for (&c_idx, prey_map) in &diets {
        let tot: f64 = prey_map.values().sum();
        if tot <= 1e-12 {
            continue;
        }
        let mut vec_p = Vec::with_capacity(prey_map.len());
        let mut sum_p2 = 0.0;
        let mut shannon = 0.0;
        for (&r_idx, &w) in prey_map {
            let p = w / tot;
            vec_p.push((r_idx, p));
            sum_p2 += p.powi(2);
            if p > 1e-15 {
                shannon -= p * p.ln();
            }
        }
        let b = 1.0 / sum_p2.max(1e-12);
        let k = prey_map.len();
        let ba = if k > 1 {
            ((b - 1.0) / (n.max(2) as f64 - 1.0)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let role = if k <= 1 || ba < 0.08 {
            spec_cnt += 1;
            "dietary_specialist"
        } else if ba < 0.25 {
            "intermediate_forager"
        } else {
            gen_cnt += 1;
            "dietary_generalist"
        }
        .to_string();

        norm_vecs.insert(c_idx, vec_p);
        breadths.push(TaxonNicheBreadth {
            taxon_id: web.nodes[c_idx].taxon_id.clone(),
            accepted_name: web.nodes[c_idx].accepted_name.clone(),
            prey_count: k,
            levins_b: b,
            levins_standardized_ba: ba,
            shannon_diet_h: shannon,
            specialization_role: role,
        });
    }

    let c_indices: Vec<usize> = norm_vecs.keys().copied().collect();
    let mut overlaps = Vec::new();
    let mut overlap_sum = 0.0;
    let mut overlap_pairs = 0usize;

    let cap = c_indices.len().min(60);
    for a_pos in 0..cap {
        let ca = c_indices[a_pos];
        let map_a: BTreeMap<usize, f64> = norm_vecs[&ca].iter().copied().collect();
        let norm_a: f64 = map_a.values().map(|p| p * p).sum::<f64>().sqrt();
        for b_pos in (a_pos + 1)..cap {
            let cb = c_indices[b_pos];
            let map_b: BTreeMap<usize, f64> = norm_vecs[&cb].iter().copied().collect();
            let norm_b: f64 = map_b.values().map(|p| p * p).sum::<f64>().sqrt();

            let mut dot = 0.0;
            let mut abs_diff = 0.0;
            let mut shared = 0usize;
            for (&r, &pa) in &map_a {
                let pb = map_b.get(&r).copied().unwrap_or(0.0);
                if pb > 0.0 {
                    shared += 1;
                    dot += pa * pb;
                }
                abs_diff += (pa - pb).abs();
            }
            for (&r, &pb) in &map_b {
                if !map_a.contains_key(&r) {
                    abs_diff += pb;
                }
            }
            let pianka = if norm_a > 1e-12 && norm_b > 1e-12 {
                (dot / (norm_a * norm_b)).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let schoener = (1.0 - 0.5 * abs_diff).clamp(0.0, 1.0);
            overlap_sum += pianka;
            overlap_pairs += 1;
            if shared > 0 {
                overlaps.push(NicheOverlapPair {
                    consumer_a: web.nodes[ca].taxon_id.clone(),
                    consumer_b: web.nodes[cb].taxon_id.clone(),
                    pianka_overlap: pianka,
                    schoener_overlap: schoener,
                    shared_prey_count: shared,
                });
            }
        }
    }

    breadths.sort_by(|a, b| b.levins_standardized_ba.total_cmp(&a.levins_standardized_ba));
    overlaps.sort_by(|a, b| b.pianka_overlap.total_cmp(&a.pianka_overlap));
    let mean_ba = if breadths.is_empty() {
        0.0
    } else {
        breadths.iter().map(|b| b.levins_standardized_ba).sum::<f64>() / breadths.len() as f64
    };
    let mean_ol = if overlap_pairs > 0 {
        overlap_sum / overlap_pairs as f64
    } else {
        0.0
    };

    Ok(NicheReport {
        web_label: web.label.clone(),
        consumer_count: breadths.len(),
        mean_standardized_breadth: mean_ba,
        mean_pianka_overlap: mean_ol,
        specialist_count: spec_cnt,
        generalist_count: gen_cnt,
        breadths,
        top_overlaps: overlaps.into_iter().take(40).collect(),
    })
}
