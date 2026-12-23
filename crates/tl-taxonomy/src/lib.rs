//! Versioned taxonomic resolver preserving historical names, synonym ambiguity,
//! homonym conflicts, temporal validity, taxonomic distance, and rank rollups.

pub mod backbone;
pub mod fuzzy_index;
pub mod homonym_audit;
pub mod normalize;
pub mod resolver;
pub mod snapshot;
pub mod tree;

pub use backbone::{build_curated_backbone, default_sensitive_taxa};
pub use fuzzy_index::{taxonomic_phonetic_key, FuzzyMatchCandidate, TrigramIndex};
pub use homonym_audit::{
    audit_taxonomy_snapshot, diff_taxonomy_snapshots, verify_rank_lineage_consistency,
    HomonymCollision, SnapshotDiffReport, TaxonomyAuditReport,
};
pub use normalize::{is_citation_or_url_noise, normalize_scientific_name, trigram_similarity};
pub use resolver::{ResolverConfig, TaxonResolver};
pub use snapshot::TaxonSnapshot;
pub use tree::{build_taxon_tree, TaxonTreeNode};
