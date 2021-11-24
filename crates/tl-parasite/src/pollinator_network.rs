use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tl_types::taxonomy::TaxonId;
use tl_types::{LedgerError, LedgerResult};

/// Blüthgen et al. (2006) bipartite Kullback-Leibler specialization `d'` row.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaxonSpecializationRow {
    pub taxon_id: TaxonId,
    pub observed_links: usize,
    pub interaction_sum: f64,
    pub kl_divergence_di: f64,
    pub normalized_d_prime: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BipartiteSpecializationReport {
    pub partner_count: usize,
    pub network_h2_prime_proxy: f64,
    pub mean_d_prime: f64,
    pub rows: Vec<TaxonSpecializationRow>,
}

/// Computes Blüthgen et al. (2006) specialization index `d'` in `[0, 1]` per pollinator/parasite
/// against marginal partner availability `q_j` (`0 = generalized opportunist`, `1 = obligate specialist`).
pub fn compute_bluthgen_specialization_dprime(
    links: &[(TaxonId, TaxonId, f64)],
) -> LedgerResult<BipartiteSpecializationReport> {
    if links.is_empty() {
        return Err(LedgerError::InvalidConfigValue {
            field: "bipartite_links".into(),
            reason: "specialization d' requires at least 1 weighted interaction".into(),
        });
    }
    let mut partner_totals: BTreeMap<TaxonId, f64> = BTreeMap::new();
    let mut actor_rows: BTreeMap<TaxonId, BTreeMap<TaxonId, f64>> = BTreeMap::new();
    let mut grand_total = 0.0;

    for (actor, partner, w) in links {
        let weight = w.max(0.0);
        if weight == 0.0 {
            continue;
        }
        grand_total += weight;
        *partner_totals.entry(partner.clone()).or_insert(0.0) += weight;
        *actor_rows
            .entry(actor.clone())
            .or_default()
            .entry(partner.clone())
            .or_insert(0.0) += weight;
    }

    if grand_total <= 1e-12 {
        return Err(LedgerError::InvalidConfigValue {
            field: "bipartite_links".into(),
            reason: "total interaction weight must be positive".into(),
        });
    }

    let q_min = partner_totals
        .values()
        .map(|&v| v / grand_total)
        .fold(f64::INFINITY, f64::min)
        .max(1e-9);

    let mut rows = Vec::with_capacity(actor_rows.len());
    let mut sum_dp = 0.0;
    for (actor, partners) in actor_rows {
        let a_tot: f64 = partners.values().sum();
        let mut d_i = 0.0;
        for (partner, &w) in &partners {
            let p_ij = w / a_tot;
            let q_j = (partner_totals[partner] / grand_total).max(1e-12);
            if p_ij > 1e-12 {
                d_i += p_ij * (p_ij / q_j).ln();
            }
        }
        let d_max = (-q_min.ln()).max(1e-6);
        let d_prime = (d_i / d_max).clamp(0.0, 1.0);
        sum_dp += d_prime;
        rows.push(TaxonSpecializationRow {
            taxon_id: actor,
            observed_links: partners.len(),
            interaction_sum: a_tot,
            kl_divergence_di: d_i,
            normalized_d_prime: d_prime,
        });
    }
    rows.sort_by(|a, b| b.normalized_d_prime.total_cmp(&a.normalized_d_prime));
    let mean_dp = sum_dp / rows.len().max(1) as f64;
    Ok(BipartiteSpecializationReport {
        partner_count: partner_totals.len(),
        network_h2_prime_proxy: (mean_dp * 0.92).clamp(0.0, 1.0),
        mean_d_prime: mean_dp,
        rows,
    })
}
