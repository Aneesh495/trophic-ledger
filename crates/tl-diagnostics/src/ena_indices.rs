use crate::fluxweb::FluxWebEdge;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tl_types::taxonomy::TaxonId;

/// Ulanowicz (1986, 2009) Ecological Network Analysis (ENA) flow-organization metrics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UlanowiczEnaReport {
    pub total_system_throughput_tst: f64,
    /// Ascendency (`A`): scaled mutual information of trophic flows (`A = sum T_ij log(T_ij T.. / T_i. T_.j)`).
    pub ascendency_a: f64,
    /// Development capacity (`C`): upper bound on flow entropy (`C = -sum T_ij log(T_ij / T..)`).
    pub development_capacity_c: f64,
    /// Flow overhead (`Phi = C - A`): functional redundancy & perturbation reserve.
    pub overhead_phi: f64,
    /// Relative ascendency (`A / C`) balancing efficiency vs resilience (window of vitality ~0.35-0.45).
    pub relative_ascendency: f64,
    pub average_mutual_information_ami: f64,
    pub effective_trophic_links: f64,
    pub vitality_regime: String,
}

/// Computes Ulanowicz TST, Ascendency, Capacity, Overhead, and Robustness Window of Vitality
/// directly from resolved energy flows `T[resource -> consumer]`.
pub fn compute_ulanowicz_ena_indices(edges: &[FluxWebEdge]) -> UlanowiczEnaReport {
    let valid: Vec<&FluxWebEdge> = edges.iter().filter(|e| e.flux > 1e-12).collect();
    let tst: f64 = valid.iter().map(|e| e.flux).sum();
    if tst <= 1e-12 {
        return UlanowiczEnaReport {
            total_system_throughput_tst: 0.0,
            ascendency_a: 0.0,
            development_capacity_c: 0.0,
            overhead_phi: 0.0,
            relative_ascendency: 0.0,
            average_mutual_information_ami: 0.0,
            effective_trophic_links: 0.0,
            vitality_regime: "empty_flux_network".into(),
        };
    }

    // Flow convention i = resource donor -> j = consumer recipient
    let mut row_sum: BTreeMap<TaxonId, f64> = BTreeMap::new();
    let mut col_sum: BTreeMap<TaxonId, f64> = BTreeMap::new();
    for e in &valid {
        *row_sum.entry(e.resource_taxon_id.clone()).or_insert(0.0) += e.flux;
        *col_sum.entry(e.consumer_taxon_id.clone()).or_insert(0.0) += e.flux;
    }

    let mut cap = 0.0;
    let mut asc = 0.0;
    let mut link_entropy = 0.0;
    for e in &valid {
        let tij = e.flux;
        let ti = *row_sum.get(&e.resource_taxon_id).unwrap_or(&tij);
        let tj = *col_sum.get(&e.consumer_taxon_id).unwrap_or(&tij);
        let p_ij = tij / tst;
        cap -= tij * p_ij.ln();
        link_entropy -= p_ij * p_ij.ln();
        let ratio = (tij * tst) / (ti * tj).max(1e-15);
        if ratio > 0.0 {
            asc += tij * ratio.ln();
        }
    }

    let asc = asc.max(0.0);
    let cap = cap.max(asc);
    let overhead = (cap - asc).max(0.0);
    let rel_asc = if cap > 1e-12 { asc / cap } else { 0.0 };
    let ami = asc / tst;
    let vitality = if rel_asc < 0.25 {
        "under_organized_redundant"
    } else if rel_asc <= 0.55 {
        "window_of_vitality_balanced"
    } else {
        "brittle_hyper_efficient"
    }
    .to_string();

    UlanowiczEnaReport {
        total_system_throughput_tst: tst,
        ascendency_a: asc,
        development_capacity_c: cap,
        overhead_phi: overhead,
        relative_ascendency: rel_asc,
        average_mutual_information_ami: ami,
        effective_trophic_links: link_entropy.exp(),
        vitality_regime: vitality,
    }
}
