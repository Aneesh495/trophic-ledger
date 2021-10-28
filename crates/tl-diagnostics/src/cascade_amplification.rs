use crate::fluxweb::FluxWebEdge;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use tl_types::taxonomy::TaxonId;

/// Libralato et al. (2006) trophic impact & keystoneness summary per taxon.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaxonKeystoneness {
    pub taxon_id: TaxonId,
    pub biomass_proportion: f64,
    pub total_interaction_effect: f64,
    pub libralato_keystoneness: f64,
    pub top_down_cascade_share: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CascadeAmplificationReport {
    pub species_count: usize,
    pub mean_cascade_magnification: f64,
    pub top_keystone_taxa: Vec<TaxonKeystoneness>,
}

/// Evaluates mixed trophic impacts (MTI = (I - Q)^-1 - I style iterative propagation) and
/// computes Libralato keystoneness rank order across energetic food webs.
pub fn compute_keystoneness_and_cascades(
    taxa_biomass: &BTreeMap<TaxonId, f64>,
    edges: &[FluxWebEdge],
) -> CascadeAmplificationReport {
    let mut nodes_set: BTreeSet<TaxonId> = taxa_biomass.keys().cloned().collect();
    for e in edges {
        nodes_set.insert(e.consumer_taxon_id.clone());
        nodes_set.insert(e.resource_taxon_id.clone());
    }
    let nodes: Vec<TaxonId> = nodes_set.into_iter().collect();
    let n = nodes.len();
    if n == 0 {
        return CascadeAmplificationReport {
            species_count: 0,
            mean_cascade_magnification: 0.0,
            top_keystone_taxa: Vec::new(),
        };
    }

    let idx: BTreeMap<TaxonId, usize> = nodes
        .iter()
        .enumerate()
        .map(|(i, tid)| (tid.clone(), i))
        .collect();
    let total_bio: f64 = nodes
        .iter()
        .map(|tid| taxa_biomass.get(tid).copied().unwrap_or(1.0).max(1e-6))
        .sum();

    // Direct impact matrix q[i][j]: positive effect of prey i on predator j, negative effect of predator j on prey i
    let mut in_flux = vec![0.0; n];
    let mut out_flux = vec![0.0; n];
    for e in edges {
        if let (Some(&c), Some(&r)) = (idx.get(&e.consumer_taxon_id), idx.get(&e.resource_taxon_id)) {
            in_flux[c] += e.flux;
            out_flux[r] += e.flux;
        }
    }

    let mut q = vec![vec![0.0_f64; n]; n];
    for e in edges {
        if let (Some(&c), Some(&r)) = (idx.get(&e.consumer_taxon_id), idx.get(&e.resource_taxon_id)) {
            let dc = if in_flux[c] > 1e-12 { e.flux / in_flux[c] } else { 0.0 };
            let fp = if out_flux[r] > 1e-12 { e.flux / out_flux[r] } else { 0.0 };
            // Prey -> predator bottom-up (+), predator -> prey top-down (-)
            q[r][c] += dc * 0.55;
            q[c][r] -= fp * 0.70;
        }
    }

    // Truncated Neumann series MTI = sum_{k=1..=6} Q^k (guaranteed bounded convergence with 0.55/0.70 factors)
    let mut mti = vec![vec![0.0_f64; n]; n];
    let mut power = q.clone();
    for _step in 0..6 {
        for i in 0..n {
            for j in 0..n {
                mti[i][j] += power[i][j];
            }
        }
        let mut next = vec![vec![0.0_f64; n]; n];
        for i in 0..n {
            for k in 0..n {
                if power[i][k].abs() < 1e-9 {
                    continue;
                }
                for j in 0..n {
                    next[i][j] += power[i][k] * q[k][j];
                }
            }
        }
        power = next;
    }

    let mut rows = Vec::with_capacity(n);
    let mut sum_abs_cascade = 0.0;
    for (i, tid) in nodes.iter().enumerate() {
        let mut epsilon = 0.0;
        let mut neg_impact = 0.0;
        for j in 0..n {
            if i != j {
                epsilon += mti[i][j].powi(2);
                if mti[i][j] < 0.0 {
                    neg_impact += mti[i][j].abs();
                }
            }
        }
        let total_eff = epsilon.sqrt();
        let p_i = taxa_biomass.get(tid).copied().unwrap_or(1.0).max(1e-6) / total_bio.max(1e-6);
        let ks = (total_eff * (1.0 - p_i)).max(1e-9).log10();
        let abs_sum: f64 = (0..n).filter(|&j| i != j).map(|j| mti[i][j].abs()).sum();
        sum_abs_cascade += abs_sum;

        rows.push(TaxonKeystoneness {
            taxon_id: tid.clone(),
            biomass_proportion: p_i,
            total_interaction_effect: total_eff,
            libralato_keystoneness: ks,
            top_down_cascade_share: if abs_sum > 1e-12 { neg_impact / abs_sum } else { 0.0 },
        });
    }

    rows.sort_by(|a, b| b.libralato_keystoneness.total_cmp(&a.libralato_keystoneness));
    CascadeAmplificationReport {
        species_count: n,
        mean_cascade_magnification: sum_abs_cascade / n as f64,
        top_keystone_taxa: rows,
    }
}
