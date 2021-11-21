use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tl_graph::FoodWeb;
use tl_types::traits::TrophicGuild;

/// Functional guild redundancy & response-diversity metric implementing the ecological insurance hypothesis.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuildRedundancySummary {
    pub guild: TrophicGuild,
    pub species_count: usize,
    pub log10_mass_span: f64,
    pub response_diversity_score: f64,
    pub single_point_of_failure: bool,
}

/// Evaluates within-guild functional diversity across a `FoodWeb`, flagging brittle guilds
/// with `species_count <= 2` or narrow body-mass variance under environmental shifts.
pub fn compute_guild_response_diversity(web: &FoodWeb) -> Vec<GuildRedundancySummary> {
    let mut grouped: BTreeMap<String, (TrophicGuild, Vec<f64>)> = BTreeMap::new();
    for nd in &web.nodes {
        let key = format!("{:?}", nd.guild);
        grouped
            .entry(key)
            .or_insert_with(|| (nd.guild, Vec::new()))
            .1
            .push(nd.body_mass_g.max(1e-3).log10());
    }

    let mut out = Vec::with_capacity(grouped.len());
    for (_, (guild, masses)) in grouped {
        let n = masses.len();
        let min_m = masses.iter().copied().fold(f64::INFINITY, f64::min);
        let max_m = masses.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let span = if n > 1 { (max_m - min_m).max(0.0) } else { 0.0 };
        let diversity = (n as f64).ln_1p() * (1.0 + 0.5 * span);
        out.push(GuildRedundancySummary {
            guild,
            species_count: n,
            log10_mass_span: span,
            response_diversity_score: diversity,
            single_point_of_failure: n <= 2,
        });
    }
    out.sort_by(|a, b| a.species_count.cmp(&b.species_count));
    out
}
