use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use tl_ingest::ShardedLedger;
use tl_types::geo::Biome;
use tl_types::provenance::EvidenceChannel;
use tl_types::traits::TrophicGuild;
use tl_types::{LedgerResult, TaxonId};

/// Controls which provenance channels are permitted when constructing a trophic food web.
/// By default only `DirectFeeding` links contribute to trophic edges.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgeLayerFilter {
    DirectFeedingOnly,
    FeedingPlusVerifiedCitations,
    IncludeModelHypotheses,
}

/// Directed weighted food-web edge from consumer (`source`) to resource (`target`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WebEdge {
    pub consumer_idx: usize,
    pub resource_idx: usize,
    pub consumer_id: TaxonId,
    pub resource_id: TaxonId,
    pub weight: f64,
    pub weight_sd: f64,
    pub feeding_records: usize,
    pub citation_records: usize,
    pub co_occurrence_records: usize,
    pub hypothesis_probability: Option<f64>,
}

/// Food-web vertex enriched with functional guild, body mass, and observation counts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WebNode {
    pub index: usize,
    pub taxon_id: TaxonId,
    pub accepted_name: String,
    pub guild: TrophicGuild,
    pub body_mass_g: f64,
    pub sensitive: bool,
    pub isolated: bool,
    pub observation_count: u64,
    pub mean_biomass_g_m2: f64,
}

/// Indexed weighted food web constructed from an auditable ledger slice.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FoodWeb {
    pub label: String,
    pub nodes: Vec<WebNode>,
    pub taxon_to_idx: BTreeMap<TaxonId, usize>,
    pub edges: Vec<WebEdge>,
    /// `diet_matrix[consumer][resource]` = raw interaction weight.
    pub diet_matrix: Vec<Vec<f64>>,
    pub diet_sd_matrix: Vec<Vec<f64>>,
}

impl FoodWeb {
    /// Builds a food web from a sharded ledger, optionally filtering by biome, year window,
    /// and evidence layer policy.
    pub fn from_ledger(
        ledger: &ShardedLedger,
        label: impl Into<String>,
        biome_filter: Option<Biome>,
        year_range: Option<(i32, i32)>,
        layer_filter: EdgeLayerFilter,
    ) -> LedgerResult<Self> {
        // Aggregate per-edge channel records within the requested slice
        struct Agg {
            feeding: f64,
            feeding_n: usize,
            citation: f64,
            citation_n: usize,
            co_occ_n: usize,
        }
        let mut agg_map: BTreeMap<(TaxonId, TaxonId), Agg> = BTreeMap::new();
        let mut involved_taxa: BTreeSet<TaxonId> = BTreeSet::new();

        for rec in &ledger.interactions {
            if let Some(b) = biome_filter {
                if rec.survey.biome != b {
                    continue;
                }
            }
            if let Some((y0, y1)) = year_range {
                if let Some(ts) = &rec.timestamp {
                    if ts.year < y0 || ts.year > y1 {
                        continue;
                    }
                }
            }
            let key = (rec.source_taxon_id.clone(), rec.target_taxon_id.clone());
            let entry = agg_map.entry(key).or_insert(Agg {
                feeding: 0.0,
                feeding_n: 0,
                citation: 0.0,
                citation_n: 0,
                co_occ_n: 0,
            });
            let w = (rec.observed_count as f64).max(1.0);
            match rec.channel {
                EvidenceChannel::DirectFeeding => {
                    if rec.interaction_kind.is_trophic_transfer() {
                        entry.feeding += w;
                        entry.feeding_n += 1;
                    }
                }
                EvidenceChannel::LiteratureCitation => {
                    entry.citation += w;
                    entry.citation_n += 1;
                }
                EvidenceChannel::CoOccurrence => {
                    entry.co_occ_n += 1;
                }
                EvidenceChannel::ModelHypothesis => {}
            }
        }

        // Also include taxa observed in matching biome surveys (preserving isolated nodes!)
        let mut obs_counts: BTreeMap<TaxonId, u64> = BTreeMap::new();
        let mut obs_biomass_sum: BTreeMap<TaxonId, (f64, usize)> = BTreeMap::new();
        for obs in &ledger.observations {
            if let Some(b) = biome_filter {
                if obs.survey.biome != b {
                    continue;
                }
            }
            if let Some((y0, y1)) = year_range {
                if obs.timestamp.year < y0 || obs.timestamp.year > y1 {
                    continue;
                }
            }
            *obs_counts.entry(obs.taxon_id.clone()).or_insert(0) += obs.individual_count;
            if let Some(bm) = obs.biomass_g_m2 {
                let e = obs_biomass_sum.entry(obs.taxon_id.clone()).or_insert((0.0, 0));
                e.0 += bm;
                e.1 += 1;
            }
            involved_taxa.insert(obs.taxon_id.clone());
        }

        // Retain active edges according to layer filter
        let mut active_edges: Vec<((TaxonId, TaxonId), f64, f64, usize, usize, usize)> = Vec::new();
        for ((c, r), a) in agg_map {
            let weight = match layer_filter {
                EdgeLayerFilter::DirectFeedingOnly => a.feeding,
                EdgeLayerFilter::FeedingPlusVerifiedCitations => a.feeding + 0.35 * a.citation,
                EdgeLayerFilter::IncludeModelHypotheses => a.feeding + 0.35 * a.citation,
            };
            if weight > 0.0 {
                involved_taxa.insert(c.clone());
                involved_taxa.insert(r.clone());
                let sd = (0.15 * weight).max(0.25) / ((a.feeding_n + 1) as f64).sqrt();
                active_edges.push(((c, r), weight, sd, a.feeding_n, a.citation_n, a.co_occ_n));
            }
        }

        let mut nodes = Vec::with_capacity(involved_taxa.len());
        let mut taxon_to_idx = BTreeMap::new();
        for (idx, tid) in involved_taxa.into_iter().enumerate() {
            let tnode = ledger.taxonomy.nodes.get(&tid);
            let traits = ledger.traits.get_or_impute(&tid, &ledger.taxonomy);
            let oc = obs_counts.get(&tid).copied().unwrap_or(1);
            let mean_bm = obs_biomass_sum
                .get(&tid)
                .map(|(s, n)| s / (*n as f64))
                .unwrap_or_else(|| (traits.body_mass.as_grams().sqrt()).clamp(0.5, 120.0));
            taxon_to_idx.insert(tid.clone(), idx);
            nodes.push(WebNode {
                index: idx,
                taxon_id: tid.clone(),
                accepted_name: tnode
                    .map(|n| n.accepted_name.clone())
                    .unwrap_or_else(|| tid.as_str().to_string()),
                guild: traits.guild,
                body_mass_g: traits.body_mass.as_grams(),
                sensitive: ledger.taxonomy.is_sensitive(&tid),
                isolated: true,
                observation_count: oc,
                mean_biomass_g_m2: mean_bm,
            });
        }

        let n = nodes.len();
        let mut diet_matrix = vec![vec![0.0; n]; n];
        let mut diet_sd_matrix = vec![vec![0.0; n]; n];
        let mut edges = Vec::with_capacity(active_edges.len());

        for ((c, r), w, sd, fn_cnt, cit_cnt, co_cnt) in active_edges {
            let ci = taxon_to_idx[&c];
            let ri = taxon_to_idx[&r];
            diet_matrix[ci][ri] = w;
            diet_sd_matrix[ci][ri] = sd;
            nodes[ci].isolated = false;
            nodes[ri].isolated = false;
            edges.push(WebEdge {
                consumer_idx: ci,
                resource_idx: ri,
                consumer_id: c,
                resource_id: r,
                weight: w,
                weight_sd: sd,
                feeding_records: fn_cnt,
                citation_records: cit_cnt,
                co_occurrence_records: co_cnt,
                hypothesis_probability: None,
            });
        }

        Ok(Self {
            label: label.into(),
            nodes,
            taxon_to_idx,
            edges,
            diet_matrix,
            diet_sd_matrix,
        })
    }

    /// Constructs a food web directly from node labels and `(consumer, resource, weight, sd)` tuples
    /// for hand-computable oracle and unit tests.
    pub fn from_raw_edges(
        label: impl Into<String>,
        taxon_names: &[&str],
        raw_edges: &[(usize, usize, f64, f64)],
    ) -> Self {
        let n = taxon_names.len();
        let mut nodes: Vec<WebNode> = taxon_names
            .iter()
            .enumerate()
            .map(|(i, name)| WebNode {
                index: i,
                taxon_id: TaxonId(format!("TL:{}", name)),
                accepted_name: (*name).to_string(),
                guild: TrophicGuild::Omnivore,
                body_mass_g: 100.0,
                sensitive: false,
                isolated: true,
                observation_count: 1,
                mean_biomass_g_m2: 10.0,
            })
            .collect();
        let taxon_to_idx: BTreeMap<TaxonId, usize> = nodes
            .iter()
            .map(|node| (node.taxon_id.clone(), node.index))
            .collect();
        let mut diet_matrix = vec![vec![0.0; n]; n];
        let mut diet_sd_matrix = vec![vec![0.0; n]; n];
        let mut edges = Vec::new();
        for &(c, r, w, sd) in raw_edges {
            if c < n && r < n && w > 0.0 {
                diet_matrix[c][r] += w;
                diet_sd_matrix[c][r] = sd;
                nodes[c].isolated = false;
                nodes[r].isolated = false;
                edges.push(WebEdge {
                    consumer_idx: c,
                    resource_idx: r,
                    consumer_id: nodes[c].taxon_id.clone(),
                    resource_id: nodes[r].taxon_id.clone(),
                    weight: diet_matrix[c][r],
                    weight_sd: sd,
                    feeding_records: 1,
                    citation_records: 0,
                    co_occurrence_records: 0,
                    hypothesis_probability: None,
                });
            }
        }
        Self {
            label: label.into(),
            nodes,
            taxon_to_idx,
            edges,
            diet_matrix,
            diet_sd_matrix,
        }
    }

    pub fn species_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn link_count(&self) -> usize {
        self.edges.len()
    }
}
