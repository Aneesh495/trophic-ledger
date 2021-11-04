use crate::export::{export_web_csv, export_web_graphml, export_web_json};
use crate::state::{AtlasState, AtlasSummaryPayload, DemoRunRequest, ScenarioRunRequest};
use serde::Serialize;
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::io::Read;
use std::path::Path;
use std::sync::Arc;
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};
use tl_diagnostics::{
    audit_ledger_completeness, compute_keystoneness_and_cascades, compute_ulanowicz_ena_indices,
    solve_energetic_fluxweb, FluxWebNodeInput,
};
use tl_dynamics::{sweep_enrichment_bifurcation, DynamicsParameters};
use tl_features::{extract_pair_features, CandidatePair, PairLabel, FEATURE_DIM};
use tl_graph::{
    analyze_ecological_flows, compare_web_to_null_ensemble, compute_trophic_incoherence,
    compute_trophic_levels_with_uncertainty, compute_web_metrics, EdgeLayerFilter, FoodWeb,
    NullModelKind,
};
use tl_isotopes::{
    build_isotope_hypothesis_bundle, compute_layman_niche_metrics,
    default_reference_isotope_library, solve_bayesian_diet_mixture, IsotopeMixingConfig,
    SourceIsotopeDistribution, TrophicDiscriminationFactor,
};
use tl_scenarios::{
    replay_ecosystem_across_eras, run_conflicting_edge_demonstration, run_counterfactual_campaign,
    simulate_sampling_process_distortions, ScenarioIntervention,
};
use tl_sim::{
    simulate_adaptive_rewiring, simulate_metacommunity, MetacommunityConfig, MetacommunityPatch,
};
use tl_spatial::{compute_effort_kde_surface, compute_getis_ord_hotspots, DiscreteGridIndex};
use tl_timeseries::{
    compare_epoch_webs, compute_phenological_mismatch, PhenologyObservation,
};
use tl_verify::audit_ledger_provenance;
use tl_taxonomy::{build_taxon_tree, TaxonResolver};
use tl_types::geo::{Biome, SensitivityTier};
use tl_types::traits::{MetabolicGroup, TrophicGuild};
use tl_types::provenance::EvidenceChannel;
use tl_types::{LedgerError, LedgerResult, TaxonId};

/// Starts the Trophic Ledger Atlas HTTP server on `127.0.0.1:{port}` and handles requests
/// until terminated (or `max_requests` if specified for embedded tests).
pub fn serve_atlas(state: AtlasState, port: u16, max_requests: Option<usize>) -> LedgerResult<()> {
    let addr = format!("127.0.0.1:{}", port);
    let server = Server::http(&addr).map_err(|e| LedgerError::StorageIoError {
        path: addr.clone(),
        reason: e.to_string(),
    })?;
    let shared = Arc::new(state);
    let mut handled = 0usize;

    for req in server.incoming_requests() {
        handle_request(&shared, req);
        handled += 1;
        if let Some(cap) = max_requests {
            if handled >= cap {
                break;
            }
        }
    }
    Ok(())
}

/// Dispatches a single HTTP request against the domain core or static frontend dist.
pub fn handle_request(state: &AtlasState, mut req: Request) {
    let full_url = req.url().to_string();
    let (path, query_str) = match full_url.split_once('?') {
        Some((p, q)) => (p, q),
        None => (full_url.as_str(), ""),
    };
    let params = parse_query(query_str);

    if req.method() == &Method::Options {
        let _ = req.respond(with_cors(
            Response::from_data(Vec::new()).with_status_code(StatusCode(204)),
        ));
        return;
    }

    let result: LedgerResult<Response<std::io::Cursor<Vec<u8>>>> = match (req.method(), path) {
        (&Method::Get, "/api/health") => json_ok(&serde_json::json!({
            "status": "ok",
            "schema_version": "trophic-atlas-api/v1",
            "interactions": state.ledger.interactions.len(),
            "observations": state.ledger.observations.len(),
            "taxa": state.ledger.taxonomy.nodes.len(),
        })),
        (&Method::Get, "/api/atlas/summary") => {
            let payload = AtlasSummaryPayload {
                schema_version: "trophic-atlas-api/v1".to_string(),
                corpus_summary: state.ledger.summarize(0),
                available_biomes: state.available_biomes.clone(),
                era_bounds: (1975, 2026),
                edge_bundle_count: state.ledger.edge_bundles.len(),
                taxon_count: state.ledger.taxonomy.nodes.len(),
            };
            json_ok(&payload)
        }
        (&Method::Get, "/api/taxa/tree") => {
            let mut counts: HashMap<TaxonId, usize> = HashMap::new();
            for rec in &state.ledger.interactions {
                *counts.entry(rec.source_taxon_id.clone()).or_insert(0) += 1;
                *counts.entry(rec.target_taxon_id.clone()).or_insert(0) += 1;
            }
            let tree = build_taxon_tree(&state.ledger.taxonomy, &counts);
            json_ok(&tree)
        }
        (&Method::Get, "/api/taxa/resolve") => {
            let name = params.get("name").map(|s| s.as_str()).unwrap_or("");
            let year = params.get("year").and_then(|s| s.parse::<i32>().ok());
            let kingdom = params.get("kingdom").map(|s| s.as_str());
            let resolver = TaxonResolver::new(state.ledger.taxonomy.clone(), Default::default());
            let outcome = resolver.resolve(name, year, kingdom);
            json_ok(&outcome)
        }
        (&Method::Get, "/api/web/graph") => handle_web_graph(state, &params),
        (&Method::Get, "/api/web/null_models") => handle_null_models(state, &params),
        (&Method::Get, "/api/web/ena") => handle_ena(state, &params),
        (&Method::Get, "/api/web/incoherence") => handle_incoherence(state, &params),
        (&Method::Get, "/api/dynamics/bifurcation") => handle_bifurcation(state, &params),
        (&Method::Get, "/api/sim/metacommunity") => handle_metacommunity(state, &params),
        (&Method::Get, "/api/sim/rewiring") => handle_rewiring(state, &params),
        (&Method::Get, "/api/spatial/hotspots") => handle_spatial_hotspots(state, &params),
        (&Method::Get, "/api/isotopes/solve") => handle_isotope_solve(&params),
        (&Method::Get, "/api/timeseries/mismatch") => handle_timeseries_mismatch(state, &params),
        (&Method::Get, "/api/fluxweb/analyze") => handle_fluxweb_analyze(state, &params),
        (&Method::Get, "/api/audit/report") => handle_audit_report(state),
        (&Method::Get, "/api/edge/compare") => handle_edge_compare(state, &params),
        (&Method::Get, "/api/scenarios/replay") => handle_replay(state, &params),
        (&Method::Get, "/api/scenarios/distortions") => handle_distortions(state, &params),
        (&Method::Get, "/api/provenance/audit") => {
            audit_ledger_provenance(&state.ledger).and_then(|report| json_ok(&report))
        }
        (&Method::Get, "/api/edge/attribution") => handle_edge_attribution(state, &params),
        (&Method::Get, "/api/atlas/gaps") => json_ok(&state.observation_gaps),
        (&Method::Get, "/api/benchmark/summary") => json_ok(&serde_json::json!({
            "sampling": state.benchmark.sampling,
            "seeds": state.benchmark.seeds,
            "aggregates": state.benchmark.aggregates,
            "entries": state.benchmark.entries,
        })),
        (&Method::Get, "/api/interactions") => {
            let limit = params
                .get("limit")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(100)
                .min(500);
            let channel_filter = params.get("channel").map(|s| s.to_ascii_lowercase());
            let slice: Vec<_> = state
                .ledger
                .interactions
                .iter()
                .filter(|r| {
                    channel_filter
                        .as_ref()
                        .map(|cf| format!("{:?}", r.channel).to_ascii_lowercase().contains(cf))
                        .unwrap_or(true)
                })
                .take(limit)
                .collect();
            json_ok(&slice)
        }
        (&Method::Get, "/api/export") => handle_export(state, &params),
        (&Method::Post, "/api/scenarios/run") => handle_scenarios_post(state, &mut req),
        (&Method::Post, "/api/demonstration/run") => handle_demo_post(state, &mut req),
        (&Method::Get, _) => Ok(serve_static_asset(state.web_dist_dir.as_deref(), path)),
        _ => json_err(StatusCode(404), "not_found", "unknown endpoint"),
    };

    let resp = match result {
        Ok(r) => r,
        Err(err) => {
            let status = match err.code() {
                tl_types::ErrorCode::NotFound => StatusCode(404),
                tl_types::ErrorCode::InvalidConfigValue
                | tl_types::ErrorCode::InvalidConfigVersion => StatusCode(400),
                _ => StatusCode(500),
            };
            json_err(status, &format!("{:?}", err.code()), &err.to_string())
                .unwrap_or_else(|_| Response::from_string("internal error").with_status_code(500))
        }
    };
    let _ = req.respond(with_cors(resp));
}

fn handle_web_graph(
    state: &AtlasState,
    params: &HashMap<String, String>,
) -> LedgerResult<Response<std::io::Cursor<Vec<u8>>>> {
    let biome = params.get("biome").and_then(|s| parse_biome_param(s));
    let y0 = params
        .get("year_min")
        .and_then(|s| s.parse::<i32>().ok())
        .unwrap_or(1970);
    let y1 = params
        .get("year_max")
        .and_then(|s| s.parse::<i32>().ok())
        .unwrap_or(2030);
    let layer = match params.get("layer").map(|s| s.as_str()) {
        Some("feeding_plus_citations") => EdgeLayerFilter::FeedingPlusVerifiedCitations,
        Some("include_hypotheses") => EdgeLayerFilter::IncludeModelHypotheses,
        _ => EdgeLayerFilter::DirectFeedingOnly,
    };

    let mut web = FoodWeb::from_ledger(
        &state.ledger,
        biome
            .map(|b| format!("{:?}", b))
            .unwrap_or_else(|| "AllBiomes".to_string()),
        biome,
        Some((y0, y1)),
        layer,
    )?;

    // Attach trained relation predictor probability onto active edges if available
    if let Some(model) = &state.inference_model {
        let train_pos: BTreeSet<(TaxonId, TaxonId)> = state
            .ledger
            .interactions
            .iter()
            .filter(|r| r.channel == EvidenceChannel::DirectFeeding)
            .map(|r| (r.source_taxon_id.clone(), r.target_taxon_id.clone()))
            .collect();
        let pairs: Vec<CandidatePair> = web
            .edges
            .iter()
            .map(|e| CandidatePair {
                consumer_id: e.consumer_id.clone(),
                resource_id: e.resource_id.clone(),
                label: PairLabel::ObservedPositive,
                survey_fold: "atlas-view".to_string(),
                realm: biome.map(|b| b.realm().to_string()).unwrap_or_else(|| "all".into()),
                consumer_family: "Unknown".to_string(),
                consumer_coverage_obs: web.nodes[e.consumer_idx].observation_count,
                resource_coverage_obs: web.nodes[e.resource_idx].observation_count,
                propensity_weight: 1.0,
                effort_hours_joint: 16.0,
            })
            .collect();
        if !pairs.is_empty() {
            let mat = extract_pair_features(&state.ledger, &pairs, &train_pos)?;
            for (idx, row) in mat.rows.iter().enumerate() {
                let mut x = [0.0; FEATURE_DIM];
                for f in 0..FEATURE_DIM {
                    x[f] = (row[f] - model.feature_means[f]) / model.feature_stds[f].max(1e-6);
                }
                web.edges[idx].hypothesis_probability = Some(model.predict_proba(&x));
            }
        }
    }

    let metrics = compute_web_metrics(&web)?;
    let trophic_levels = compute_trophic_levels_with_uncertainty(&web, 24, 42)?;
    json_ok(&serde_json::json!({
        "label": web.label,
        "metrics": metrics,
        "trophic_levels": trophic_levels,
        "nodes": web.nodes,
        "edges": web.edges,
    }))
}

fn handle_null_models(
    state: &AtlasState,
    params: &HashMap<String, String>,
) -> LedgerResult<Response<std::io::Cursor<Vec<u8>>>> {
    let biome = params.get("biome").and_then(|s| parse_biome_param(s));
    let web = FoodWeb::from_ledger(
        &state.ledger,
        biome
            .map(|b| format!("{:?}", b))
            .unwrap_or_else(|| "AllBiomes".to_string()),
        biome,
        None,
        EdgeLayerFilter::DirectFeedingOnly,
    )?;
    let niche = compare_web_to_null_ensemble(&web, NullModelKind::NicheModel, 15, 42)?;
    let config = compare_web_to_null_ensemble(&web, NullModelKind::DegreePreservingConfig, 15, 42)?;
    json_ok(&serde_json::json!({ "niche": niche, "degree_preserving": config }))
}

fn handle_ena(
    state: &AtlasState,
    params: &HashMap<String, String>,
) -> LedgerResult<Response<std::io::Cursor<Vec<u8>>>> {
    let biome = params.get("biome").and_then(|s| parse_biome_param(s));
    let web = FoodWeb::from_ledger(
        &state.ledger,
        biome
            .map(|b| format!("{:?}", b))
            .unwrap_or_else(|| "AllBiomes".to_string()),
        biome,
        None,
        EdgeLayerFilter::DirectFeedingOnly,
    )?;
    let report = analyze_ecological_flows(&web)?;
    json_ok(&report)
}

fn handle_replay(
    state: &AtlasState,
    params: &HashMap<String, String>,
) -> LedgerResult<Response<std::io::Cursor<Vec<u8>>>> {
    let biome = params.get("biome").and_then(|s| parse_biome_param(s));
    let report = replay_ecosystem_across_eras(&state.ledger, biome)?;
    json_ok(&report)
}

fn handle_distortions(
    state: &AtlasState,
    params: &HashMap<String, String>,
) -> LedgerResult<Response<std::io::Cursor<Vec<u8>>>> {
    let biome = params.get("biome").and_then(|s| parse_biome_param(s));
    let report = simulate_sampling_process_distortions(&state.ledger, biome)?;
    json_ok(&report)
}

fn handle_incoherence(
    state: &AtlasState,
    params: &HashMap<String, String>,
) -> LedgerResult<Response<std::io::Cursor<Vec<u8>>>> {
    let biome = params.get("biome").and_then(|s| parse_biome_param(s));
    let web = FoodWeb::from_ledger(
        &state.ledger,
        biome
            .map(|b| format!("{:?}", b))
            .unwrap_or_else(|| "AllBiomes".to_string()),
        biome,
        None,
        EdgeLayerFilter::DirectFeedingOnly,
    )?;
    let report = compute_trophic_incoherence(&web)?;
    json_ok(&report)
}

fn handle_bifurcation(
    state: &AtlasState,
    params: &HashMap<String, String>,
) -> LedgerResult<Response<std::io::Cursor<Vec<u8>>>> {
    let biome = params.get("biome").and_then(|s| parse_biome_param(s));
    let web = FoodWeb::from_ledger(
        &state.ledger,
        biome
            .map(|b| format!("{:?}", b))
            .unwrap_or_else(|| "AllBiomes".to_string()),
        biome,
        None,
        EdgeLayerFilter::DirectFeedingOnly,
    )?;
    let k_vals = [25.0, 50.0, 80.0, 120.0, 175.0, 240.0];
    let report = sweep_enrichment_bifurcation(&web, &DynamicsParameters::default(), &k_vals)?;
    json_ok(&report)
}

fn handle_metacommunity(
    state: &AtlasState,
    params: &HashMap<String, String>,
) -> LedgerResult<Response<std::io::Cursor<Vec<u8>>>> {
    let biome = params.get("biome").and_then(|s| parse_biome_param(s));
    let web = FoodWeb::from_ledger(
        &state.ledger,
        biome
            .map(|b| format!("{:?}", b))
            .unwrap_or_else(|| "AllBiomes".to_string()),
        biome,
        None,
        EdgeLayerFilter::DirectFeedingOnly,
    )?;
    let patches = vec![
        MetacommunityPatch {
            patch_id: "CoreRefuge".into(),
            lat: 44.6,
            lon: -110.5,
            habitat_quality: 1.25,
            dispersal_barrier: false,
        },
        MetacommunityPatch {
            patch_id: "BufferCorridor".into(),
            lat: 44.8,
            lon: -110.2,
            habitat_quality: 0.90,
            dispersal_barrier: false,
        },
        MetacommunityPatch {
            patch_id: "FragmentedEdge".into(),
            lat: 45.1,
            lon: -109.7,
            habitat_quality: 0.55,
            dispersal_barrier: false,
        },
    ];
    let disp: Vec<f64> = web
        .nodes
        .iter()
        .map(|nd| state.ledger.traits.get_or_impute(&nd.taxon_id, &state.ledger.taxonomy).dispersal_km)
        .collect();
    let report = simulate_metacommunity(&web, &patches, &disp, &MetacommunityConfig::default())?;
    json_ok(&report)
}

fn handle_rewiring(
    state: &AtlasState,
    params: &HashMap<String, String>,
) -> LedgerResult<Response<std::io::Cursor<Vec<u8>>>> {
    let biome = params.get("biome").and_then(|s| parse_biome_param(s));
    let web = FoodWeb::from_ledger(
        &state.ledger,
        biome
            .map(|b| format!("{:?}", b))
            .unwrap_or_else(|| "AllBiomes".to_string()),
        biome,
        None,
        EdgeLayerFilter::DirectFeedingOnly,
    )?;
    let report = simulate_adaptive_rewiring(&web, &DynamicsParameters::default(), 0.45)?;
    json_ok(&report)
}

fn handle_spatial_hotspots(
    state: &AtlasState,
    params: &HashMap<String, String>,
) -> LedgerResult<Response<std::io::Cursor<Vec<u8>>>> {
    let bw = params
        .get("bandwidth_km")
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(650.0);
    let mut index = DiscreteGridIndex::new();
    for obs in &state.ledger.observations {
        if let Some(loc) = &obs.survey.location {
            let sens = matches!(
                loc.sensitivity_tier,
                SensitivityTier::Sensitive | SensitivityTier::CriticallyProtected
            );
            index.insert_observation(loc, &obs.taxon_id, obs.survey.biome, obs.survey.effort_hours, sens);
        }
    }
    for rec in &state.ledger.interactions {
        if let Some(loc) = &rec.survey.location {
            let sens = matches!(
                loc.sensitivity_tier,
                SensitivityTier::Sensitive | SensitivityTier::CriticallyProtected
            );
            index.insert_observation(
                loc,
                &rec.source_taxon_id,
                rec.survey.biome,
                rec.survey.effort_hours,
                sens,
            );
        }
    }
    let cells = index.summarize_cells();
    if cells.len() < 3 {
        return json_ok(&serde_json::json!({
            "cell_count": cells.len(),
            "cells": cells,
            "hotspots": null,
            "effort_surface": null,
        }));
    }
    let hotspots = compute_getis_ord_hotspots(&cells, bw, |c| c.total_effort_hours)?;
    let surface = compute_effort_kde_surface(&cells, bw);
    json_ok(&serde_json::json!({
        "cell_count": cells.len(),
        "hotspots": hotspots,
        "effort_surface": surface,
    }))
}

fn handle_isotope_solve(
    params: &HashMap<String, String>,
) -> LedgerResult<Response<std::io::Cursor<Vec<u8>>>> {
    let consumer = params
        .get("consumer")
        .cloned()
        .unwrap_or_else(|| "TL:Vulpes_vulpes".to_string());
    let obs_c = params
        .get("d13c")
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(-25.1);
    let obs_n = params
        .get("d15n")
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(8.05);
    let lib = default_reference_isotope_library();
    let layman = compute_layman_niche_metrics(&lib);
    let prey = vec![
        SourceIsotopeDistribution {
            prey_taxon_id: TaxonId("TL:Odocoileus_hemionus".into()),
            prey_label: "Odocoileus hemionus (carrion/fawn)".into(),
            d13c_mean: -26.8,
            d13c_sd: 0.35,
            d15n_mean: 4.5,
            d15n_sd: 0.40,
            d34s_mean: Some(4.2),
            d34s_sd: Some(0.30),
            c_conc_pct: 45.0,
            n_conc_pct: 14.0,
        },
        SourceIsotopeDistribution {
            prey_taxon_id: TaxonId("TL:Myodes_rutilus".into()),
            prey_label: "Myodes rutilus".into(),
            d13c_mean: -24.1,
            d13c_sd: 0.35,
            d15n_mean: 5.0,
            d15n_sd: 0.40,
            d34s_mean: Some(5.0),
            d34s_sd: Some(0.30),
            c_conc_pct: 45.0,
            n_conc_pct: 14.0,
        },
        SourceIsotopeDistribution {
            prey_taxon_id: TaxonId("TL:Lepus_americanus".into()),
            prey_label: "Lepus americanus".into(),
            d13c_mean: -27.4,
            d13c_sd: 0.35,
            d15n_mean: 4.0,
            d15n_sd: 0.40,
            d34s_mean: Some(4.0),
            d34s_sd: Some(0.30),
            c_conc_pct: 45.0,
            n_conc_pct: 14.0,
        },
    ];
    let posterior = solve_bayesian_diet_mixture(
        TaxonId(consumer),
        obs_c,
        obs_n,
        None,
        &prey,
        &TrophicDiscriminationFactor::default(),
        &IsotopeMixingConfig::default(),
    )?;
    let bridge = build_isotope_hypothesis_bundle(&posterior, Biome::TerrestrialForest, "atlas-isotope", 0.08);
    json_ok(&serde_json::json!({
        "posterior": posterior,
        "layman_niche": layman,
        "provenance_bridge": bridge,
    }))
}

fn handle_timeseries_mismatch(
    state: &AtlasState,
    params: &HashMap<String, String>,
) -> LedgerResult<Response<std::io::Cursor<Vec<u8>>>> {
    let biome = params
        .get("biome")
        .and_then(|s| parse_biome_param(s))
        .unwrap_or(Biome::TerrestrialForest);
    let cutoff = params
        .get("cutoff_year")
        .and_then(|s| s.parse::<i32>().ok())
        .unwrap_or(2005);
    let epoch_shift = compare_epoch_webs(&state.ledger.interactions, biome, cutoff);
    let con = TaxonId("TL:Vulpes_vulpes".into());
    let res = TaxonId("TL:Lepus_americanus".into());
    let mut pheno_obs = Vec::new();
    for yr in 2000..=2022 {
        let dt = (yr - 2000) as f64;
        pheno_obs.push(PhenologyObservation {
            taxon_id: res.clone(),
            year: yr,
            day_of_year: 142.0 - 0.45 * dt,
            abundance_weight: 8.0,
            spring_temp_anomaly_c: Some(0.038 * dt),
        });
        pheno_obs.push(PhenologyObservation {
            taxon_id: con.clone(),
            year: yr,
            day_of_year: 144.0 - 0.14 * dt,
            abundance_weight: 5.0,
            spring_temp_anomaly_c: Some(0.038 * dt),
        });
    }
    let pheno = compute_phenological_mismatch(con, res, &pheno_obs, 9.0, 7.0)?;
    json_ok(&serde_json::json!({
        "epoch_shift": epoch_shift,
        "phenology_mismatch": pheno,
    }))
}

fn handle_fluxweb_analyze(
    state: &AtlasState,
    params: &HashMap<String, String>,
) -> LedgerResult<Response<std::io::Cursor<Vec<u8>>>> {
    let biome = params.get("biome").and_then(|s| parse_biome_param(s));
    let web = FoodWeb::from_ledger(
        &state.ledger,
        biome
            .map(|b| format!("{:?}", b))
            .unwrap_or_else(|| "AllBiomes".to_string()),
        biome,
        None,
        EdgeLayerFilter::DirectFeedingOnly,
    )?;
    let mut incoming: std::collections::BTreeSet<TaxonId> = std::collections::BTreeSet::new();
    for e in &web.edges {
        incoming.insert(e.consumer_id.clone());
    }
    let nodes: Vec<FluxWebNodeInput> = web
        .nodes
        .iter()
        .map(|nd| {
            let traits = state
                .ledger
                .traits
                .get_or_impute(&nd.taxon_id, &state.ledger.taxonomy);
            let is_basal = !incoming.contains(&nd.taxon_id)
                || matches!(nd.guild, TrophicGuild::PrimaryProducer);
            FluxWebNodeInput {
                taxon_id: nd.taxon_id.clone(),
                biomass_g_m2: if is_basal { 85.0 } else { 8.0 },
                body_mass_g: traits.body_mass.0.max(0.05),
                is_basal,
                ectotherm: !matches!(traits.metabolic_group, MetabolicGroup::Endotherm),
                efficiency_assimilation: if is_basal {
                    0.45
                } else {
                    traits.metabolic_group.baseline_assimilation().0
                },
            }
        })
        .collect();
    let prefs: Vec<(TaxonId, TaxonId, f64)> = web
        .edges
        .iter()
        .map(|e| (e.consumer_id.clone(), e.resource_id.clone(), e.weight.max(0.1)))
        .collect();
    let flux = solve_energetic_fluxweb(&nodes, &prefs)?;
    let ena = compute_ulanowicz_ena_indices(&flux.edges);
    let bio_map: std::collections::BTreeMap<TaxonId, f64> = nodes
        .iter()
        .map(|n| (n.taxon_id.clone(), n.biomass_g_m2))
        .collect();
    let cascades = compute_keystoneness_and_cascades(&bio_map, &flux.edges);
    json_ok(&serde_json::json!({
        "fluxweb": flux,
        "ulanowicz_ena": ena,
        "keystoneness": cascades,
    }))
}

fn handle_audit_report(
    state: &AtlasState,
) -> LedgerResult<Response<std::io::Cursor<Vec<u8>>>> {
    let completeness = audit_ledger_completeness(&state.ledger.interactions);
    let provenance = audit_ledger_provenance(&state.ledger)?;
    json_ok(&serde_json::json!({
        "completeness": completeness,
        "provenance": provenance,
    }))
}

fn handle_edge_compare(
    state: &AtlasState,
    params: &HashMap<String, String>,
) -> LedgerResult<Response<std::io::Cursor<Vec<u8>>>> {
    let edges_raw = params
        .get("edges")
        .cloned()
        .unwrap_or_else(|| "TL:Vulpes_vulpes->TL:Odocoileus_hemionus,TL:Canis_lupus->TL:Cervus_canadensis".into());
    let mut bundles = Vec::new();
    for key in edges_raw.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).take(12) {
        if let Some(b) = state.ledger.edge_bundles.get(key) {
            bundles.push(b);
        }
    }
    json_ok(&serde_json::json!({ "bundles": bundles }))
}

fn handle_edge_attribution(
    state: &AtlasState,
    params: &HashMap<String, String>,
) -> LedgerResult<Response<std::io::Cursor<Vec<u8>>>> {
    let consumer = params
        .get("consumer")
        .cloned()
        .unwrap_or_else(|| "TL:Vulpes_vulpes".to_string());
    let resource = params
        .get("resource")
        .cloned()
        .unwrap_or_else(|| "TL:Odocoileus_hemionus".to_string());
    let key = format!("{}->{}", consumer, resource);
    let bundle = state
        .ledger
        .edge_bundles
        .get(&key)
        .ok_or_else(|| LedgerError::NotFound(format!("edge {}", key)))?;

    let mut calibrated_probability = None;
    let mut attributions = Vec::new();
    if let Some(model) = &state.inference_model {
        let train_pos: BTreeSet<(TaxonId, TaxonId)> = state
            .ledger
            .interactions
            .iter()
            .filter(|r| r.channel == EvidenceChannel::DirectFeeding)
            .map(|r| (r.source_taxon_id.clone(), r.target_taxon_id.clone()))
            .collect();
        let pair = CandidatePair {
            consumer_id: TaxonId(consumer),
            resource_id: TaxonId(resource),
            label: PairLabel::ObservedPositive,
            survey_fold: "attribution".into(),
            realm: "terrestrial".into(),
            consumer_family: "Unknown".into(),
            consumer_coverage_obs: 12,
            resource_coverage_obs: 12,
            propensity_weight: 1.0,
            effort_hours_joint: 14.0,
        };
        let mat = extract_pair_features(&state.ledger, &[pair], &train_pos)?;
        let mut x = [0.0; FEATURE_DIM];
        for f in 0..FEATURE_DIM {
            x[f] = (mat.rows[0][f] - model.feature_means[f]) / model.feature_stds[f].max(1e-6);
        }
        calibrated_probability = Some(model.predict_proba(&x));
        attributions = model.explain_features(&x);
    }

    json_ok(&serde_json::json!({
        "bundle": bundle,
        "calibrated_probability": calibrated_probability,
        "feature_attributions": attributions,
    }))
}

fn handle_export(
    state: &AtlasState,
    params: &HashMap<String, String>,
) -> LedgerResult<Response<std::io::Cursor<Vec<u8>>>> {
    let biome = params.get("biome").and_then(|s| parse_biome_param(s));
    let fmt = params.get("format").map(|s| s.as_str()).unwrap_or("json");
    let web = FoodWeb::from_ledger(
        &state.ledger,
        biome
            .map(|b| format!("{:?}", b))
            .unwrap_or_else(|| "FullAtlas".to_string()),
        biome,
        None,
        EdgeLayerFilter::DirectFeedingOnly,
    )?;

    let (body, ctype) = match fmt {
        "csv" => (export_web_csv(&web), "text/csv; charset=utf-8"),
        "graphml" => (export_web_graphml(&web)?, "application/xml; charset=utf-8"),
        _ => (export_web_json(&web)?, "application/json; charset=utf-8"),
    };
    let bytes = body.into_bytes();
    let len = bytes.len();
    Ok(Response::new(
        StatusCode(200),
        vec![Header::from_bytes(&b"Content-Type"[..], ctype.as_bytes()).unwrap()],
        std::io::Cursor::new(bytes),
        Some(len),
        None,
    ))
}

fn handle_scenarios_post(
    state: &AtlasState,
    req: &mut Request,
) -> LedgerResult<Response<std::io::Cursor<Vec<u8>>>> {
    let body = read_body_limited(req, 65_536)?;
    let parsed: ScenarioRunRequest = serde_json::from_str(&body)?;
    let biome = parsed.biome.as_deref().and_then(parse_biome_param);
    let web = FoodWeb::from_ledger(
        &state.ledger,
        biome
            .map(|b| format!("{:?}", b))
            .unwrap_or_else(|| "AllBiomes".to_string()),
        biome,
        None,
        EdgeLayerFilter::DirectFeedingOnly,
    )?;

    let intv = match parsed.intervention_type.as_str() {
        "species_removal" => {
            let tid = parsed
                .target_taxon_id
                .unwrap_or_else(|| "TL:Canis_lupus".to_string());
            ScenarioIntervention::SpeciesRemoval {
                taxon_id: TaxonId(tid.clone()),
                label: format!("Remove {}", tid),
            }
        }
        "producer_shock" => ScenarioIntervention::PrimaryProducerShock {
            capacity_scale: parsed.capacity_scale.unwrap_or(0.55),
            label: "Primary Producer Shock".to_string(),
        },
        "warming" => ScenarioIntervention::WarmingMetabolicShift {
            delta_celsius: parsed.delta_celsius.unwrap_or(3.0),
            label: "Warming Metabolic Shift".to_string(),
        },
        _ => ScenarioIntervention::Baseline,
    };

    let reps = parsed.bootstrap_replicates.unwrap_or(8).clamp(4, 32);
    let report = run_counterfactual_campaign(&web, &[ScenarioIntervention::Baseline, intv], reps, 42)?;
    json_ok(&report)
}

fn handle_demo_post(
    state: &AtlasState,
    req: &mut Request,
) -> LedgerResult<Response<std::io::Cursor<Vec<u8>>>> {
    let body = read_body_limited(req, 65_536)?;
    let parsed: DemoRunRequest = if body.trim().is_empty() {
        DemoRunRequest {
            consumer_taxon_id: None,
            resource_taxon_id: None,
        }
    } else {
        serde_json::from_str(&body)?
    };
    let model = state
        .inference_model
        .as_ref()
        .ok_or_else(|| LedgerError::NotFound("inference model unavailable".into()))?;
    let pred = TaxonId(
        parsed
            .consumer_taxon_id
            .unwrap_or_else(|| "TL:Vulpes_vulpes".to_string()),
    );
    let prey = TaxonId(
        parsed
            .resource_taxon_id
            .unwrap_or_else(|| "TL:Odocoileus_hemionus".to_string()),
    );
    let receipt = run_conflicting_edge_demonstration(&state.ledger, model, &pred, &prey)?;
    json_ok(&receipt)
}

fn serve_static_asset(
    dist_dir: Option<&Path>,
    req_path: &str,
) -> Response<std::io::Cursor<Vec<u8>>> {
    let clean = req_path.trim_start_matches('/');
    let rel = if clean.is_empty() { "index.html" } else { clean };
    if let Some(dir) = dist_dir {
        let candidate = dir.join(rel);
        let fallback = dir.join("index.html");
        let chosen = if candidate.is_file() && !rel.contains("..") {
            Some(candidate)
        } else if fallback.is_file() {
            Some(fallback)
        } else {
            None
        };
        if let Some(file_path) = chosen {
            if let Ok(bytes) = fs::read(&file_path) {
                let ctype = content_type_for_ext(&file_path);
                let len = bytes.len();
                return Response::new(
                    StatusCode(200),
                    vec![Header::from_bytes(&b"Content-Type"[..], ctype.as_bytes()).unwrap()],
                    std::io::Cursor::new(bytes),
                    Some(len),
                    None,
                );
            }
        }
    }
    let html = b"<!doctype html><html><head><title>Trophic Ledger API</title></head><body><h1>Trophic Ledger Atlas Server</h1><p>API active at <code>/api/atlas/summary</code>. Build <code>web/</code> to serve the interactive UI.</p></body></html>".to_vec();
    let len = html.len();
    Response::new(
        StatusCode(200),
        vec![Header::from_bytes(&b"Content-Type"[..], &b"text/html; charset=utf-8"[..]).unwrap()],
        std::io::Cursor::new(html),
        Some(len),
        None,
    )
}

fn content_type_for_ext(path: &Path) -> &'static str {
    match path.extension().and_then(|s| s.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") | Some("mjs") => "application/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("json") => "application/json",
        Some("png") => "image/png",
        _ => "application/octet-stream",
    }
}

fn json_ok<T: Serialize>(payload: &T) -> LedgerResult<Response<std::io::Cursor<Vec<u8>>>> {
    let bytes = serde_json::to_vec(payload)?;
    let len = bytes.len();
    Ok(Response::new(
        StatusCode(200),
        vec![Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap()],
        std::io::Cursor::new(bytes),
        Some(len),
        None,
    ))
}

fn json_err(
    status: StatusCode,
    code: &str,
    message: &str,
) -> LedgerResult<Response<std::io::Cursor<Vec<u8>>>> {
    let bytes = serde_json::to_vec(&serde_json::json!({
        "error": { "code": code, "message": message }
    }))?;
    let len = bytes.len();
    Ok(Response::new(
        status,
        vec![Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap()],
        std::io::Cursor::new(bytes),
        Some(len),
        None,
    ))
}

fn with_cors(mut resp: Response<std::io::Cursor<Vec<u8>>>) -> Response<std::io::Cursor<Vec<u8>>> {
    resp.add_header(Header::from_bytes(&b"Access-Control-Allow-Origin"[..], &b"*"[..]).unwrap());
    resp.add_header(
        Header::from_bytes(&b"Access-Control-Allow-Methods"[..], &b"GET, POST, OPTIONS"[..]).unwrap(),
    );
    resp.add_header(
        Header::from_bytes(&b"Access-Control-Allow-Headers"[..], &b"Content-Type"[..]).unwrap(),
    );
    resp
}

fn read_body_limited(req: &mut Request, max_bytes: usize) -> LedgerResult<String> {
    let mut buf = String::new();
    let mut limited = req.as_reader().take(max_bytes as u64);
    limited
        .read_to_string(&mut buf)
        .map_err(|e| LedgerError::StorageIoError {
            path: "http_request_body".into(),
            reason: e.to_string(),
        })?;
    Ok(buf)
}

fn parse_query(q: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for pair in q.split('&') {
        if pair.is_empty() {
            continue;
        }
        if let Some((k, v)) = pair.split_once('=') {
            map.insert(percent_decode(k), percent_decode(v));
        }
    }
    map
}

fn percent_decode(s: &str) -> String {
    s.replace('+', " ")
        .replace("%20", " ")
        .replace("%3A", ":")
        .replace("%3a", ":")
}

fn parse_biome_param(raw: &str) -> Option<Biome> {
    let lower = raw.trim().to_ascii_lowercase();
    match lower.as_str() {
        "terrestrialforest" | "terrestrial_forest" | "forest" => Some(Biome::TerrestrialForest),
        "terrestrialgrassland" | "terrestrial_grassland" | "grassland" => {
            Some(Biome::TerrestrialGrassland)
        }
        "terrestrialtundra" | "terrestrial_tundra" | "tundra" => Some(Biome::TerrestrialTundra),
        "terrestrialdesert" | "terrestrial_desert" | "desert" => Some(Biome::TerrestrialDesert),
        "freshwaterlake" | "freshwater_lake" | "lake" => Some(Biome::FreshwaterLake),
        "freshwaterriver" | "freshwater_river" | "river" => Some(Biome::FreshwaterRiver),
        "marinepelagic" | "marine_pelagic" => Some(Biome::MarinePelagic),
        "marinebenthic" | "marine_benthic" | "kelp" => Some(Biome::MarineBenthic),
        "coastalestuary" | "coastal_estuary" | "estuary" => Some(Biome::CoastalEstuary),
        "all" | "allbiomes" | "" => None,
        _ => Some(Biome::classify_text(raw)),
    }
}
