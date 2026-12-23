use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tl_dynamics::{build_system_from_web, integrate_rk4, DynamicsFamily, DynamicsParameters};
use tl_graph::{compute_web_metrics, EdgeLayerFilter, FoodWeb, WebMetrics};
use tl_ingest::ShardedLedger;
use tl_types::geo::Biome;
use tl_types::LedgerResult;

/// Ecological era slice metrics and empirical vs dynamical projection comparison (Gate G04).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EraSnapshotMetrics {
    pub era_label: String,
    pub year_start: i32,
    pub year_end: i32,
    pub web_metrics: WebMetrics,
    pub observed_mean_biomass_g_m2: f64,
    pub atn_projected_biomass_g_m2: f64,
    pub glv_projected_biomass_g_m2: f64,
    pub jaccard_link_turnover_from_prev: Option<f64>,
}

/// Complete temporal replay report across historical and modern survey eras.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TemporalReplayReport {
    pub biome_label: String,
    pub eras: Vec<EraSnapshotMetrics>,
    pub connectance_trend_delta: f64,
    pub max_tl_shift: f64,
}

/// Replays observed ecosystem structure across survey eras (`1975-1994`, `1995-2010`, `2011-2026`),
/// computing link turnover, empirical survey biomass, and ATN/GLV dynamical replay residuals.
pub fn replay_ecosystem_across_eras(
    ledger: &ShardedLedger,
    biome: Option<Biome>,
) -> LedgerResult<TemporalReplayReport> {
    let windows = [
        ("Legacy (1975-1994)", 1975, 1994),
        ("Transition (1995-2010)", 1995, 2010),
        ("Modern (2011-2026)", 2011, 2026),
    ];

    let mut eras = Vec::new();
    let mut prev_edges: Option<std::collections::BTreeSet<(String, String)>> = None;

    for (label, y0, y1) in windows {
        let web = FoodWeb::from_ledger(
            ledger,
            label,
            biome,
            Some((y0, y1)),
            EdgeLayerFilter::DirectFeedingOnly,
        )?;
        let metrics = compute_web_metrics(&web)?;

        let mut obs_bm_sum = 0.0;
        let mut obs_cnt = 0usize;
        for obs in &ledger.observations {
            if let Some(b) = biome {
                if obs.survey.biome != b {
                    continue;
                }
            }
            if obs.timestamp.year >= y0 && obs.timestamp.year <= y1 {
                if let Some(bm) = obs.biomass_g_m2 {
                    obs_bm_sum += bm;
                    obs_cnt += 1;
                }
            }
        }
        let obs_mean = if obs_cnt > 0 {
            obs_bm_sum / (obs_cnt as f64)
        } else {
            0.0
        };

        let (atn_mean, glv_mean) = if web.species_count() > 0 {
            let sys_atn = build_system_from_web(
                &web,
                DynamicsParameters {
                    family: DynamicsFamily::AllometricTrophicNetwork,
                    horizon_years: 15.0,
                    dt_years: 0.05,
                    ..Default::default()
                },
            )?;
            let sys_glv = build_system_from_web(
                &web,
                DynamicsParameters {
                    family: DynamicsFamily::GeneralizedLotkaVolterra,
                    horizon_years: 15.0,
                    dt_years: 0.05,
                    ..Default::default()
                },
            )?;
            let t_atn = integrate_rk4(&sys_atn)?;
            let t_glv = integrate_rk4(&sys_glv)?;
            let n = web.species_count() as f64;
            (t_atn.total_final_biomass / n, t_glv.total_final_biomass / n)
        } else {
            (0.0, 0.0)
        };

        let cur_edges: std::collections::BTreeSet<(String, String)> = web
            .edges
            .iter()
            .map(|e| {
                (
                    e.consumer_id.as_str().to_string(),
                    e.resource_id.as_str().to_string(),
                )
            })
            .collect();
        let turnover = prev_edges.as_ref().map(|pe| {
            let union = pe.union(&cur_edges).count();
            let inter = pe.intersection(&cur_edges).count();
            if union == 0 {
                0.0
            } else {
                1.0 - (inter as f64) / (union as f64)
            }
        });
        prev_edges = Some(cur_edges);

        eras.push(EraSnapshotMetrics {
            era_label: label.to_string(),
            year_start: y0,
            year_end: y1,
            web_metrics: metrics,
            observed_mean_biomass_g_m2: obs_mean,
            atn_projected_biomass_g_m2: atn_mean,
            glv_projected_biomass_g_m2: glv_mean,
            jaccard_link_turnover_from_prev: turnover,
        });
    }

    let conn_delta = if eras.len() >= 2 {
        eras.last().unwrap().web_metrics.directed_connectance
            - eras.first().unwrap().web_metrics.directed_connectance
    } else {
        0.0
    };
    let tl_shift = if eras.len() >= 2 {
        eras.last().unwrap().web_metrics.max_trophic_level
            - eras.first().unwrap().web_metrics.max_trophic_level
    } else {
        0.0
    };

    let _unused: BTreeMap<String, f64> = BTreeMap::new();
    Ok(TemporalReplayReport {
        biome_label: biome
            .map(|b| format!("{:?}", b))
            .unwrap_or_else(|| "AllBiomes".to_string()),
        eras,
        connectance_trend_delta: conn_delta,
        max_tl_shift: tl_shift,
    })
}
