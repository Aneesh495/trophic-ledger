use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use tl_graph::FoodWeb;
use tl_types::taxonomy::TaxonId;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MetawebRealizationReport {
    pub local_web_label: String,
    pub metaweb_edges_total: usize,
    pub shared_taxon_induced_meta_edges: usize,
    pub local_realized_edges: usize,
    pub link_realization_fraction: f64,
    pub rewiring_deficit_edges: usize,
}

/// Computes Poisot et al. (2012) metaweb-to-local-web realization fraction `L_local / L_meta_induced`
/// restricting potential links to taxa actually co-occurring in the local ecosystem.
pub fn compute_metaweb_realization(local: &FoodWeb, metaweb: &FoodWeb) -> MetawebRealizationReport {
    let local_taxa: BTreeSet<TaxonId> = local.nodes.iter().map(|n| n.taxon_id.clone()).collect();
    let meta_induced: BTreeSet<(TaxonId, TaxonId)> = metaweb
        .edges
        .iter()
        .filter(|e| local_taxa.contains(&e.consumer_id) && local_taxa.contains(&e.resource_id))
        .map(|e| (e.consumer_id.clone(), e.resource_id.clone()))
        .collect();
    let local_edges: BTreeSet<(TaxonId, TaxonId)> = local
        .edges
        .iter()
        .map(|e| (e.consumer_id.clone(), e.resource_id.clone()))
        .collect();
    let realized = local_edges.intersection(&meta_induced).count();
    let denom = meta_induced.len().max(local_edges.len()).max(1);
    let deficit = meta_induced.len().saturating_sub(realized);

    MetawebRealizationReport {
        local_web_label: local.label.clone(),
        metaweb_edges_total: metaweb.edges.len(),
        shared_taxon_induced_meta_edges: meta_induced.len(),
        local_realized_edges: local_edges.len(),
        link_realization_fraction: (realized as f64 / denom as f64).clamp(0.0, 1.0),
        rewiring_deficit_edges: deficit,
    }
}
