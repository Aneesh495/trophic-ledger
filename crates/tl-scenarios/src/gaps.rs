use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use tl_ingest::ShardedLedger;
use tl_types::geo::GeneralizedLocation;
use tl_types::provenance::EvidenceChannel;
use tl_types::{LedgerResult, TaxonId};

/// Spatially aggregated atlas cell highlighting observation gaps between co-occurrence/citations
/// and confirmed direct feeding observations (respecting sensitive-species coarsening).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ObservationGapCell {
    pub grid_id: String,
    pub biome: String,
    pub center_lat: f64,
    pub center_lon: f64,
    pub resolution_deg: f64,
    pub generalized_for_sensitivity: bool,
    pub observation_count: usize,
    pub direct_feeding_count: usize,
    pub citation_only_count: usize,
    pub co_occurrence_only_count: usize,
    pub gap_priority_score: f64,
}

/// Identifies under-sampled geographic cells where species co-occur or legacy literature
/// asserts associations without recent direct feeding evidence.
pub fn compute_observation_gaps(ledger: &ShardedLedger) -> LedgerResult<Vec<ObservationGapCell>> {
    let mut cells: BTreeMap<String, CellAcc> = BTreeMap::new();

    for obs in &ledger.observations {
        if let Some(loc) = &obs.survey.location {
            let acc = entry_for_loc(&mut cells, loc, format!("{:?}", obs.survey.biome));
            acc.obs_cnt += 1;
            acc.taxa.insert(obs.taxon_id.clone());
        }
    }

    for rec in &ledger.interactions {
        if let Some(loc) = &rec.survey.location {
            let acc = entry_for_loc(&mut cells, loc, format!("{:?}", rec.survey.biome));
            acc.taxa.insert(rec.source_taxon_id.clone());
            acc.taxa.insert(rec.target_taxon_id.clone());
            match rec.channel {
                EvidenceChannel::DirectFeeding => acc.feeding_cnt += 1,
                EvidenceChannel::LiteratureCitation => acc.cit_cnt += 1,
                EvidenceChannel::CoOccurrence => acc.co_cnt += 1,
                EvidenceChannel::ModelHypothesis => {}
            }
        }
    }

    let mut out: Vec<ObservationGapCell> = cells
        .into_iter()
        .map(|(grid_id, acc)| {
            // High priority when taxa richness/co-occurrence/legacy citations are high relative to direct feeding
            let unverified = (acc.cit_cnt + acc.co_cnt) as f64;
            let richness = acc.taxa.len() as f64;
            let gap_priority_score = ((richness * 0.4 + unverified * 1.2 + (acc.obs_cnt as f64).ln_1p())
                / (1.0 + acc.feeding_cnt as f64))
                .clamp(0.0, 25.0);
            ObservationGapCell {
                grid_id,
                biome: acc.biome,
                center_lat: acc.lat,
                center_lon: acc.lon,
                resolution_deg: acc.res,
                generalized_for_sensitivity: acc.generalized,
                observation_count: acc.obs_cnt,
                direct_feeding_count: acc.feeding_cnt,
                citation_only_count: acc.cit_cnt,
                co_occurrence_only_count: acc.co_cnt,
                gap_priority_score,
            }
        })
        .collect();

    out.sort_by(|a, b| {
        b.gap_priority_score
            .partial_cmp(&a.gap_priority_score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    Ok(out)
}

fn entry_for_loc<'a>(
    cells: &'a mut BTreeMap<String, CellAcc>,
    loc: &GeneralizedLocation,
    biome: String,
) -> &'a mut CellAcc {
    cells.entry(loc.grid_id.clone()).or_insert_with(|| CellAcc {
        biome,
        lat: loc.cell_center_lat,
        lon: loc.cell_center_lon,
        res: loc.resolution_deg,
        generalized: loc.generalized,
        obs_cnt: 0,
        feeding_cnt: 0,
        cit_cnt: 0,
        co_cnt: 0,
        taxa: BTreeSet::new(),
    })
}

struct CellAcc {
    biome: String,
    lat: f64,
    lon: f64,
    res: f64,
    generalized: bool,
    obs_cnt: usize,
    feeding_cnt: usize,
    cit_cnt: usize,
    co_cnt: usize,
    taxa: BTreeSet<TaxonId>,
}
