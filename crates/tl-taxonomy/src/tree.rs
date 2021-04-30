use crate::snapshot::TaxonSnapshot;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use tl_types::{TaxonId, TaxonRank};

/// Hierarchical tree node exported to the Web Atlas taxon explorer and CLI tree view.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaxonTreeNode {
    pub label: String,
    pub rank: TaxonRank,
    pub taxon_id: Option<TaxonId>,
    pub interaction_count: usize,
    pub sensitive: bool,
    pub children: Vec<TaxonTreeNode>,
}

/// Builds a Kingdom -> Family -> Species tree annotated with interaction counts and sensitivity flags.
pub fn build_taxon_tree(
    snapshot: &TaxonSnapshot,
    interaction_counts: &HashMap<TaxonId, usize>,
) -> Vec<TaxonTreeNode> {
    let mut by_kingdom: BTreeMap<String, BTreeMap<String, Vec<TaxonTreeNode>>> = BTreeMap::new();

    for (tid, node) in &snapshot.nodes {
        let count = interaction_counts.get(tid).copied().unwrap_or(0);
        let kingdom = node
            .kingdom
            .clone()
            .unwrap_or_else(|| "Unclassified".to_string());
        let family = node
            .family
            .clone()
            .unwrap_or_else(|| "Incertae sedis".to_string());
        let leaf = TaxonTreeNode {
            label: node.accepted_name.clone(),
            rank: node.rank,
            taxon_id: Some(tid.clone()),
            interaction_count: count,
            sensitive: snapshot.is_sensitive(tid),
            children: Vec::new(),
        };
        by_kingdom
            .entry(kingdom)
            .or_default()
            .entry(family)
            .or_default()
            .push(leaf);
    }

    let mut roots = Vec::new();
    for (kingdom, families) in by_kingdom {
        let mut fam_nodes = Vec::new();
        let mut kingdom_count = 0usize;
        let mut kingdom_sensitive = false;
        for (family, mut leaves) in families {
            leaves.sort_by(|a, b| a.label.cmp(&b.label));
            let fam_count: usize = leaves.iter().map(|l| l.interaction_count).sum();
            let fam_sensitive = leaves.iter().any(|l| l.sensitive);
            kingdom_count += fam_count;
            kingdom_sensitive |= fam_sensitive;
            fam_nodes.push(TaxonTreeNode {
                label: family,
                rank: TaxonRank::Family,
                taxon_id: None,
                interaction_count: fam_count,
                sensitive: fam_sensitive,
                children: leaves,
            });
        }
        roots.push(TaxonTreeNode {
            label: kingdom,
            rank: TaxonRank::Kingdom,
            taxon_id: None,
            interaction_count: kingdom_count,
            sensitive: kingdom_sensitive,
            children: fam_nodes,
        });
    }
    roots
}
