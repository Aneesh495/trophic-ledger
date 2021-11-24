use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tl_graph::FoodWeb;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuildEdgeBucket {
    pub consumer_guild: String,
    pub resource_guild: String,
    pub link_count: usize,
    pub total_weight: f64,
    pub mean_weight: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuildTransferReport {
    pub web_label: String,
    pub guild_buckets: Vec<GuildEdgeBucket>,
}

/// Aggregates species-level feeding links into coarse functional-guild transition blocks
/// (e.g. `Carnivore -> Herbivore`) for cross-biome metaweb transfer comparisons.
pub fn build_guild_flux_transfer_matrix(web: &FoodWeb) -> GuildTransferReport {
    let mut map: BTreeMap<(String, String), (usize, f64)> = BTreeMap::new();
    for e in &web.edges {
        let cg = format!("{:?}", web.nodes[e.consumer_idx].guild);
        let rg = format!("{:?}", web.nodes[e.resource_idx].guild);
        let entry = map.entry((cg, rg)).or_insert((0, 0.0));
        entry.0 += 1;
        entry.1 += e.weight.max(0.0);
    }
    let mut buckets: Vec<GuildEdgeBucket> = map
        .into_iter()
        .map(|((cg, rg), (cnt, wt))| GuildEdgeBucket {
            consumer_guild: cg,
            resource_guild: rg,
            link_count: cnt,
            total_weight: wt,
            mean_weight: wt / cnt.max(1) as f64,
        })
        .collect();
    buckets.sort_by(|a, b| b.link_count.cmp(&a.link_count));
    GuildTransferReport {
        web_label: web.label.clone(),
        guild_buckets: buckets,
    }
}
