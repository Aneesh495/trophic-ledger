use crate::interventions::{run_counterfactual_campaign, ScenarioIntervention};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use tl_features::{extract_pair_features, CandidatePair, PairLabel, FEATURE_DIM};
use tl_graph::{EdgeLayerFilter, FoodWeb};
use tl_ingest::ShardedLedger;
use tl_predict::TrainedRelationModel;
use tl_types::geo::Biome;
use tl_types::provenance::{EvidenceChannel, EvidenceEdgeBundle};
use tl_types::{sha256_canonical_json, ContentDigest, LedgerError, LedgerResult, TaxonId};

/// Calibrated edge probability trajectory as survey sampling effort varies.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EffortProbabilityPoint {
    pub effort_multiplier: f64,
    pub calibrated_probability: f64,
    pub logit: f64,
    pub top_attributions: Vec<(String, f64)>,
}

/// Ecosystem projection outcome under a paired trophic removal scenario.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RemovalScenarioProjection {
    pub scenario_name: String,
    pub dynamics_family: String,
    pub surviving_species: usize,
    pub total_biomass_g_m2: f64,
    pub target_prey_biomass_g_m2: f64,
    pub predator_biomass_g_m2: f64,
    pub spectral_abscissa: f64,
}

/// Auditable receipt fulfilling the portfolio distinction and required demonstration gate:
/// inspects a conflicting predator-prey edge, varies sampling effort and trophic removal scenarios,
/// and records distinct evidence-backed changes in calibrated probability and ecosystem projection.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortfolioDemonstrationReceipt {
    pub schema_version: String,
    pub edge_id: String,
    pub consumer_taxon_id: String,
    pub resource_taxon_id: String,
    pub direct_feeding_count: usize,
    pub co_occurrence_count: usize,
    pub literature_citation_count: usize,
    pub feeding_support_score: f64,
    pub co_occurrence_score: f64,
    pub citation_score: f64,
    pub conflict_summary: String,
    pub effort_sweep: Vec<EffortProbabilityPoint>,
    pub removal_projections: Vec<RemovalScenarioProjection>,
    pub receipt_sha256: Option<ContentDigest>,
}

/// Executes the conflicting-edge demonstration on `(consumer_id, resource_id)`
/// (default `TL:Vulpes_vulpes -> TL:Odocoileus_hemionus`), sweeping sampling effort and
/// comparing trophic removal scenarios across ATN and GLV.
pub fn run_conflicting_edge_demonstration(
    ledger: &ShardedLedger,
    model: &TrainedRelationModel,
    consumer_id: &TaxonId,
    resource_id: &TaxonId,
) -> LedgerResult<PortfolioDemonstrationReceipt> {
    let edge_key = format!("{}->{}", consumer_id.as_str(), resource_id.as_str());
    let bundle: &EvidenceEdgeBundle = ledger
        .edge_bundles
        .get(&edge_key)
        .ok_or_else(|| LedgerError::NotFound(format!("edge bundle {}", edge_key)))?;
    bundle.verify_separation()?;

    let train_pos: BTreeSet<(TaxonId, TaxonId)> = ledger
        .interactions
        .iter()
        .filter(|r| {
            r.channel == EvidenceChannel::DirectFeeding && r.interaction_kind.is_trophic_transfer()
        })
        .map(|r| (r.source_taxon_id.clone(), r.target_taxon_id.clone()))
        .collect();

    let effort_multipliers: [f64; 4] = [0.25, 1.0, 4.0, 8.0];
    let mut effort_sweep = Vec::with_capacity(effort_multipliers.len());
    for &mult in &effort_multipliers {
        let base_effort = 12.0 * mult;
        let pair = CandidatePair {
            consumer_id: consumer_id.clone(),
            resource_id: resource_id.clone(),
            label: PairLabel::ObservedPositive,
            survey_fold: "demo-inspect".to_string(),
            realm: "terrestrial".to_string(),
            consumer_family: "Canidae".to_string(),
            consumer_coverage_obs: (18.0 * mult).round() as u64,
            resource_coverage_obs: (22.0 * mult).round() as u64,
            propensity_weight: (1.0 / mult).clamp(0.25, 2.5),
            effort_hours_joint: base_effort,
        };
        let mat = extract_pair_features(ledger, &[pair], &train_pos)?;
        let mut x = [0.0; FEATURE_DIM];
        for i in 0..FEATURE_DIM {
            let std_i = if model.feature_stds[i] < 1e-3 {
                1.0
            } else {
                model.feature_stds[i]
            };
            x[i] = ((mat.rows[0][i] - model.feature_means[i]) / std_i).clamp(-8.0, 8.0);
        }
        let logit = model.predict_logit(&x);
        let prob = model.predict_proba(&x);
        let mut attrs = model.explain_features(&x);
        attrs.truncate(5);
        effort_sweep.push(EffortProbabilityPoint {
            effort_multiplier: mult,
            calibrated_probability: prob,
            logit,
            top_attributions: attrs,
        });
    }

    let web = FoodWeb::from_ledger(
        ledger,
        "terrestrial-forest-demo",
        Some(Biome::TerrestrialForest),
        None,
        EdgeLayerFilter::DirectFeedingOnly,
    )?;

    let interventions = vec![
        ScenarioIntervention::Baseline,
        ScenarioIntervention::SpeciesRemoval {
            taxon_id: TaxonId("TL:Canis_lupus".to_string()),
            label: "Apex Removal (Canis lupus)".to_string(),
        },
        ScenarioIntervention::SpeciesRemoval {
            taxon_id: TaxonId("TL:Lepus_americanus".to_string()),
            label: "Prey Removal (Lepus americanus)".to_string(),
        },
    ];
    let campaign = run_counterfactual_campaign(&web, &interventions, 12, 42)?;

    let pred_idx = web.taxon_to_idx.get(consumer_id).copied();
    let prey_idx = web.taxon_to_idx.get(resource_id).copied();
    let mut removal_projections = Vec::new();
    for out in campaign.outcomes {
        let target_prey_bm = prey_idx
            .and_then(|idx| {
                out.top_species_deltas
                    .iter()
                    .find(|d| d.taxon_id == web.nodes[idx].taxon_id.as_str())
                    .map(|d| d.scenario_biomass)
            })
            .unwrap_or(0.0);
        let pred_bm = pred_idx
            .and_then(|idx| {
                out.top_species_deltas
                    .iter()
                    .find(|d| d.taxon_id == web.nodes[idx].taxon_id.as_str())
                    .map(|d| d.scenario_biomass)
            })
            .unwrap_or(0.0);
        removal_projections.push(RemovalScenarioProjection {
            scenario_name: out.intervention_name,
            dynamics_family: out.parameter_family,
            surviving_species: out.scenario_surviving,
            total_biomass_g_m2: out.scenario_total_biomass,
            target_prey_biomass_g_m2: target_prey_bm,
            predator_biomass_g_m2: pred_bm,
            spectral_abscissa: out.stability.spectral_abscissa,
        });
    }

    let conflict_summary = format!(
        "Edge {} separates {} direct feeding records (score {:.3}) from {} co-occurrence records (score {:.3}) and {} literature citations (score {:.3})",
        edge_key,
        bundle.feeding_evidence.len(),
        bundle.feeding_support_score,
        bundle.co_occurrence_evidence.len(),
        bundle.co_occurrence_score,
        bundle.literature_citations.len(),
        bundle.citation_score
    );

    let mut receipt = PortfolioDemonstrationReceipt {
        schema_version: "trophic-demo-receipt/v1".to_string(),
        edge_id: edge_key,
        consumer_taxon_id: consumer_id.as_str().to_string(),
        resource_taxon_id: resource_id.as_str().to_string(),
        direct_feeding_count: bundle.feeding_evidence.len(),
        co_occurrence_count: bundle.co_occurrence_evidence.len(),
        literature_citation_count: bundle.literature_citations.len(),
        feeding_support_score: bundle.feeding_support_score,
        co_occurrence_score: bundle.co_occurrence_score,
        citation_score: bundle.citation_score,
        conflict_summary,
        effort_sweep,
        removal_projections,
        receipt_sha256: None,
    };
    receipt.receipt_sha256 = Some(sha256_canonical_json(&receipt)?);
    Ok(receipt)
}
