use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tl_graph::FoodWeb;
use tl_types::taxonomy::TaxonId;
use tl_types::traits::TrophicGuild;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaxonViabilityScore {
    pub taxon_id: TaxonId,
    pub accepted_name: String,
    pub prey_redundancy_count: usize,
    pub geometric_viability_score: f64,
    pub conservation_tier: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrophicViabilityReport {
    pub web_label: String,
    pub mean_viability: f64,
    pub brittle_specialist_count: usize,
    pub scores: Vec<TaxonViabilityScore>,
}

/// Evaluates Food-Web–aware Taxon Viability combining observation coverage, body-mass scaling,
/// and trophic prey support redundancy.
pub fn assess_trophic_viability(web: &FoodWeb) -> TrophicViabilityReport {
    let mut prey_deg: BTreeMap<usize, usize> = BTreeMap::new();
    for e in &web.edges {
        *prey_deg.entry(e.consumer_idx).or_insert(0) += 1;
    }

    let mut scores = Vec::with_capacity(web.nodes.len());
    let mut brittle = 0usize;
    let mut sum_v = 0.0;

    for (idx, nd) in web.nodes.iter().enumerate() {
        let is_basal = matches!(nd.guild, TrophicGuild::PrimaryProducer);
        let p_deg = *prey_deg.get(&idx).unwrap_or(&0);
        let prey_score = if is_basal {
            1.0
        } else {
            (1.0 - (-0.65 * p_deg as f64).exp()).clamp(0.05, 1.0)
        };
        let obs_score = (1.0 - (-0.15 * nd.observation_count.max(1) as f64).exp()).clamp(0.1, 1.0);
        let mass_penalty = if nd.body_mass_g > 20_000.0 || nd.sensitive {
            0.78
        } else {
            1.0
        };
        let viability = (prey_score * obs_score).sqrt() * mass_penalty;
        sum_v += viability;
        let tier = if !is_basal && p_deg <= 1 {
            brittle += 1;
            "high_vulnerability_specialist"
        } else if viability < 0.65 {
            "moderate_conservation_concern"
        } else {
            "buffered_viable"
        }
        .to_string();

        scores.push(TaxonViabilityScore {
            taxon_id: nd.taxon_id.clone(),
            accepted_name: nd.accepted_name.clone(),
            prey_redundancy_count: p_deg,
            geometric_viability_score: viability,
            conservation_tier: tier,
        });
    }

    scores.sort_by(|a, b| a.geometric_viability_score.total_cmp(&b.geometric_viability_score));
    TrophicViabilityReport {
        web_label: web.label.clone(),
        mean_viability: sum_v / scores.len().max(1) as f64,
        brittle_specialist_count: brittle,
        scores,
    }
}
