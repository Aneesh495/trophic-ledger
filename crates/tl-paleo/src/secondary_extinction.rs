use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, VecDeque};
use tl_graph::FoodWeb;
use tl_types::traits::TrophicGuild;
use tl_types::LedgerResult;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExtinctionStep {
    pub primary_removals: usize,
    pub fraction_primary_removed: f64,
    pub secondary_extinctions: usize,
    pub surviving_species: usize,
    pub robustness_r50_proxy: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DefaunationCascadeReport {
    pub web_label: String,
    pub initial_species: usize,
    pub r50_size_selective: f64,
    pub steps: Vec<ExtinctionStep>,
}

/// Simulates topological co-extinctions as largest consumers are sequentially extirpated
/// (`size-selective defaunation`): consumers losing all basal/prey supports cascade-extinct.
pub fn simulate_size_selective_defaunation(
    web: &FoodWeb,
) -> LedgerResult<DefaunationCascadeReport> {
    let n = web.nodes.len();
    if n == 0 {
        return Ok(DefaunationCascadeReport {
            web_label: web.label.clone(),
            initial_species: 0,
            r50_size_selective: 0.0,
            steps: Vec::new(),
        });
    }

    let mut prey_of: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut predators_of: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut is_basal = vec![false; n];
    for (idx, nd) in web.nodes.iter().enumerate() {
        if matches!(nd.guild, TrophicGuild::PrimaryProducer) {
            is_basal[idx] = true;
        }
    }
    for e in &web.edges {
        prey_of[e.consumer_idx].push(e.resource_idx);
        predators_of[e.resource_idx].push(e.consumer_idx);
    }
    for idx in 0..n {
        if prey_of[idx].is_empty() {
            is_basal[idx] = true;
        }
    }

    // Order consumers descending by body mass (size-selective defaunation vulnerability)
    let mut order: Vec<usize> = (0..n).filter(|&i| !is_basal[i]).collect();
    order.sort_by(|&a, &b| {
        web.nodes[b]
            .body_mass_g
            .total_cmp(&web.nodes[a].body_mass_g)
    });

    let mut extinct = BTreeSet::new();
    let mut steps = Vec::new();
    let mut primary_count = 0usize;
    let mut r50 = 1.0_f64;

    for idx in order {
        if extinct.contains(&idx) {
            continue;
        }
        primary_count += 1;
        extinct.insert(idx);

        // Propagate topological secondary co-extinctions via BFS queue
        let mut queue = VecDeque::new();
        for &pred in &predators_of[idx] {
            queue.push_back(pred);
        }
        let mut sec_count = 0usize;
        while let Some(c) = queue.pop_front() {
            if extinct.contains(&c) || is_basal[c] {
                continue;
            }
            let has_prey = prey_of[c].iter().any(|p| !extinct.contains(p));
            if !has_prey {
                extinct.insert(c);
                sec_count += 1;
                for &up in &predators_of[c] {
                    queue.push_back(up);
                }
            }
        }

        let surv = n.saturating_sub(extinct.len());
        let frac_prim = primary_count as f64 / n as f64;
        if surv as f64 / n as f64 <= 0.5 && r50 > frac_prim {
            r50 = frac_prim;
        }
        steps.push(ExtinctionStep {
            primary_removals: primary_count,
            fraction_primary_removed: frac_prim,
            secondary_extinctions: sec_count,
            surviving_species: surv,
            robustness_r50_proxy: surv as f64 / n as f64,
        });
    }

    Ok(DefaunationCascadeReport {
        web_label: web.label.clone(),
        initial_species: n,
        r50_size_selective: r50,
        steps,
    })
}
