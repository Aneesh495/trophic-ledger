use crate::snapshot::TaxonSnapshot;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use tl_types::{TaxonId, TaxonRank, TaxonStatus};

/// Cross-kingdom homonym or ambiguous alias collision discovered in a taxonomic snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HomonymCollision {
    pub raw_name: String,
    pub kingdoms: Vec<String>,
    pub candidate_taxon_ids: Vec<TaxonId>,
}

/// Summary of taxonomic backbone health, rank coverage, synonym multiplicity, and homonyms.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaxonomyAuditReport {
    pub resolver_version: String,
    pub total_taxa: usize,
    pub total_name_records: usize,
    pub sensitive_taxa: usize,
    pub synonym_count: usize,
    pub historical_count: usize,
    pub rank_counts: BTreeMap<String, usize>,
    pub kingdom_counts: BTreeMap<String, usize>,
    pub cross_kingdom_homonyms: Vec<HomonymCollision>,
    pub lineage_completeness_ratio: f64,
}

/// Tracks nomenclature turnover between two taxonomic snapshot versions (`old` -> `new`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SnapshotDiffReport {
    pub from_version: String,
    pub to_version: String,
    pub added_taxa: Vec<TaxonId>,
    pub removed_taxa: Vec<TaxonId>,
    pub renamed_taxa: Vec<(TaxonId, String, String)>,
    pub newly_marked_sensitive: Vec<TaxonId>,
}

/// Audits a `TaxonSnapshot` for rank distribution, synonym density, lineage completeness,
/// and cross-kingdom homonym collisions.
pub fn audit_taxonomy_snapshot(snapshot: &TaxonSnapshot) -> TaxonomyAuditReport {
    let mut rank_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut kingdom_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut complete_lineage = 0usize;

    for node in snapshot.nodes.values() {
        *rank_counts
            .entry(format!("{:?}", node.rank))
            .or_insert(0) += 1;
        let k = node
            .kingdom
            .clone()
            .unwrap_or_else(|| "Unclassified".to_string());
        *kingdom_counts.entry(k).or_insert(0) += 1;
        if node.kingdom.is_some() && node.family.is_some() && node.genus.is_some() {
            complete_lineage += 1;
        }
    }

    let mut total_name_records = 0usize;
    let mut synonym_count = 0usize;
    let mut historical_count = 0usize;
    let mut cross_kingdom_homonyms = Vec::new();

    for (name_key, recs) in &snapshot.name_index {
        total_name_records += recs.len();
        for r in recs {
            match r.status {
                TaxonStatus::Synonym => synonym_count += 1,
                TaxonStatus::Historical => historical_count += 1,
                _ => {}
            }
        }
        let tids: BTreeSet<TaxonId> = recs.iter().map(|r| r.target_taxon_id.clone()).collect();
        if tids.len() > 1 {
            let kingdoms: BTreeSet<String> = tids
                .iter()
                .filter_map(|tid| snapshot.nodes.get(tid).and_then(|n| n.kingdom.clone()))
                .collect();
            cross_kingdom_homonyms.push(HomonymCollision {
                raw_name: name_key.clone(),
                kingdoms: kingdoms.into_iter().collect(),
                candidate_taxon_ids: tids.into_iter().collect(),
            });
        }
    }

    let completeness = if snapshot.nodes.is_empty() {
        0.0
    } else {
        (complete_lineage as f64) / (snapshot.nodes.len() as f64)
    };

    TaxonomyAuditReport {
        resolver_version: snapshot.resolver_version.clone(),
        total_taxa: snapshot.nodes.len(),
        total_name_records,
        sensitive_taxa: snapshot.sensitive_taxa.len(),
        synonym_count,
        historical_count,
        rank_counts,
        kingdom_counts,
        cross_kingdom_homonyms,
        lineage_completeness_ratio: completeness,
    }
}

/// Computes an auditable diff between two versioned taxonomy snapshots.
pub fn diff_taxonomy_snapshots(old: &TaxonSnapshot, new: &TaxonSnapshot) -> SnapshotDiffReport {
    let mut added = Vec::new();
    let mut removed = Vec::new();
    let mut renamed = Vec::new();

    for tid in new.nodes.keys() {
        if let Some(old_node) = old.nodes.get(tid) {
            let new_node = &new.nodes[tid];
            if old_node.accepted_name != new_node.accepted_name {
                renamed.push((
                    tid.clone(),
                    old_node.accepted_name.clone(),
                    new_node.accepted_name.clone(),
                ));
            }
        } else {
            added.push(tid.clone());
        }
    }
    for tid in old.nodes.keys() {
        if !new.nodes.contains_key(tid) {
            removed.push(tid.clone());
        }
    }

    let newly_marked_sensitive: Vec<TaxonId> = new
        .sensitive_taxa
        .difference(&old.sensitive_taxa)
        .cloned()
        .collect();

    SnapshotDiffReport {
        from_version: old.resolver_version.clone(),
        to_version: new.resolver_version.clone(),
        added_taxa: added,
        removed_taxa: removed,
        renamed_taxa: renamed,
        newly_marked_sensitive,
    }
}

/// Checks whether a taxon node's rank matches its populated lineage fields.
pub fn verify_rank_lineage_consistency(snapshot: &TaxonSnapshot) -> Vec<(TaxonId, String)> {
    let mut warnings = Vec::new();
    for (tid, node) in &snapshot.nodes {
        match node.rank {
            TaxonRank::Species | TaxonRank::Subspecies => {
                if !node.accepted_name.contains(' ') {
                    warnings.push((
                        tid.clone(),
                        format!(
                            "rank {:?} expected binomial, found '{}'",
                            node.rank, node.accepted_name
                        ),
                    ));
                }
            }
            TaxonRank::Genus => {
                if node.accepted_name.contains(' ') {
                    warnings.push((
                        tid.clone(),
                        format!("rank Genus expected uninomial, found '{}'", node.accepted_name),
                    ));
                }
            }
            _ => {}
        }
    }
    warnings
}
