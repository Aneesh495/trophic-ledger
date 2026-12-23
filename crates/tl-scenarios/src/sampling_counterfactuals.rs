use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use tl_graph::{compute_web_metrics, EdgeLayerFilter, FoodWeb};
use tl_ingest::ShardedLedger;
use tl_taxonomy::TaxonResolver;
use tl_types::geo::Biome;
use tl_types::{LedgerResult, TaxonRank};

/// Structural distortion report quantifying how alternative sampling processes,
/// taxonomic lumping, and common-species dominance alter food-web metrics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SamplingDistortionReport {
    pub baseline_species: usize,
    pub baseline_links: usize,
    pub baseline_connectance: f64,
    pub baseline_modularity: f64,
    pub baseline_max_tl: f64,
    pub genus_lumped_species: usize,
    pub genus_lumped_connectance: f64,
    pub genus_lumped_modularity: f64,
    pub family_lumped_species: usize,
    pub family_lumped_connectance: f64,
    pub common_species_only_connectance: f64,
    pub single_season_summer_connectance: f64,
    pub citation_inflated_connectance: f64,
    pub citation_inflated_max_tl: f64,
}

/// Evaluates robustness of ecological conclusions under:
/// 1. Unresolved taxonomy (rolling species up to Genus and Family ranks)
/// 2. Dominance by common species (retaining top-50% most abundant taxa)
/// 3. Tangled survey seasons (restricting to summer-only snapshots)
/// 4. Provenance mixing (including unverified literature citations as feeding links)
pub fn simulate_sampling_process_distortions(
    ledger: &ShardedLedger,
    biome: Option<Biome>,
) -> LedgerResult<SamplingDistortionReport> {
    let base_web = FoodWeb::from_ledger(
        ledger,
        "baseline-species",
        biome,
        None,
        EdgeLayerFilter::DirectFeedingOnly,
    )?;
    let base_m = compute_web_metrics(&base_web)?;

    let cit_web = FoodWeb::from_ledger(
        ledger,
        "citation-inflated",
        biome,
        None,
        EdgeLayerFilter::FeedingPlusVerifiedCitations,
    )?;
    let cit_m = compute_web_metrics(&cit_web)?;

    // Taxonomic lumping at Genus and Family levels
    let resolver = TaxonResolver::new(ledger.taxonomy.clone(), Default::default());
    let (genus_sp, genus_conn, genus_mod) = lumped_web_metrics(&base_web, &resolver, TaxonRank::Genus)?;
    let (fam_sp, fam_conn, _) = lumped_web_metrics(&base_web, &resolver, TaxonRank::Family)?;

    // Dominance by common species (keep top 60% by observation_count)
    let mut counts: Vec<u64> = base_web.nodes.iter().map(|n| n.observation_count).collect();
    counts.sort_unstable();
    let cutoff = counts.get(counts.len() / 3).copied().unwrap_or(0);
    let common_taxa: BTreeSet<usize> = base_web
        .nodes
        .iter()
        .filter(|n| n.observation_count >= cutoff)
        .map(|n| n.index)
        .collect();
    let common_conn = subweb_connectance(&base_web, &common_taxa);

    // Tangled single-season (summer-only) web
    let mut summer_ledger = ledger.clone();
    summer_ledger
        .interactions
        .retain(|r| r.survey.season == "summer");
    let summer_web = FoodWeb::from_ledger(
        &summer_ledger,
        "summer-only",
        biome,
        None,
        EdgeLayerFilter::DirectFeedingOnly,
    )?;
    let summer_m = compute_web_metrics(&summer_web)?;

    Ok(SamplingDistortionReport {
        baseline_species: base_m.species_count,
        baseline_links: base_m.link_count,
        baseline_connectance: base_m.directed_connectance,
        baseline_modularity: base_m.modularity_q,
        baseline_max_tl: base_m.max_trophic_level,
        genus_lumped_species: genus_sp,
        genus_lumped_connectance: genus_conn,
        genus_lumped_modularity: genus_mod,
        family_lumped_species: fam_sp,
        family_lumped_connectance: fam_conn,
        common_species_only_connectance: common_conn,
        single_season_summer_connectance: summer_m.directed_connectance,
        citation_inflated_connectance: cit_m.directed_connectance,
        citation_inflated_max_tl: cit_m.max_trophic_level,
    })
}

fn lumped_web_metrics(
    web: &FoodWeb,
    resolver: &TaxonResolver,
    rank: TaxonRank,
) -> LedgerResult<(usize, f64, f64)> {
    let mut groups: BTreeMap<String, usize> = BTreeMap::new();
    let mut node_to_group = vec![0usize; web.species_count()];
    for (i, nd) in web.nodes.iter().enumerate() {
        let label = resolver.lump_to_rank(&nd.taxon_id, rank);
        let next = groups.len();
        let gid = *groups.entry(label).or_insert(next);
        node_to_group[i] = gid;
    }
    let mut group_names: Vec<String> = vec![String::new(); groups.len()];
    for (name, gid) in groups {
        group_names[gid] = name;
    }
    let name_refs: Vec<&str> = group_names.iter().map(|s| s.as_str()).collect();
    let mut raw_edges = Vec::new();
    for e in &web.edges {
        let gc = node_to_group[e.consumer_idx];
        let gr = node_to_group[e.resource_idx];
        if gc != gr {
            raw_edges.push((gc, gr, e.weight, e.weight_sd));
        }
    }
    let lumped = FoodWeb::from_raw_edges("lumped", &name_refs, &raw_edges);
    let m = compute_web_metrics(&lumped)?;
    Ok((m.species_count, m.directed_connectance, m.modularity_q))
}

fn subweb_connectance(web: &FoodWeb, keep: &BTreeSet<usize>) -> f64 {
    let s = keep.len();
    if s == 0 {
        return 0.0;
    }
    let links = web
        .edges
        .iter()
        .filter(|e| keep.contains(&e.consumer_idx) && keep.contains(&e.resource_idx))
        .count();
    (links as f64) / ((s * s) as f64)
}
