use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use tl_graph::FoodWeb;
use tl_types::taxonomy::TaxonId;
use tl_types::traits::TrophicGuild;

/// Outcome of attempting to colonize a species during sequential community assembly.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ColonizationStep {
    pub step_index: usize,
    pub taxon_id: TaxonId,
    pub accepted_name: String,
    pub established: bool,
    pub available_prey_in_community: usize,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssemblyOrderReport {
    pub web_label: String,
    pub candidate_pool_size: usize,
    pub established_count: usize,
    pub blocked_by_trophic_dependency: usize,
    pub steps: Vec<ColonizationStep>,
}

/// Simulates sequential community assembly (Warren et al. 2003 trophic prerequisite rule):
/// a candidate consumer establishes only when at least one basal taxon or empirical prey is
/// already established in the island/patch web.
pub fn evaluate_colonization_assembly_sequence(
    web: &FoodWeb,
    arrival_order: &[TaxonId],
) -> AssemblyOrderReport {
    let mut prey_map: std::collections::BTreeMap<TaxonId, Vec<TaxonId>> =
        std::collections::BTreeMap::new();
    for e in &web.edges {
        prey_map
            .entry(e.consumer_id.clone())
            .or_default()
            .push(e.resource_id.clone());
    }

    let mut basal_set: BTreeSet<TaxonId> = web
        .nodes
        .iter()
        .filter(|n| matches!(n.guild, TrophicGuild::PrimaryProducer) || !prey_map.contains_key(&n.taxon_id))
        .map(|n| n.taxon_id.clone())
        .collect();

    let mut established: BTreeSet<TaxonId> = BTreeSet::new();
    let mut steps = Vec::with_capacity(arrival_order.len());
    let mut blocked = 0usize;

    for (step_idx, tid) in arrival_order.iter().enumerate() {
        let Some(&node_idx) = web.taxon_to_idx.get(tid) else {
            continue;
        };
        let nd = &web.nodes[node_idx];
        let is_basal = basal_set.contains(tid);
        let prey_list = prey_map.get(tid).map(|v| v.as_slice()).unwrap_or(&[]);
        let avail = prey_list.iter().filter(|p| established.contains(*p)).count();

        let (ok, reason) = if is_basal || avail > 0 {
            established.insert(tid.clone());
            (
                true,
                if is_basal {
                    "basal autotroph or subsidy-independent taxon established".into()
                } else {
                    format!("established with {} prey species present", avail)
                },
            )
        } else {
            blocked += 1;
            basal_set.remove(tid);
            (
                false,
                "blocked: no empirical prey taxon established yet".into(),
            )
        };

        steps.push(ColonizationStep {
            step_index: step_idx,
            taxon_id: tid.clone(),
            accepted_name: nd.accepted_name.clone(),
            established: ok,
            available_prey_in_community: avail,
            reason,
        });
    }

    AssemblyOrderReport {
        web_label: web.label.clone(),
        candidate_pool_size: steps.len(),
        established_count: established.len(),
        blocked_by_trophic_dependency: blocked,
        steps,
    }
}
