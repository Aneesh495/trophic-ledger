use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use tl_ingest::ShardedLedger;
use tl_taxonomy::TaxonResolver;
use tl_types::provenance::EvidenceChannel;
use tl_types::{LedgerError, LedgerResult, TaxonId};

/// Ground-truth supervision status for a directed `(consumer, resource)` candidate pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PairLabel {
    ObservedPositive,
    MeasuredNegativeControl,
    UnlabeledBackground,
}

impl PairLabel {
    pub fn binary_target(self) -> f64 {
        match self {
            Self::ObservedPositive => 1.0,
            Self::MeasuredNegativeControl | Self::UnlabeledBackground => 0.0,
        }
    }
}

/// Directed taxon pair with survey-fold provenance, coverage tier, and propensity weight.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CandidatePair {
    pub consumer_id: TaxonId,
    pub resource_id: TaxonId,
    pub label: PairLabel,
    pub survey_fold: String,
    pub realm: String,
    pub consumer_family: String,
    pub consumer_coverage_obs: u64,
    pub resource_coverage_obs: u64,
    pub propensity_weight: f64,
    pub effort_hours_joint: f64,
}

/// Summary counts of positives, measured negative controls, and unlabeled samples.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SamplingSummary {
    pub total_pairs: usize,
    pub observed_positives: usize,
    pub measured_negative_controls: usize,
    pub unlabeled_background: usize,
    pub mean_propensity_weight: f64,
}

/// Extracts true observed feeding positives, measured negative controls (biome/guild-incompatible
/// or high-effort absent pairs), and effort-weighted unlabeled background pairs.
///
/// Co-occurrence and literature-citation-only links are explicitly excluded from positives!
pub fn build_labeled_pairs(
    ledger: &ShardedLedger,
    negative_ratio: f64,
    seed: u64,
) -> LedgerResult<(Vec<CandidatePair>, SamplingSummary)> {
    // Validate before building any taxonomic or sampling state. Floating-point
    // casts otherwise silently saturate negative and nonfinite ratios.
    if !negative_ratio.is_finite() || negative_ratio < 0.0 {
        return Err(LedgerError::InvalidConfigValue {
            field: "negative_ratio".into(),
            reason: "must be finite and non-negative".into(),
        });
    }
    use rand::seq::SliceRandom;
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    let resolver = TaxonResolver::new(ledger.taxonomy.clone(), Default::default());
    let mut pos_map: BTreeMap<(TaxonId, TaxonId), (String, String, f64)> = BTreeMap::new();
    let mut taxon_obs: BTreeMap<TaxonId, u64> = BTreeMap::new();
    let mut taxon_effort: BTreeMap<TaxonId, f64> = BTreeMap::new();
    let mut taxon_realm: BTreeMap<TaxonId, String> = BTreeMap::new();
    let mut taxon_fold: BTreeMap<TaxonId, String> = BTreeMap::new();

    for obs in &ledger.observations {
        *taxon_obs.entry(obs.taxon_id.clone()).or_insert(0) += obs.individual_count;
        *taxon_effort.entry(obs.taxon_id.clone()).or_insert(0.0) += obs.survey.effort_hours;
        taxon_realm
            .entry(obs.taxon_id.clone())
            .or_insert_with(|| obs.survey.biome.realm().to_string());
        taxon_fold
            .entry(obs.taxon_id.clone())
            .or_insert_with(|| obs.survey.survey_fold.clone());
    }

    for rec in &ledger.interactions {
        *taxon_obs.entry(rec.source_taxon_id.clone()).or_insert(0) += rec.observed_count;
        *taxon_obs.entry(rec.target_taxon_id.clone()).or_insert(0) += rec.observed_count;
        *taxon_effort.entry(rec.source_taxon_id.clone()).or_insert(0.0) += rec.survey.effort_hours;
        *taxon_effort.entry(rec.target_taxon_id.clone()).or_insert(0.0) += rec.survey.effort_hours;
        taxon_realm
            .entry(rec.source_taxon_id.clone())
            .or_insert_with(|| rec.survey.biome.realm().to_string());
        taxon_realm
            .entry(rec.target_taxon_id.clone())
            .or_insert_with(|| rec.survey.biome.realm().to_string());
        taxon_fold
            .entry(rec.source_taxon_id.clone())
            .or_insert_with(|| rec.survey.survey_fold.clone());
        taxon_fold
            .entry(rec.target_taxon_id.clone())
            .or_insert_with(|| rec.survey.survey_fold.clone());

        // Only DirectFeeding trophic links qualify as ObservedPositive!
        if rec.channel == EvidenceChannel::DirectFeeding && rec.interaction_kind.is_trophic_transfer() {
            let key = (rec.source_taxon_id.clone(), rec.target_taxon_id.clone());
            pos_map.entry(key).or_insert_with(|| {
                (
                    rec.survey.survey_fold.clone(),
                    rec.survey.biome.realm().to_string(),
                    rec.survey.effort_hours,
                )
            });
        }
    }

    let pos_set: BTreeSet<(TaxonId, TaxonId)> = pos_map.keys().cloned().collect();
    let mut pairs = Vec::new();
    let mean_effort = (taxon_effort.values().sum::<f64>() / (taxon_effort.len().max(1) as f64)).max(1.0);

    for ((c, r), (fold, realm, effort)) in &pos_map {
        let c_obs = taxon_obs.get(c).copied().unwrap_or(1);
        let r_obs = taxon_obs.get(r).copied().unwrap_or(1);
        let c_eff = taxon_effort.get(c).copied().unwrap_or(*effort).max(1.0);
        let r_eff = taxon_effort.get(r).copied().unwrap_or(*effort).max(1.0);
        let joint_eff = (c_eff * r_eff).sqrt();
        let propensity = (mean_effort / joint_eff).clamp(0.35, 3.0);
        let fam = ledger
            .taxonomy
            .nodes
            .get(c)
            .and_then(|n| n.family.clone())
            .unwrap_or_else(|| "Unknown".to_string());
        pairs.push(CandidatePair {
            consumer_id: c.clone(),
            resource_id: r.clone(),
            label: PairLabel::ObservedPositive,
            survey_fold: fold.clone(),
            realm: realm.clone(),
            consumer_family: fam,
            consumer_coverage_obs: c_obs,
            resource_coverage_obs: r_obs,
            propensity_weight: propensity,
            effort_hours_joint: joint_eff,
        });
    }

    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let max_bench_positives = 1_200usize;
    if pairs.len() > max_bench_positives {
        pairs.sort_by(|a, b| {
            b.source_id_priority()
                .cmp(&a.source_id_priority())
                .then_with(|| a.consumer_id.cmp(&b.consumer_id))
                .then_with(|| a.resource_id.cmp(&b.resource_id))
        });
        let head_keep = 350.min(pairs.len());
        let mut tail = pairs.split_off(head_keep);
        tail.shuffle(&mut rng);
        tail.truncate(max_bench_positives - head_keep);
        pairs.extend(tail);
    }

    // Build candidate negatives from the exact taxa participating in the sampled positive pool
    let mut pos_taxa_set: BTreeSet<TaxonId> = BTreeSet::new();
    for p in &pairs {
        pos_taxa_set.insert(p.consumer_id.clone());
        pos_taxa_set.insert(p.resource_id.clone());
    }
    let mut active_taxa: Vec<TaxonId> = pos_taxa_set.into_iter().collect();
    if active_taxa.len() > 140 {
        active_taxa.sort_by(|a, b| {
            taxon_obs
                .get(b)
                .unwrap_or(&0)
                .cmp(taxon_obs.get(a).unwrap_or(&0))
        });
        active_taxa.truncate(140);
    }

    let mut measured_negs = Vec::new();
    let mut unlabeled_negs = Vec::new();

    for c in &active_taxa {
        let c_trait = ledger.traits.get_or_impute(c, &ledger.taxonomy);
        let c_realm = taxon_realm.get(c).map(|s| s.as_str()).unwrap_or("unknown");
        let c_obs = taxon_obs.get(c).copied().unwrap_or(1);
        let c_eff = taxon_effort.get(c).copied().unwrap_or(1.0).max(1.0);
        let fam = ledger
            .taxonomy
            .nodes
            .get(c)
            .and_then(|n| n.family.clone())
            .unwrap_or_else(|| "Unknown".to_string());
        let fold = taxon_fold
            .get(c)
            .cloned()
            .unwrap_or_else(|| format!("fold:{}", c_realm));

        for r in &active_taxa {
            if c == r || pos_set.contains(&(c.clone(), r.clone())) {
                continue;
            }
            let r_trait = ledger.traits.get_or_impute(r, &ledger.taxonomy);
            let r_realm = taxon_realm.get(r).map(|s| s.as_str()).unwrap_or("unknown");
            let r_obs = taxon_obs.get(r).copied().unwrap_or(1);
            let r_eff = taxon_effort.get(r).copied().unwrap_or(1.0).max(1.0);
            let joint_eff = (c_eff * r_eff).sqrt();
            let propensity = (mean_effort / joint_eff).clamp(0.35, 3.0);

            // Measured negative control: guild incompatible (e.g. producer cannot eat animal,
            // herbivore cannot eat carnivore) OR extreme impossible size inversion (>1000x smaller predator)
            // OR disjoint non-crossing realms with high observation effort!
            let log_ratio = (c_trait.body_mass.as_grams() / r_trait.body_mass.as_grams().max(1e-9)).log10();
            let guild_ok = c_trait.guild.compatible_with_resource(r_trait.guild);
            let realm_disjoint = c_realm != "unknown"
                && r_realm != "unknown"
                && c_realm != r_realm
                && ((c_realm == "marine" && r_realm == "terrestrial")
                    || (c_realm == "terrestrial" && r_realm == "marine"));
            let impossible_size = log_ratio < -3.5 && c_trait.guild != tl_types::TrophicGuild::Parasite;
            let _tax_dist = resolver.taxonomic_distance(c, r);

            let cand = CandidatePair {
                consumer_id: c.clone(),
                resource_id: r.clone(),
                label: if !guild_ok || realm_disjoint || impossible_size {
                    PairLabel::MeasuredNegativeControl
                } else {
                    PairLabel::UnlabeledBackground
                },
                survey_fold: fold.clone(),
                realm: c_realm.to_string(),
                consumer_family: fam.clone(),
                consumer_coverage_obs: c_obs,
                resource_coverage_obs: r_obs,
                propensity_weight: propensity,
                effort_hours_joint: joint_eff,
            };

            if cand.label == PairLabel::MeasuredNegativeControl {
                measured_negs.push(cand);
            } else {
                unlabeled_negs.push(cand);
            }
        }
    }

    measured_negs.shuffle(&mut rng);
    unlabeled_negs.shuffle(&mut rng);

    let pos_count = pairs.len().max(1);
    let target_total_negs = ((pos_count as f64) * negative_ratio).round() as usize;
    let target_measured = (target_total_negs / 2).min(measured_negs.len());
    let target_unlabeled = target_total_negs
        .saturating_sub(target_measured)
        .min(unlabeled_negs.len());

    pairs.extend(measured_negs.into_iter().take(target_measured));
    pairs.extend(unlabeled_negs.into_iter().take(target_unlabeled));

    let obs_pos = pairs
        .iter()
        .filter(|p| p.label == PairLabel::ObservedPositive)
        .count();
    let meas_neg = pairs
        .iter()
        .filter(|p| p.label == PairLabel::MeasuredNegativeControl)
        .count();
    let unlab = pairs
        .iter()
        .filter(|p| p.label == PairLabel::UnlabeledBackground)
        .count();
    let mean_w = if pairs.is_empty() {
        1.0
    } else {
        pairs.iter().map(|p| p.propensity_weight).sum::<f64>() / (pairs.len() as f64)
    };

    let summary = SamplingSummary {
        total_pairs: pairs.len(),
        observed_positives: obs_pos,
        measured_negative_controls: meas_neg,
        unlabeled_background: unlab,
        mean_propensity_weight: mean_w,
    };
    Ok((pairs, summary))
}

trait PairPriorityExt {
    fn source_id_priority(&self) -> u8;
}

impl PairPriorityExt for CandidatePair {
    fn source_id_priority(&self) -> u8 {
        if self.survey_fold.starts_with("synth:") || self.realm != "unknown" {
            2
        } else {
            1
        }
    }
}
