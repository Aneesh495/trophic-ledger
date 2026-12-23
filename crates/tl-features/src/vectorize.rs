use crate::sampling::CandidatePair;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use tl_ingest::ShardedLedger;
use tl_taxonomy::TaxonResolver;
use tl_types::provenance::EvidenceChannel;
use tl_types::{LedgerResult, TaxonId};

pub const FEATURE_DIM: usize = 18;

pub const FEATURE_NAMES: [&str; FEATURE_DIM] = [
    // 0..8: Abundance & Taxonomy Baseline Subset
    "log1p_consumer_obs",
    "log1p_resource_obs",
    "abundance_log_product",
    "spatial_co_occurrence_score",
    "taxonomic_distance",
    "same_kingdom",
    "same_family",
    "log1p_joint_effort",
    // 8..18: Functional Traits, Allometry, & Training-Graph Topology
    "log10_mass_ratio",
    "ricker_body_size_match",
    "guild_compatibility",
    "dispersal_log_mean",
    "same_primary_biome",
    "pred_out_degree_norm",
    "prey_in_degree_norm",
    "common_neighbors_jaccard",
    "adamic_adar_score",
    "propensity_inverse_effort",
];

/// Vectorized feature matrix ready for training, calibration, and benchmarking.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureMatrix {
    pub rows: Vec<[f64; FEATURE_DIM]>,
    pub labels: Vec<f64>,
    pub weights: Vec<f64>,
    pub feature_means: [f64; FEATURE_DIM],
    pub feature_stds: [f64; FEATURE_DIM],
}

/// Extracts leakage-free 18-dimensional ecological feature vectors for candidate pairs,
/// computing graph structural features strictly over `train_positive_edges`!
pub fn extract_pair_features(
    ledger: &ShardedLedger,
    pairs: &[CandidatePair],
    train_positive_edges: &BTreeSet<(TaxonId, TaxonId)>,
) -> LedgerResult<FeatureMatrix> {
    let resolver = TaxonResolver::new(ledger.taxonomy.clone(), Default::default());

    // Build undirected/directed training neighbor sets without touching validation/test edges
    let mut out_neighbors: BTreeMap<&TaxonId, BTreeSet<&TaxonId>> = BTreeMap::new();
    let mut in_neighbors: BTreeMap<&TaxonId, BTreeSet<&TaxonId>> = BTreeMap::new();
    let mut all_neighbors: BTreeMap<&TaxonId, BTreeSet<&TaxonId>> = BTreeMap::new();

    for (c, r) in train_positive_edges {
        out_neighbors.entry(c).or_default().insert(r);
        in_neighbors.entry(r).or_default().insert(c);
        all_neighbors.entry(c).or_default().insert(r);
        all_neighbors.entry(r).or_default().insert(c);
    }

    let max_out = out_neighbors
        .values()
        .map(|s| s.len())
        .max()
        .unwrap_or(1)
        .max(1) as f64;
    let max_in = in_neighbors
        .values()
        .map(|s| s.len())
        .max()
        .unwrap_or(1)
        .max(1) as f64;

    // Co-occurrence lookup from separated bundle channel
    let mut co_occ_map: BTreeMap<(&str, &str), f64> = BTreeMap::new();
    for b in ledger.edge_bundles.values() {
        if !b.co_occurrence_evidence.is_empty() {
            co_occ_map.insert(
                (b.source_taxon_id.as_str(), b.target_taxon_id.as_str()),
                b.co_occurrence_score,
            );
        }
    }
    // Check direct observations co-occurrence fallback if needed
    let mut taxon_biomes: BTreeMap<&TaxonId, BTreeSet<String>> = BTreeMap::new();
    for rec in &ledger.interactions {
        if rec.channel == EvidenceChannel::CoOccurrence {
            co_occ_map
                .entry((rec.source_taxon_id.as_str(), rec.target_taxon_id.as_str()))
                .or_insert(0.5);
        }
        taxon_biomes
            .entry(&rec.source_taxon_id)
            .or_default()
            .insert(format!("{:?}", rec.survey.biome));
        taxon_biomes
            .entry(&rec.target_taxon_id)
            .or_default()
            .insert(format!("{:?}", rec.survey.biome));
    }

    let mut rows = Vec::with_capacity(pairs.len());
    let mut labels = Vec::with_capacity(pairs.len());
    let mut weights = Vec::with_capacity(pairs.len());

    for p in pairs {
        let c_obs = (p.consumer_coverage_obs as f64).ln_1p();
        let r_obs = (p.resource_coverage_obs as f64).ln_1p();
        let co_score = co_occ_map
            .get(&(p.consumer_id.as_str(), p.resource_id.as_str()))
            .copied()
            .unwrap_or(0.0);
        let tax_dist = resolver.taxonomic_distance(&p.consumer_id, &p.resource_id);
        let c_node = ledger.taxonomy.nodes.get(&p.consumer_id);
        let r_node = ledger.taxonomy.nodes.get(&p.resource_id);
        let same_kingdom = match (
            c_node.and_then(|n| n.kingdom.as_deref()),
            r_node.and_then(|n| n.kingdom.as_deref()),
        ) {
            (Some(a), Some(b)) if a.eq_ignore_ascii_case(b) => 1.0,
            _ => 0.0,
        };
        let same_family = match (
            c_node.and_then(|n| n.family.as_deref()),
            r_node.and_then(|n| n.family.as_deref()),
        ) {
            (Some(a), Some(b)) if a.eq_ignore_ascii_case(b) => 1.0,
            _ => 0.0,
        };

        let c_trait = ledger.traits.get_or_impute(&p.consumer_id, &ledger.taxonomy);
        let r_trait = ledger.traits.get_or_impute(&p.resource_id, &ledger.taxonomy);
        let log_mass_ratio =
            (c_trait.body_mass.as_grams() / r_trait.body_mass.as_grams().max(1e-9)).log10();
        let opt = c_trait.optimal_prey_mass_ratio_log10;
        let ricker_match = (-(log_mass_ratio - opt).powi(2) / 3.5).exp();
        let guild_ok = if c_trait.guild.compatible_with_resource(r_trait.guild) {
            1.0
        } else {
            0.0
        };
        let dispersal_mean = ((c_trait.dispersal_km + r_trait.dispersal_km) * 0.5).ln_1p();
        let same_biome = if c_trait.primary_biome == r_trait.primary_biome {
            1.0
        } else {
            0.0
        };

        let c_out = out_neighbors
            .get(&p.consumer_id)
            .map(|s| s.len() as f64)
            .unwrap_or(0.0)
            / max_out;
        let r_in = in_neighbors
            .get(&p.resource_id)
            .map(|s| s.len() as f64)
            .unwrap_or(0.0)
            / max_in;

        let (jaccard, adamic_adar) = match (
            all_neighbors.get(&p.consumer_id),
            all_neighbors.get(&p.resource_id),
        ) {
            (Some(na), Some(nb)) => {
                let mut inter = 0usize;
                let mut aa = 0.0;
                for n in na.intersection(nb) {
                    inter += 1;
                    let deg = all_neighbors.get(n).map(|s| s.len()).unwrap_or(2).max(2) as f64;
                    aa += 1.0 / deg.ln();
                }
                let union = na.union(nb).count().max(1);
                ((inter as f64) / (union as f64), aa)
            }
            _ => (0.0, 0.0),
        };

        rows.push([
            c_obs,
            r_obs,
            c_obs * r_obs,
            co_score,
            tax_dist,
            same_kingdom,
            same_family,
            p.effort_hours_joint.ln_1p(),
            log_mass_ratio.clamp(-8.0, 8.0),
            ricker_match,
            guild_ok,
            dispersal_mean,
            same_biome,
            c_out,
            r_in,
            jaccard,
            adamic_adar,
            p.propensity_weight,
        ]);
        labels.push(p.label.binary_target());
        weights.push(p.propensity_weight);
    }

    Ok(FeatureMatrix {
        rows,
        labels,
        weights,
        feature_means: [0.0; FEATURE_DIM],
        feature_stds: [1.0; FEATURE_DIM],
    })
}

/// Fits zero-mean, unit-variance standardization strictly on `train_indices` and applies
/// it uniformly across all rows without test-set leakage.
pub fn standardize_splits(matrix: &mut FeatureMatrix, train_indices: &[usize]) {
    if train_indices.is_empty() {
        return;
    }
    let n = train_indices.len() as f64;
    let mut means = [0.0; FEATURE_DIM];
    for &i in train_indices {
        for f in 0..FEATURE_DIM {
            means[f] += matrix.rows[i][f];
        }
    }
    for f in 0..FEATURE_DIM {
        means[f] /= n;
    }

    let mut vars = [0.0; FEATURE_DIM];
    for &i in train_indices {
        for f in 0..FEATURE_DIM {
            let d = matrix.rows[i][f] - means[f];
            vars[f] += d * d;
        }
    }
    let mut stds = [1.0; FEATURE_DIM];
    for f in 0..FEATURE_DIM {
        let s = (vars[f] / n).sqrt();
        // Keep unit scale for near-constant features so OOD inputs do not blow up by 1e6
        stds[f] = if s < 1e-3 { 1.0 } else { s };
    }

    for row in &mut matrix.rows {
        for f in 0..FEATURE_DIM {
            row[f] = ((row[f] - means[f]) / stds[f]).clamp(-8.0, 8.0);
        }
    }
    matrix.feature_means = means;
    matrix.feature_stds = stds;
}
