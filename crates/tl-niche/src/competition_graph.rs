use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tl_graph::FoodWeb;
use tl_types::taxonomy::TaxonId;

/// Edge in the projected resource-mediated exploitative competition network.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompetitionLink {
    pub taxon_a: TaxonId,
    pub taxon_b: TaxonId,
    pub exploitative_strength: f64,
    pub shared_resource_count: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompetitionProjectionReport {
    pub consumer_nodes: usize,
    pub competition_links: usize,
    pub competition_density: f64,
    pub links: Vec<CompetitionLink>,
}

/// Projects directed feeding matrices onto undirected consumer-consumer exploitative competition
/// via weighted shared prey overlap (`C_ab = sum_r sqrt(omega_ar * omega_br)`).
pub fn build_competition_projection(
    web: &FoodWeb,
    min_strength: f64,
) -> CompetitionProjectionReport {
    let mut norm_diet: BTreeMap<usize, BTreeMap<usize, f64>> = BTreeMap::new();
    for e in &web.edges {
        if e.weight > 0.0 {
            *norm_diet
                .entry(e.consumer_idx)
                .or_default()
                .entry(e.resource_idx)
                .or_insert(0.0) += e.weight;
        }
    }
    for m in norm_diet.values_mut() {
        let s: f64 = m.values().sum::<f64>().max(1e-12);
        for v in m.values_mut() {
            *v /= s;
        }
    }

    let consumers: Vec<usize> = norm_diet.keys().copied().collect();
    let cap = consumers.len().min(80);
    let mut links = Vec::new();
    for i in 0..cap {
        let ca = consumers[i];
        let ma = &norm_diet[&ca];
        for j in (i + 1)..cap {
            let cb = consumers[j];
            let mb = &norm_diet[&cb];
            let mut strength = 0.0;
            let mut shared = 0usize;
            for (&r, &wa) in ma {
                if let Some(&wb) = mb.get(&r) {
                    shared += 1;
                    strength += (wa * wb).sqrt();
                }
            }
            if shared > 0 && strength >= min_strength {
                links.push(CompetitionLink {
                    taxon_a: web.nodes[ca].taxon_id.clone(),
                    taxon_b: web.nodes[cb].taxon_id.clone(),
                    exploitative_strength: strength.clamp(0.0, 1.0),
                    shared_resource_count: shared,
                });
            }
        }
    }

    links.sort_by(|a, b| b.exploitative_strength.total_cmp(&a.exploitative_strength));
    let denom = if cap > 1 {
        cap * (cap - 1) / 2
    } else {
        1
    };

    CompetitionProjectionReport {
        consumer_nodes: cap,
        competition_links: links.len(),
        competition_density: links.len() as f64 / denom as f64,
        links,
    }
}
