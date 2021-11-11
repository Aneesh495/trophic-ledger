use crate::web::FoodWeb;
use serde::{Deserialize, Serialize};
use tl_types::taxonomy::TaxonId;

/// Structural controllability profile identifying Liu et al. (2011) minimum driver species
/// needed to steer full community trophic state via maximum bipartite matching.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ControllabilityReport {
    pub web_label: String,
    pub total_species: usize,
    pub minimum_driver_species: usize,
    pub driver_fraction: f64,
    pub driver_taxa: Vec<TaxonId>,
}

fn kuhn_dfs(
    u: usize,
    adj: &[Vec<usize>],
    vis: &mut [bool],
    match_r: &mut [Option<usize>],
) -> bool {
    for &v in &adj[u] {
        if vis[v] {
            continue;
        }
        vis[v] = true;
        if match_r[v].map(|prev| kuhn_dfs(prev, adj, vis, match_r)).unwrap_or(true) {
            match_r[v] = Some(u);
            return true;
        }
    }
    false
}

/// Computes minimum driver species `N_D = max(1, N - |M*|)` from maximum bipartite matching
/// on the directed resource -> consumer flow graph (`Liu et al., Nature 2011`).
pub fn compute_structural_controllability(web: &FoodWeb) -> ControllabilityReport {
    let n = web.nodes.len();
    if n == 0 {
        return ControllabilityReport {
            web_label: web.label.clone(),
            total_species: 0,
            minimum_driver_species: 0,
            driver_fraction: 0.0,
            driver_taxa: Vec::new(),
        };
    }

    let mut adj = vec![Vec::new(); n];
    for e in &web.edges {
        if e.resource_idx != e.consumer_idx {
            // Flow direction: resource -> consumer
            adj[e.resource_idx].push(e.consumer_idx);
        }
    }
    for list in &mut adj {
        list.sort_unstable();
        list.dedup();
    }

    let mut match_r = vec![None; n];
    let mut matched_count = 0usize;
    for u in 0..n {
        let mut vis = vec![false; n];
        if kuhn_dfs(u, &adj, &mut vis, &mut match_r) {
            matched_count += 1;
        }
    }

    let mut driver_taxa = Vec::new();
    for (v, m) in match_r.iter().enumerate() {
        if m.is_none() {
            driver_taxa.push(web.nodes[v].taxon_id.clone());
        }
    }
    if driver_taxa.is_empty() {
        driver_taxa.push(web.nodes[0].taxon_id.clone());
    }
    let nd = driver_taxa.len().max(n.saturating_sub(matched_count)).max(1);

    ControllabilityReport {
        web_label: web.label.clone(),
        total_species: n,
        minimum_driver_species: nd,
        driver_fraction: (nd as f64 / n as f64).clamp(0.0, 1.0),
        driver_taxa: driver_taxa.into_iter().take(40).collect(),
    }
}
