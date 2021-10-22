use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use tl_types::geo::Biome;
use tl_types::taxonomy::TaxonId;
use tl_types::InteractionRecord;

/// Baselga (2010) Sorensen dissimilarity partitioning between two eras or surveys.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaDiversityPartition {
    pub shared_items: usize,
    pub epoch_a_unique: usize,
    pub epoch_b_unique: usize,
    /// Total Sorensen dissimilarity (`beta_sor = (b + c) / (2a + b + c)`).
    pub beta_sorensen: f64,
    /// Spatial/temporal replacement component (`beta_sim = min(b, c) / (a + min(b, c))`).
    pub beta_sim_turnover: f64,
    /// Nestedness-resultant dissimilarity (`beta_sne = beta_sor - beta_sim`).
    pub beta_sne_nestedness: f64,
}

/// Century-scale shifting-baseline syndrome summary across historical vs contemporary records.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EpochShiftReport {
    pub biome: Biome,
    pub cutoff_year: i32,
    pub historical_interactions: usize,
    pub contemporary_interactions: usize,
    pub taxon_beta: BetaDiversityPartition,
    pub edge_beta: BetaDiversityPartition,
    pub extirpated_top_candidates: Vec<TaxonId>,
    pub colonizer_candidates: Vec<TaxonId>,
}

/// Computes Baselga (2010) additive Sorensen beta-diversity partition into turnover vs nestedness.
pub fn partition_beta_diversity<T: Ord>(set_a: &BTreeSet<T>, set_b: &BTreeSet<T>) -> BetaDiversityPartition {
    let a = set_a.intersection(set_b).count();
    let b = set_a.difference(set_b).count();
    let c = set_b.difference(set_a).count();

    let denom_sor = (2 * a + b + c) as f64;
    let beta_sor = if denom_sor > 0.0 {
        (b + c) as f64 / denom_sor
    } else {
        0.0
    };
    let min_bc = b.min(c);
    let beta_sim = if a + min_bc > 0 {
        min_bc as f64 / (a + min_bc) as f64
    } else {
        0.0
    };

    BetaDiversityPartition {
        shared_items: a,
        epoch_a_unique: b,
        epoch_b_unique: c,
        beta_sorensen: beta_sor,
        beta_sim_turnover: beta_sim,
        beta_sne_nestedness: (beta_sor - beta_sim).max(0.0),
    }
}

/// Compares pre-`cutoff_year` historical food web snapshots against modern surveys
/// within a biome to quantify trophic rewiring, species replacement, and link nestedness.
pub fn compare_epoch_webs(
    records: &[InteractionRecord],
    biome: Biome,
    cutoff_year: i32,
) -> EpochShiftReport {
    let mut hist_taxa = BTreeSet::new();
    let mut mod_taxa = BTreeSet::new();
    let mut hist_edges = BTreeSet::new();
    let mut mod_edges = BTreeSet::new();
    let mut hist_n = 0usize;
    let mut mod_n = 0usize;

    for r in records {
        if r.survey.biome != biome || r.is_hypothesis {
            continue;
        }
        let year = r.timestamp.as_ref().map(|t| t.year).unwrap_or(cutoff_year);
        let edge = (
            r.source_taxon_id.as_str().to_string(),
            r.target_taxon_id.as_str().to_string(),
        );
        if year < cutoff_year {
            hist_n += 1;
            hist_taxa.insert(r.source_taxon_id.clone());
            hist_taxa.insert(r.target_taxon_id.clone());
            hist_edges.insert(edge);
        } else {
            mod_n += 1;
            mod_taxa.insert(r.source_taxon_id.clone());
            mod_taxa.insert(r.target_taxon_id.clone());
            mod_edges.insert(edge);
        }
    }

    let taxon_beta = partition_beta_diversity(&hist_taxa, &mod_taxa);
    let edge_beta = partition_beta_diversity(&hist_edges, &mod_edges);
    let extirpated: Vec<TaxonId> = hist_taxa.difference(&mod_taxa).take(25).cloned().collect();
    let colonizers: Vec<TaxonId> = mod_taxa.difference(&hist_taxa).take(25).cloned().collect();

    EpochShiftReport {
        biome,
        cutoff_year,
        historical_interactions: hist_n,
        contemporary_interactions: mod_n,
        taxon_beta,
        edge_beta,
        extirpated_top_candidates: extirpated,
        colonizer_candidates: colonizers,
    }
}
