use crate::web::FoodWeb;
use serde::{Deserialize, Serialize};

/// Newman (2002) degree assortativity & trophic-height correlation metrics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssortativityMetrics {
    pub web_label: String,
    pub directed_degree_assortativity_r: f64,
    pub body_mass_log10_predator_prey_corr: f64,
    pub mean_log10_mass_ratio: f64,
    pub size_structured_regime: String,
}

fn pearson_pairs(pairs: &[(f64, f64)]) -> f64 {
    if pairs.len() < 3 {
        return 0.0;
    }
    let n = pairs.len() as f64;
    let mx = pairs.iter().map(|p| p.0).sum::<f64>() / n;
    let my = pairs.iter().map(|p| p.1).sum::<f64>() / n;
    let sxx: f64 = pairs.iter().map(|p| (p.0 - mx).powi(2)).sum();
    let syy: f64 = pairs.iter().map(|p| (p.1 - my).powi(2)).sum();
    let sxy: f64 = pairs.iter().map(|p| (p.0 - mx) * (p.1 - my)).sum();
    if sxx > 1e-12 && syy > 1e-12 {
        (sxy / (sxx * syy).sqrt()).clamp(-1.0, 1.0)
    } else {
        0.0
    }
}

/// Evaluates consumer-resource degree assortativity (`r < 0` disassortative hub-to-leaf typical
/// of empirical food webs) and predator-vs-prey allometric body-mass correlation.
pub fn compute_web_assortativity_and_mass_scaling(web: &FoodWeb) -> AssortativityMetrics {
    let n = web.nodes.len();
    let mut deg = vec![0usize; n];
    for e in &web.edges {
        deg[e.consumer_idx] += 1;
        deg[e.resource_idx] += 1;
    }

    let deg_pairs: Vec<(f64, f64)> = web
        .edges
        .iter()
        .map(|e| (deg[e.consumer_idx] as f64, deg[e.resource_idx] as f64))
        .collect();
    let mass_pairs: Vec<(f64, f64)> = web
        .edges
        .iter()
        .map(|e| {
            (
                web.nodes[e.consumer_idx].body_mass_g.max(1e-4).log10(),
                web.nodes[e.resource_idx].body_mass_g.max(1e-4).log10(),
            )
        })
        .collect();

    let mean_ratio = if mass_pairs.is_empty() {
        0.0
    } else {
        mass_pairs.iter().map(|(c, r)| c - r).sum::<f64>() / mass_pairs.len() as f64
    };
    let deg_r = pearson_pairs(&deg_pairs);
    let mass_r = pearson_pairs(&mass_pairs);

    let regime = if mean_ratio > 0.5 && mass_r > 0.15 {
        "strongly_size_structured_gape_limited"
    } else if deg_r < -0.1 {
        "disassortative_hub_trophic_web"
    } else {
        "mixed_size_parasitic_or_generalist"
    }
    .into();

    AssortativityMetrics {
        web_label: web.label.clone(),
        directed_degree_assortativity_r: deg_r,
        body_mass_log10_predator_prey_corr: mass_r,
        mean_log10_mass_ratio: mean_ratio,
        size_structured_regime: regime,
    }
}
