use crate::sampling::CandidatePair;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tl_ingest::ShardedLedger;
use tl_types::provenance::EvidenceChannel;
use tl_types::{LedgerResult, TaxonId};

/// Survey sampling-bias and seasonal-entanglement diagnostic summary.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SamplingBiasAudit {
    pub total_observations: usize,
    pub horvitz_thompson_link_estimate: f64,
    pub hajek_mean_effort_hours: f64,
    pub dominant_species_share: f64,
    pub season_entanglement_index: f64,
    pub per_season_counts: BTreeMap<String, usize>,
    pub per_taxon_detection_prob: BTreeMap<String, f64>,
}

/// Computes Horvitz-Thompson / Hajek effort-corrected link prevalence and seasonal
/// entanglement across terrestrial, freshwater, and marine surveys.
pub fn audit_sampling_bias(
    ledger: &ShardedLedger,
    pairs: &[CandidatePair],
) -> LedgerResult<SamplingBiasAudit> {
    let mut per_season_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut taxon_visits: BTreeMap<TaxonId, usize> = BTreeMap::new();
    let mut taxon_detections: BTreeMap<TaxonId, usize> = BTreeMap::new();
    let mut season_biome_pairs: BTreeMap<(String, String), usize> = BTreeMap::new();

    for obs in &ledger.observations {
        *per_season_counts
            .entry(obs.survey.season.clone())
            .or_insert(0) += 1;
        *taxon_visits.entry(obs.taxon_id.clone()).or_insert(0) += 1;
        *taxon_detections.entry(obs.taxon_id.clone()).or_insert(0) += obs.individual_count as usize;
        *season_biome_pairs
            .entry((obs.survey.season.clone(), format!("{:?}", obs.survey.biome)))
            .or_insert(0) += 1;
    }

    for rec in &ledger.interactions {
        *per_season_counts
            .entry(rec.survey.season.clone())
            .or_insert(0) += 1;
        if rec.channel == EvidenceChannel::DirectFeeding {
            *taxon_visits.entry(rec.source_taxon_id.clone()).or_insert(0) += 1;
            *taxon_visits.entry(rec.target_taxon_id.clone()).or_insert(0) += 1;
        }
    }

    let total_det: usize = taxon_detections.values().sum();
    let max_det = taxon_detections.values().copied().max().unwrap_or(0);
    let dominant_share = if total_det > 0 {
        (max_det as f64) / (total_det as f64)
    } else {
        0.0
    };

    // MacKenzie-style approximate per-taxon detection probability: p_det = 1 - exp(-effort_norm)
    let mut per_taxon_detection_prob = BTreeMap::new();
    for (tid, visits) in &taxon_visits {
        let p_det = 1.0 - (-(*visits as f64) / 6.0).exp();
        per_taxon_detection_prob.insert(tid.as_str().to_string(), p_det);
    }

    // Horvitz-Thompson estimate of positive interactions weighted by inverse detection propensity
    let mut ht_sum = 0.0;
    let mut effort_num = 0.0;
    let mut weight_den = 0.0;
    for p in pairs {
        let pi = (1.0 / p.propensity_weight.max(0.1)).clamp(0.15, 0.99);
        ht_sum += p.label.binary_target() / pi;
        effort_num += p.propensity_weight * p.effort_hours_joint;
        weight_den += p.propensity_weight;
    }
    let hajek_effort = if weight_den > 0.0 {
        effort_num / weight_den
    } else {
        0.0
    };

    // Seasonal entanglement index: normalized Shannon entropy imbalance across season x biome cells
    let tot_sb: f64 = season_biome_pairs.values().sum::<usize>().max(1) as f64;
    let mut entropy = 0.0;
    for &c in season_biome_pairs.values() {
        let p = (c as f64) / tot_sb;
        if p > 0.0 {
            entropy -= p * p.ln();
        }
    }
    let max_ent = (season_biome_pairs.len().max(2) as f64).ln();
    let season_entanglement = 1.0 - (entropy / max_ent).clamp(0.0, 1.0);

    Ok(SamplingBiasAudit {
        total_observations: ledger.observations.len(),
        horvitz_thompson_link_estimate: ht_sum,
        hajek_mean_effort_hours: hajek_effort,
        dominant_species_share: dominant_share,
        season_entanglement_index: season_entanglement,
        per_season_counts,
        per_taxon_detection_prob,
    })
}
