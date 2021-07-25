use crate::metrics::{compute_web_metrics, WebMetrics};
use crate::web::FoodWeb;
use rand::Rng;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use tl_types::LedgerResult;

/// Ecological food-web null model family.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NullModelKind {
    NicheModel,
    CascadeModel,
    DegreePreservingConfig,
}

/// Z-score comparison between an observed food web and a null-model ensemble.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NullModelBenchmark {
    pub web_label: String,
    pub model_kind: NullModelKind,
    pub replicates: usize,
    pub observed_modularity: f64,
    pub null_modularity_mean: f64,
    pub modularity_z_score: f64,
    pub observed_omnivory: f64,
    pub null_omnivory_mean: f64,
    pub omnivory_z_score: f64,
    pub observed_max_tl: f64,
    pub null_max_tl_mean: f64,
    pub max_tl_z_score: f64,
}

/// Generates a Williams & Martinez (2000) Niche Model web matching species count `n`
/// and target directed connectance `connectance`.
pub fn generate_niche_web(n: usize, connectance: f64, seed: u64) -> FoodWeb {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let c = connectance.clamp(0.01, 0.45);
    let mut niche_vals: Vec<f64> = (0..n).map(|_| rng.gen::<f64>()).collect();
    niche_vals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    // Lowest niche value acts as basal primary producer
    if n > 0 {
        niche_vals[0] = 0.0;
    }

    // Beta distribution Beta(1, beta) with beta = 1/(2C) - 1 gives mean diet range 2C*n_i
    let beta_param = (1.0 / (2.0 * c) - 1.0).max(0.2);
    let mut edges = Vec::new();
    for i in 1..n {
        let ni = niche_vals[i];
        // Sample Beta(1, beta) via inverse CDF: 1 - (1 - U)^(1/beta)
        let u: f64 = rng.gen::<f64>().clamp(1e-9, 1.0 - 1e-9);
        let x = 1.0 - (1.0 - u).powf(1.0 / beta_param);
        let range = x * ni;
        let half = 0.5 * range;
        let center = rng.gen_range(half..=(ni.max(half) + 1e-9));
        let lo = (center - half).max(0.0);
        let hi = center + half;
        for (j, &nj) in niche_vals.iter().enumerate() {
            if j != i && nj >= lo && nj <= hi {
                edges.push((i, j, 1.0, 0.25));
            }
        }
    }

    let names: Vec<String> = (0..n).map(|i| format!("NicheSp_{}", i)).collect();
    let refs: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
    FoodWeb::from_raw_edges("niche-null", &refs, &edges)
}

/// Generates a Cohen & Newman (1985) Cascade Model web where consumers `i` only feed on
/// strictly lower-ranked species `j < i` with probability `2 C n / (n - 1)`.
pub fn generate_cascade_web(n: usize, connectance: f64, seed: u64) -> FoodWeb {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let p = if n > 1 {
        ((2.0 * connectance * (n as f64)) / ((n - 1) as f64)).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mut edges = Vec::new();
    for i in 1..n {
        for j in 0..i {
            if rng.gen::<f64>() < p {
                edges.push((i, j, 1.0, 0.25));
            }
        }
    }
    let names: Vec<String> = (0..n).map(|i| format!("CascadeSp_{}", i)).collect();
    let refs: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
    FoodWeb::from_raw_edges("cascade-null", &refs, &edges)
}

/// Rewires directed edges via Maslov-Sneppen swaps while preserving exact in-degree and out-degree
/// of every taxon.
pub fn rewire_degree_preserving(web: &FoodWeb, swaps: usize, seed: u64) -> FoodWeb {
    let n = web.species_count();
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut adj = vec![vec![false; n]; n];
    let mut edge_list: Vec<(usize, usize)> = Vec::new();
    for e in &web.edges {
        if !adj[e.consumer_idx][e.resource_idx] {
            adj[e.consumer_idx][e.resource_idx] = true;
            edge_list.push((e.consumer_idx, e.resource_idx));
        }
    }
    let m = edge_list.len();
    if m >= 2 {
        for _ in 0..swaps {
            let a = rng.gen_range(0..m);
            let b = rng.gen_range(0..m);
            if a == b {
                continue;
            }
            let (u1, v1) = edge_list[a];
            let (u2, v2) = edge_list[b];
            if u1 == u2 || v1 == v2 || u1 == v2 || u2 == v1 {
                continue;
            }
            if !adj[u1][v2] && !adj[u2][v1] {
                adj[u1][v1] = false;
                adj[u2][v2] = false;
                adj[u1][v2] = true;
                adj[u2][v1] = true;
                edge_list[a] = (u1, v2);
                edge_list[b] = (u2, v1);
            }
        }
    }
    let names: Vec<&str> = web.nodes.iter().map(|nd| nd.accepted_name.as_str()).collect();
    let raw: Vec<(usize, usize, f64, f64)> = edge_list
        .into_iter()
        .map(|(c, r)| (c, r, 1.0, 0.25))
        .collect();
    FoodWeb::from_raw_edges("config-rewired", &names, &raw)
}

/// Benchmarks an empirical food web against `replicates` null-model draws, returning z-scores
/// for modularity, omnivory index, and maximum trophic level.
pub fn compare_web_to_null_ensemble(
    web: &FoodWeb,
    kind: NullModelKind,
    replicates: usize,
    seed: u64,
) -> LedgerResult<NullModelBenchmark> {
    let obs: WebMetrics = compute_web_metrics(web)?;
    let reps = replicates.max(5);
    let mut mods = Vec::with_capacity(reps);
    let mut omns = Vec::with_capacity(reps);
    let mut tls = Vec::with_capacity(reps);

    for r in 0..reps {
        let s = seed.wrapping_add((r as u64 + 1) * 7919);
        let null_web = match kind {
            NullModelKind::NicheModel => {
                generate_niche_web(web.species_count(), obs.directed_connectance, s)
            }
            NullModelKind::CascadeModel => {
                generate_cascade_web(web.species_count(), obs.directed_connectance, s)
            }
            NullModelKind::DegreePreservingConfig => {
                rewire_degree_preserving(web, web.link_count() * 4, s)
            }
        };
        let nm = compute_web_metrics(&null_web)?;
        mods.push(nm.modularity_q);
        omns.push(nm.mean_omnivory_index);
        tls.push(nm.max_trophic_level);
    }

    let (m_mean, m_sd) = mean_sd(&mods);
    let (o_mean, o_sd) = mean_sd(&omns);
    let (t_mean, t_sd) = mean_sd(&tls);

    Ok(NullModelBenchmark {
        web_label: web.label.clone(),
        model_kind: kind,
        replicates: reps,
        observed_modularity: obs.modularity_q,
        null_modularity_mean: m_mean,
        modularity_z_score: z_score(obs.modularity_q, m_mean, m_sd),
        observed_omnivory: obs.mean_omnivory_index,
        null_omnivory_mean: o_mean,
        omnivory_z_score: z_score(obs.mean_omnivory_index, o_mean, o_sd),
        observed_max_tl: obs.max_trophic_level,
        null_max_tl_mean: t_mean,
        max_tl_z_score: z_score(obs.max_trophic_level, t_mean, t_sd),
    })
}

fn mean_sd(vals: &[f64]) -> (f64, f64) {
    if vals.is_empty() {
        return (0.0, 1.0);
    }
    let m = vals.iter().sum::<f64>() / (vals.len() as f64);
    let v = vals
        .iter()
        .map(|x| (x - m) * (x - m))
        .sum::<f64>()
        / ((vals.len().saturating_sub(1)).max(1) as f64);
    (m, v.sqrt().max(1e-6))
}

fn z_score(obs: f64, mean: f64, sd: f64) -> f64 {
    (obs - mean) / sd.max(1e-6)
}
