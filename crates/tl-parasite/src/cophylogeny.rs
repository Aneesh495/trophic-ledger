use serde::{Deserialize, Serialize};
use tl_types::taxonomy::TaxonNode;
use tl_types::{LedgerError, LedgerResult};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CophylogenyCongruenceReport {
    pub pair_count: usize,
    pub observed_pearson_congruence: f64,
    pub host_switching_divergence: f64,
    pub cospeciation_regime: String,
}

/// Evaluates taxonomic lineage-depth distance congruence between interacting consumers/parasites
/// and hosts (`r_cophylo`) as a proxy for cospeciation vs ecologically labile host-switching.
pub fn evaluate_cophylogenetic_congruence(
    pairs: &[(&TaxonNode, &TaxonNode)],
) -> LedgerResult<CophylogenyCongruenceReport> {
    if pairs.len() < 4 {
        return Err(LedgerError::InvalidConfigValue {
            field: "pairs".into(),
            reason: "cophylogenetic congruence requires at least 4 host-associate pairs".into(),
        });
    }

    let mut d_host = Vec::new();
    let mut d_para = Vec::new();
    let cap = pairs.len().min(40);
    for i in 0..cap {
        for j in (i + 1)..cap {
            let (p1, h1) = pairs[i];
            let (p2, h2) = pairs[j];
            let pd = lineage_dist(p1, p2);
            let hd = lineage_dist(h1, h2);
            d_para.push(pd);
            d_host.push(hd);
        }
    }

    let m = d_host.len() as f64;
    let mx = d_host.iter().sum::<f64>() / m;
    let my = d_para.iter().sum::<f64>() / m;
    let sxx: f64 = d_host.iter().map(|x| (x - mx).powi(2)).sum();
    let syy: f64 = d_para.iter().map(|y| (y - my).powi(2)).sum();
    let sxy: f64 = d_host
        .iter()
        .zip(&d_para)
        .map(|(x, y)| (x - mx) * (y - my))
        .sum();

    let r = if sxx > 1e-12 && syy > 1e-12 {
        (sxy / (sxx * syy).sqrt()).clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let divergence = (1.0 - r.max(0.0)).clamp(0.0, 1.0);
    let regime = if r > 0.45 {
        "congruent_cospeciation_signal"
    } else if r > 0.15 {
        "diffuse_mixed_cophylogeny"
    } else {
        "ecologically_labile_host_switching"
    }
    .to_string();

    Ok(CophylogenyCongruenceReport {
        pair_count: pairs.len(),
        observed_pearson_congruence: r,
        host_switching_divergence: divergence,
        cospeciation_regime: regime,
    })
}

fn lineage_dist(a: &TaxonNode, b: &TaxonNode) -> f64 {
    if a.taxon_id == b.taxon_id {
        0.0
    } else if a.family.is_some() && a.family == b.family {
        1.0
    } else if a.order.is_some() && a.order == b.order {
        2.0
    } else if a.class.is_some() && a.class == b.class {
        3.0
    } else {
        4.0
    }
}
