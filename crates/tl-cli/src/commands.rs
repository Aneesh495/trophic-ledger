use crate::{Cli, Commands};
use std::fs;
use std::path::{Path, PathBuf};
use tl_graph::{
    compute_trophic_levels_with_uncertainty, compute_web_metrics, verify_graph_against_oracle,
    EdgeLayerFilter, FoodWeb,
};
use tl_ingest::{
    build_default_trait_catalog, build_multi_biome_synthetic_corpus, fetch_gbif_occurrences,
    fetch_globi_api_interactions, stream_globi_snapshot_prefix, ShardedLedger,
    SyntheticCorpusSpec,
};
use tl_predict::run_full_benchmark_suite;
use tl_scenarios::{
    run_conflicting_edge_demonstration, run_counterfactual_campaign, ScenarioIntervention,
};
use tl_server::{export_web_csv, export_web_graphml, export_web_json, serve_atlas, AtlasState};
use tl_taxonomy::TaxonResolver;
use tl_types::geo::Biome;
use tl_types::{ConfigV1, IngestionConfig, LedgerError, LedgerResult, LicenseKind, SourceMetadata, TaxonId};
use tl_verify::{
    generate_acceptance_bundle, run_semantic_negative_controls, verify_acceptance_bundle,
};

pub fn dispatch(cli: Cli) -> LedgerResult<()> {
    let cfg = match &cli.config {
        Some(path) => {
            let raw = fs::read_to_string(path).map_err(|e| LedgerError::StorageIoError {
                path: path.display().to_string(),
                reason: e.to_string(),
            })?;
            ConfigV1::from_json_str(&raw)?
        }
        None => ConfigV1::default(),
    };
    cfg.validate()?;

    match cli.command {
        Commands::Bootstrap {
            out_dir,
            real,
            globi_bytes,
            globi_max_records,
            source_revision,
        } => cmd_bootstrap(
            &cfg,
            &out_dir,
            real,
            globi_bytes,
            globi_max_records,
            &source_revision,
        ),
        Commands::Ingest {
            source,
            ledger_dir,
            query,
            max_bytes,
            max_records,
        } => cmd_ingest(&cfg, &source, &ledger_dir, &query, max_bytes, max_records),
        Commands::Resolve {
            ledger,
            name,
            year,
            kingdom,
        } => cmd_resolve(&cfg.ingestion, &ledger, &name, year, kingdom.as_deref()),
        Commands::Web {
            ledger,
            biome,
            year_min,
            year_max,
            layer,
            out,
        } => cmd_web(
            &cfg.ingestion,
            &ledger,
            biome.as_deref(),
            year_min,
            year_max,
            &layer,
            out.as_deref(),
        ),
        Commands::Train { ledger, out } => cmd_train(&cfg, &ledger, &out),
        Commands::Scenario {
            ledger,
            biome,
            remove,
            delta_celsius,
            producer_scale,
            out,
        } => cmd_scenario(
            &cfg.ingestion,
            &ledger,
            biome.as_deref(),
            remove.as_deref(),
            delta_celsius,
            producer_scale,
            &out,
        ),
        Commands::Demo { run_id, out_dir } => cmd_demo(&cfg, &run_id, &out_dir),
        Commands::Acceptance {
            ledger,
            out_dir,
            source_revision,
        } => cmd_acceptance(&cfg, ledger.as_deref(), &out_dir, &source_revision),
        Commands::Verify { bundle, out } => cmd_verify(&bundle, out.as_deref()),
        Commands::NegControls { bundle, out } => cmd_neg_controls(&bundle, out.as_deref()),
        Commands::Serve {
            ledger,
            web_dist,
            port,
        } => cmd_serve(&cfg.ingestion, &ledger, &web_dist, port),
        Commands::Export {
            ledger,
            biome,
            format,
            out,
        } => cmd_export(&cfg.ingestion, &ledger, biome.as_deref(), &format, &out),
        Commands::Release {
            tag,
            ledger,
            out_dir,
            source_revision,
        } => cmd_release(&cfg, &tag, ledger.as_deref(), &out_dir, &source_revision),
    }
}

fn build_synthetic_ledger(cfg: &ConfigV1) -> LedgerResult<ShardedLedger> {
    let (resolver, interactions, observations, sources) =
        build_multi_biome_synthetic_corpus(&SyntheticCorpusSpec::default());
    let mut ledger = ShardedLedger::new(resolver.snapshot().clone(), build_default_trait_catalog());
    for s in sources.into_values() {
        ledger.register_source(s, &cfg.ingestion)?;
    }
    ledger.append_interactions(interactions, &cfg.ingestion)?;
    ledger.append_observations(observations, &cfg.ingestion)?;
    Ok(ledger)
}

fn cmd_bootstrap(
    cfg: &ConfigV1,
    out_dir: &Path,
    real: bool,
    globi_bytes: u64,
    globi_max_records: usize,
    source_revision: &str,
) -> LedgerResult<()> {
    let mut ledger = build_synthetic_ledger(cfg)?;

    if real {
        let mut resolver = TaxonResolver::new(ledger.taxonomy.clone(), Default::default());
        let (globi_recs, globi_sources, stats) = stream_globi_snapshot_prefix(
            globi_bytes,
            globi_max_records,
            &cfg.ingestion,
            &cfg.resource_bounds,
            &mut resolver,
        )?;
        ledger.taxonomy = resolver.snapshot().clone();
        for s in globi_sources.into_values() {
            ledger.register_source(s, &cfg.ingestion)?;
        }
        ledger.append_interactions(globi_recs, &cfg.ingestion)?;

        // Also enrich with targeted GloBI API feeding records and GBIF occurrences
        let mut resolver_api = TaxonResolver::new(ledger.taxonomy.clone(), Default::default());
        for itype in ["preysOn", "eats", "parasiteOf", "pollinates"] {
            if let Ok(api_recs) =
                fetch_globi_api_interactions(itype, 500, 0, &cfg.ingestion, &mut resolver_api)
            {
                let src = SourceMetadata {
                    source_id: format!("globi:api:{}", itype),
                    dataset_name: format!("GloBI API {}", itype),
                    source_url: "https://api.globalbioticinteractions.org/interaction".to_string(),
                    doi: None,
                    license: LicenseKind::CcBy,
                    retrieved_utc: "2026-12-23T00:00:00Z".to_string(),
                    source_revision: "globi-api".to_string(),
                    payload_sha256: None,
                };
                let _ = ledger.register_source(src, &cfg.ingestion);
                let _ = ledger.append_interactions(api_recs, &cfg.ingestion);
            }
        }
        for sp in ["Canis lupus", "Vulpes vulpes", "Enhydra lutris", "Oncorhynchus mykiss"] {
            if let Ok(obs) = fetch_gbif_occurrences(sp, 50, &cfg.ingestion, &mut resolver_api) {
                for o in &obs {
                    if !ledger.sources.contains_key(&o.source_id) {
                        let _ = ledger.register_source(
                            SourceMetadata {
                                source_id: o.source_id.clone(),
                                dataset_name: format!("GBIF {}", sp),
                                source_url: "https://api.gbif.org/v1/occurrence/search".to_string(),
                                doi: None,
                                license: o.license,
                                retrieved_utc: "2026-12-23T00:00:00Z".to_string(),
                                source_revision: "gbif-v1".to_string(),
                                payload_sha256: None,
                            },
                            &cfg.ingestion,
                        );
                    }
                }
                let _ = ledger.append_observations(obs, &cfg.ingestion);
            }
        }
        ledger.taxonomy = resolver_api.snapshot().clone();
        eprintln!(
            "GloBI snapshot streamed: scanned={}, accepted={}, rejected_noise={}, bytes={}",
            stats.rows_scanned, stats.rows_accepted, stats.rows_rejected_noise, stats.bytes_read
        );
    }

    let (manifest, summary) =
        ledger.save_sharded(out_dir, &cfg.resource_bounds, source_revision)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "status": "ok",
            "ledger_dir": out_dir.display().to_string(),
            "manifest_sha256": manifest.aggregate_sha256,
            "summary": summary,
        }))?
    );
    Ok(())
}

fn cmd_ingest(
    cfg: &ConfigV1,
    source: &str,
    ledger_dir: &Path,
    query: &str,
    max_bytes: u64,
    max_records: usize,
) -> LedgerResult<()> {
    let mut ledger = if ledger_dir.join("manifest.json").exists() {
        ShardedLedger::load_verified(ledger_dir, &cfg.ingestion)?
    } else {
        build_synthetic_ledger(cfg)?
    };
    let mut resolver = TaxonResolver::new(ledger.taxonomy.clone(), Default::default());
    let mut added_int = 0usize;
    let mut added_obs = 0usize;

    match source {
        "globi-snapshot" => {
            let (recs, srcs, _stats) = stream_globi_snapshot_prefix(
                max_bytes,
                max_records,
                &cfg.ingestion,
                &cfg.resource_bounds,
                &mut resolver,
            )?;
            ledger.taxonomy = resolver.snapshot().clone();
            for s in srcs.into_values() {
                ledger.register_source(s, &cfg.ingestion)?;
            }
            added_int = ledger.append_interactions(recs, &cfg.ingestion)?;
        }
        "globi-api" => {
            let recs = fetch_globi_api_interactions(
                query,
                max_records.min(1024),
                0,
                &cfg.ingestion,
                &mut resolver,
            )?;
            ledger.taxonomy = resolver.snapshot().clone();
            ledger.register_source(
                SourceMetadata {
                    source_id: format!("globi:api:{}", query),
                    dataset_name: format!("GloBI API {}", query),
                    source_url: "https://api.globalbioticinteractions.org/interaction".to_string(),
                    doi: None,
                    license: LicenseKind::CcBy,
                    retrieved_utc: "2026-12-23T00:00:00Z".to_string(),
                    source_revision: "globi-api".to_string(),
                    payload_sha256: None,
                },
                &cfg.ingestion,
            )?;
            added_int = ledger.append_interactions(recs, &cfg.ingestion)?;
        }
        "gbif" => {
            let obs = fetch_gbif_occurrences(
                query,
                max_records.min(300),
                &cfg.ingestion,
                &mut resolver,
            )?;
            ledger.taxonomy = resolver.snapshot().clone();
            for o in &obs {
                if !ledger.sources.contains_key(&o.source_id) {
                    ledger.register_source(
                        SourceMetadata {
                            source_id: o.source_id.clone(),
                            dataset_name: format!("GBIF {}", query),
                            source_url: "https://api.gbif.org/v1/occurrence/search".to_string(),
                            doi: None,
                            license: o.license,
                            retrieved_utc: "2026-12-23T00:00:00Z".to_string(),
                            source_revision: "gbif-v1".to_string(),
                            payload_sha256: None,
                        },
                        &cfg.ingestion,
                    )?;
                }
            }
            added_obs = ledger.append_observations(obs, &cfg.ingestion)?;
        }
        _ => {}
    }

    let (manifest, summary) = ledger.save_sharded(ledger_dir, &cfg.resource_bounds, "ingest-update")?;
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "status": "ok",
            "added_interactions": added_int,
            "added_observations": added_obs,
            "manifest_sha256": manifest.aggregate_sha256,
            "total_interactions": summary.total_interactions,
        }))?
    );
    Ok(())
}

fn cmd_resolve(
    icfg: &IngestionConfig,
    ledger_dir: &Path,
    name: &str,
    year: Option<i32>,
    kingdom: Option<&str>,
) -> LedgerResult<()> {
    let ledger = ShardedLedger::load_verified(ledger_dir, icfg)?;
    let resolver = TaxonResolver::new(ledger.taxonomy, Default::default());
    let outcome = resolver.resolve(name, year, kingdom);
    println!("{}", serde_json::to_string_pretty(&outcome)?);
    Ok(())
}

fn cmd_web(
    icfg: &IngestionConfig,
    ledger_dir: &Path,
    biome_raw: Option<&str>,
    year_min: Option<i32>,
    year_max: Option<i32>,
    layer_raw: &str,
    out: Option<&Path>,
) -> LedgerResult<()> {
    let ledger = ShardedLedger::load_verified(ledger_dir, icfg)?;
    let biome = biome_raw.map(Biome::classify_text);
    let yr = match (year_min, year_max) {
        (Some(a), Some(b)) => Some((a, b)),
        (Some(a), None) => Some((a, 2030)),
        (None, Some(b)) => Some((1700, b)),
        (None, None) => None,
    };
    let layer = match layer_raw {
        "feeding_plus_citations" => EdgeLayerFilter::FeedingPlusVerifiedCitations,
        "include_hypotheses" => EdgeLayerFilter::IncludeModelHypotheses,
        _ => EdgeLayerFilter::DirectFeedingOnly,
    };
    let web = FoodWeb::from_ledger(&ledger, "cli-web", biome, yr, layer)?;
    let metrics = compute_web_metrics(&web)?;
    let tls = compute_trophic_levels_with_uncertainty(&web, 32, 42)?;
    let oracle = verify_graph_against_oracle(&web, 1e-6)?;
    let payload = serde_json::json!({
        "metrics": metrics,
        "oracle": oracle,
        "trophic_levels": tls,
    });
    let text = serde_json::to_string_pretty(&payload)?;
    if let Some(p) = out {
        write_with_parents(p, text.as_bytes())?;
    } else {
        println!("{}", text);
    }
    Ok(())
}

fn cmd_train(cfg: &ConfigV1, ledger_dir: &Path, out: &Path) -> LedgerResult<()> {
    let ledger = ShardedLedger::load_verified(ledger_dir, &cfg.ingestion)?;
    let report = run_full_benchmark_suite(&ledger, &cfg.model)?;
    write_with_parents(out, &serde_json::to_vec_pretty(&report)?)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "status": "ok",
            "out": out.display().to_string(),
            "seeds": report.seeds,
            "aggregates": report.aggregates,
        }))?
    );
    Ok(())
}

fn cmd_scenario(
    icfg: &IngestionConfig,
    ledger_dir: &Path,
    biome_raw: Option<&str>,
    remove: Option<&str>,
    delta_celsius: Option<f64>,
    producer_scale: Option<f64>,
    out: &Path,
) -> LedgerResult<()> {
    let ledger = ShardedLedger::load_verified(ledger_dir, icfg)?;
    let biome = biome_raw.map(Biome::classify_text);
    let web = FoodWeb::from_ledger(
        &ledger,
        "scenario-web",
        biome,
        None,
        EdgeLayerFilter::DirectFeedingOnly,
    )?;
    let mut interventions = vec![ScenarioIntervention::Baseline];
    if let Some(tid) = remove {
        interventions.push(ScenarioIntervention::SpeciesRemoval {
            taxon_id: TaxonId(tid.to_string()),
            label: format!("Remove {}", tid),
        });
    }
    if let Some(dc) = delta_celsius {
        interventions.push(ScenarioIntervention::WarmingMetabolicShift {
            delta_celsius: dc,
            label: format!("Warming {:+.1}C", dc),
        });
    }
    if let Some(scale) = producer_scale {
        interventions.push(ScenarioIntervention::PrimaryProducerShock {
            capacity_scale: scale,
            label: format!("Producer scale {:.2}", scale),
        });
    }
    let report = run_counterfactual_campaign(&web, &interventions, 12, 42)?;
    write_with_parents(out, &serde_json::to_vec_pretty(&report)?)?;
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}

fn cmd_demo(cfg: &ConfigV1, run_id: &str, out_dir: &Path) -> LedgerResult<()> {
    let mut ledger = build_synthetic_ledger(cfg)?;
    let repo_root = PathBuf::from(".");
    let bundle = generate_acceptance_bundle(
        &mut ledger,
        out_dir,
        &cfg.model,
        &cfg.resource_bounds,
        &format!("demo-{}", run_id),
        Some(&repo_root),
    )?;
    let bench_model = bundle
        .benchmark_report
        .best_model_for_inference
        .as_ref()
        .ok_or_else(|| LedgerError::NotFound("model missing".into()))?;
    let receipt = run_conflicting_edge_demonstration(
        &ledger,
        bench_model,
        &TaxonId("TL:Vulpes_vulpes".to_string()),
        &TaxonId("TL:Odocoileus_hemionus".to_string()),
    )?;
    write_with_parents(&out_dir.join("demonstration_receipt.json"), &serde_json::to_vec_pretty(&receipt)?)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "status": "ok",
            "run_id": run_id,
            "out_dir": out_dir.display().to_string(),
            "demonstration_edge": receipt.edge_id,
            "effort_sweep": receipt.effort_sweep,
            "bundle_sha256": bundle.bundle_sha256,
        }))?
    );
    Ok(())
}

fn cmd_acceptance(
    cfg: &ConfigV1,
    ledger_dir: Option<&Path>,
    out_dir: &Path,
    source_revision: &str,
) -> LedgerResult<()> {
    let mut ledger = match ledger_dir {
        Some(p) if p.join("manifest.json").exists() => ShardedLedger::load_verified(p, &cfg.ingestion)?,
        _ => build_synthetic_ledger(cfg)?,
    };
    let repo_root = PathBuf::from(".");
    let bundle = generate_acceptance_bundle(
        &mut ledger,
        out_dir,
        &cfg.model,
        &cfg.resource_bounds,
        source_revision,
        Some(&repo_root),
    )?;
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "status": "ok",
            "out_dir": out_dir.display().to_string(),
            "gates": bundle.gates,
            "bundle_sha256": bundle.bundle_sha256,
        }))?
    );
    Ok(())
}

fn cmd_verify(bundle_dir: &Path, out: Option<&Path>) -> LedgerResult<()> {
    let report = verify_acceptance_bundle(bundle_dir)?;
    let text = serde_json::to_string_pretty(&report)?;
    if let Some(p) = out {
        write_with_parents(p, text.as_bytes())?;
    }
    println!("{}", text);
    Ok(())
}

fn cmd_neg_controls(bundle_dir: &Path, out: Option<&Path>) -> LedgerResult<()> {
    let report = run_semantic_negative_controls(bundle_dir)?;
    let text = serde_json::to_string_pretty(&report)?;
    if let Some(p) = out {
        write_with_parents(p, text.as_bytes())?;
    }
    println!("{}", text);
    if !report.all_rejected {
        return Err(LedgerError::VerificationMismatch {
            check: "negative_controls".into(),
            reason: "at least one semantic negative control was not rejected".into(),
        });
    }
    Ok(())
}

fn cmd_serve(
    icfg: &IngestionConfig,
    ledger_dir: &Path,
    web_dist: &Path,
    port: u16,
) -> LedgerResult<()> {
    let ledger = if ledger_dir.join("manifest.json").exists() {
        ShardedLedger::load_verified(ledger_dir, icfg)?
    } else {
        build_synthetic_ledger(&ConfigV1::default())?
    };
    let dist_opt = if web_dist.is_dir() {
        Some(web_dist.to_path_buf())
    } else {
        None
    };
    let state = AtlasState::from_ledger(ledger, dist_opt)?;
    eprintln!("Trophic Ledger Atlas listening at http://127.0.0.1:{}", port);
    serve_atlas(state, port, None)
}

fn cmd_export(
    icfg: &IngestionConfig,
    ledger_dir: &Path,
    biome_raw: Option<&str>,
    format: &str,
    out: &Path,
) -> LedgerResult<()> {
    let ledger = ShardedLedger::load_verified(ledger_dir, icfg)?;
    let biome = biome_raw.map(Biome::classify_text);
    let web = FoodWeb::from_ledger(
        &ledger,
        "exported-web",
        biome,
        None,
        EdgeLayerFilter::DirectFeedingOnly,
    )?;
    let content = match format {
        "csv" => export_web_csv(&web),
        "graphml" => export_web_graphml(&web)?,
        _ => export_web_json(&web)?,
    };
    write_with_parents(out, content.as_bytes())?;
    println!("Exported {} to {}", format, out.display());
    Ok(())
}

fn cmd_release(
    cfg: &ConfigV1,
    tag: &str,
    ledger_dir: Option<&Path>,
    out_dir: &Path,
    source_revision: &str,
) -> LedgerResult<()> {
    let mut ledger = match ledger_dir {
        Some(p) if p.join("manifest.json").exists() => ShardedLedger::load_verified(p, &cfg.ingestion)?,
        _ => build_synthetic_ledger(cfg)?,
    };
    let ev_dir = out_dir.join("evidence");
    let repo_root = PathBuf::from(".");
    let bundle = generate_acceptance_bundle(
        &mut ledger,
        &ev_dir,
        &cfg.model,
        &cfg.resource_bounds,
        source_revision,
        Some(&repo_root),
    )?;
    let vreport = verify_acceptance_bundle(&ev_dir)?;
    let nc_report = run_semantic_negative_controls(&ev_dir)?;
    if !vreport.all_passed || !nc_report.all_rejected {
        return Err(LedgerError::VerificationMismatch {
            check: "release_gate".into(),
            reason: "acceptance verification or negative controls failed".into(),
        });
    }

    write_with_parents(
        &ev_dir.join("verification_report.json"),
        &serde_json::to_vec_pretty(&vreport)?,
    )?;
    write_with_parents(
        &ev_dir.join("negative_controls.json"),
        &serde_json::to_vec_pretty(&nc_report)?,
    )?;

    let mut md = String::new();
    md.push_str(&format!("# Trophic Ledger Release Evidence ({})\n\n", tag));
    md.push_str(&format!("- Source revision: `{}`\n", source_revision));
    md.push_str(&format!(
        "- Acceptance bundle SHA-256: `{}`\n",
        bundle
            .bundle_sha256
            .as_ref()
            .map(|d| d.as_str())
            .unwrap_or("none")
    ));
    md.push_str(&format!(
        "- Verification checks passed: {}/{}\n",
        vreport.checks.iter().filter(|c| c.passed).count(),
        vreport.checks.len()
    ));
    md.push_str(&format!(
        "- Semantic negative controls rejected: {}/{}\n\n",
        nc_report.rejected_controls, nc_report.total_controls
    ));
    md.push_str("## Gate Status\n\n");
    for g in &bundle.gates {
        md.push_str(&format!(
            "- **{}** ({}): {}\n",
            g.gate_id,
            if g.passed { "PASS" } else { "OPEN" },
            g.summary
        ));
    }
    write_with_parents(&out_dir.join("RELEASE_EVIDENCE.md"), md.as_bytes())?;
    println!("Staged release {} at {}", tag, out_dir.display());
    Ok(())
}

fn write_with_parents(path: &Path, bytes: &[u8]) -> LedgerResult<()> {
    if let Some(p) = path.parent() {
        fs::create_dir_all(p).map_err(|e| LedgerError::StorageIoError {
            path: p.display().to_string(),
            reason: e.to_string(),
        })?;
    }
    fs::write(path, bytes).map_err(|e| LedgerError::StorageIoError {
        path: path.display().to_string(),
        reason: e.to_string(),
    })
}
