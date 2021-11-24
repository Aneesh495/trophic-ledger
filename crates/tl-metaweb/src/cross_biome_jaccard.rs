use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use tl_graph::FoodWeb;
use tl_types::taxonomy::TaxonId;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CrossBiomeJaccardReport {
    pub web_a_label: String,
    pub web_b_label: String,
    pub taxon_jaccard: f64,
    pub edge_jaccard: f64,
    pub shared_taxa: usize,
    pub shared_links: usize,
}

/// Evaluates Poisot taxonomic vs interaction-link dissimilarity across two food webs.
pub fn compare_cross_biome_jaccard(web_a: &FoodWeb, web_b: &FoodWeb) -> CrossBiomeJaccardReport {
    let ta: BTreeSet<TaxonId> = web_a.nodes.iter().map(|n| n.taxon_id.clone()).collect();
    let tb: BTreeSet<TaxonId> = web_b.nodes.iter().map(|n| n.taxon_id.clone()).collect();
    let t_inter = ta.intersection(&tb).count();
    let t_union = ta.union(&tb).count().max(1);

    let ea: BTreeSet<(TaxonId, TaxonId)> = web_a
        .edges
        .iter()
        .map(|e| (e.consumer_id.clone(), e.resource_id.clone()))
        .collect();
    let eb: BTreeSet<(TaxonId, TaxonId)> = web_b
        .edges
        .iter()
        .map(|e| (e.consumer_id.clone(), e.resource_id.clone()))
        .collect();
    let e_inter = ea.intersection(&eb).count();
    let e_union = ea.union(&eb).count().max(1);

    CrossBiomeJaccardReport {
        web_a_label: web_a.label.clone(),
        web_b_label: web_b.label.clone(),
        taxon_jaccard: t_inter as f64 / t_union as f64,
        edge_jaccard: e_inter as f64 / e_union as f64,
        shared_taxa: t_inter,
        shared_links: e_inter,
    }
}
