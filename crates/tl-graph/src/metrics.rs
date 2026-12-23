use crate::trophic_level::compute_trophic_levels;
use crate::web::FoodWeb;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tl_types::LedgerResult;

/// Ecological network motif and cycle counts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MotifCensus {
    pub tri_trophic_chains: usize,
    pub omnivory_triangles: usize,
    pub apparent_competition: usize,
    pub exploitative_competition: usize,
    pub non_trivial_sccs: usize,
    pub self_loops: usize,
}

/// Comprehensive structural food-web summary metrics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WebMetrics {
    pub species_count: usize,
    pub link_count: usize,
    pub isolated_species_count: usize,
    pub basal_species_count: usize,
    pub top_predator_count: usize,
    pub directed_connectance: f64,
    pub loopless_connectance: f64,
    pub linkage_density: f64,
    pub mean_trophic_level: f64,
    pub max_trophic_level: f64,
    pub mean_omnivory_index: f64,
    pub modularity_q: f64,
    pub community_count: usize,
    pub generality_sd: f64,
    pub vulnerability_sd: f64,
    pub motifs: MotifCensus,
}

/// Computes connectance, trophic levels, omnivory, normalized generality/vulnerability SD,
/// weighted directed Newman modularity, and ecological motif/cycle census.
pub fn compute_web_metrics(web: &FoodWeb) -> LedgerResult<WebMetrics> {
    let n = web.species_count();
    let l = web.link_count();
    if n == 0 {
        return Ok(WebMetrics {
            species_count: 0,
            link_count: 0,
            isolated_species_count: 0,
            basal_species_count: 0,
            top_predator_count: 0,
            directed_connectance: 0.0,
            loopless_connectance: 0.0,
            linkage_density: 0.0,
            mean_trophic_level: 0.0,
            max_trophic_level: 0.0,
            mean_omnivory_index: 0.0,
            modularity_q: 0.0,
            community_count: 0,
            generality_sd: 0.0,
            vulnerability_sd: 0.0,
            motifs: MotifCensus {
                tri_trophic_chains: 0,
                omnivory_triangles: 0,
                apparent_competition: 0,
                exploitative_competition: 0,
                non_trivial_sccs: 0,
                self_loops: 0,
            },
        });
    }

    let tl = compute_trophic_levels(web)?;
    let mut prey_counts = vec![0usize; n];
    let mut pred_counts = vec![0usize; n];
    for i in 0..n {
        for j in 0..n {
            if web.diet_matrix[i][j] > 0.0 {
                prey_counts[i] += 1;
                pred_counts[j] += 1;
            }
        }
    }

    let isolated = web.nodes.iter().filter(|nd| nd.isolated).count();
    let basal = prey_counts.iter().filter(|&&c| c == 0).count();
    let top = pred_counts
        .iter()
        .enumerate()
        .filter(|&(i, &p)| p == 0 && prey_counts[i] > 0)
        .count();

    let s = n as f64;
    let directed_connectance = (l as f64) / (s * s);
    let loopless_connectance = if n > 1 {
        (l as f64) / (s * (s - 1.0))
    } else {
        0.0
    };
    let linkage_density = (l as f64) / s;

    let mean_tl = tl.iter().sum::<f64>() / s;
    let max_tl = tl.iter().copied().fold(0.0_f64, f64::max);

    // Omnivory index: weighted variance of prey trophic levels for each consumer
    let mut omnivory_sum = 0.0;
    let mut consumer_cnt = 0usize;
    for i in 0..n {
        let w_sum: f64 = web.diet_matrix[i].iter().sum();
        if w_sum > 0.0 && prey_counts[i] > 1 {
            let mean_prey_tl: f64 = (0..n)
                .map(|j| (web.diet_matrix[i][j] / w_sum) * tl[j])
                .sum();
            let oi: f64 = (0..n)
                .map(|j| {
                    let frac = web.diet_matrix[i][j] / w_sum;
                    frac * (tl[j] - mean_prey_tl).powi(2)
                })
                .sum();
            omnivory_sum += oi;
            consumer_cnt += 1;
        }
    }
    let mean_omnivory_index = if consumer_cnt > 0 {
        omnivory_sum / (consumer_cnt as f64)
    } else {
        0.0
    };

    let mean_k = linkage_density.max(1e-9);
    let gen_sd = std_dev(&prey_counts.iter().map(|&c| (c as f64) / mean_k).collect::<Vec<_>>());
    let vul_sd = std_dev(&pred_counts.iter().map(|&c| (c as f64) / mean_k).collect::<Vec<_>>());

    let (modularity_q, community_count) = compute_greedy_modularity(web);
    let motifs = compute_motifs_and_sccs(web);

    Ok(WebMetrics {
        species_count: n,
        link_count: l,
        isolated_species_count: isolated,
        basal_species_count: basal,
        top_predator_count: top,
        directed_connectance,
        loopless_connectance,
        linkage_density,
        mean_trophic_level: mean_tl,
        max_trophic_level: max_tl,
        mean_omnivory_index,
        modularity_q,
        community_count,
        generality_sd: gen_sd,
        vulnerability_sd: vul_sd,
        motifs,
    })
}

fn std_dev(vals: &[f64]) -> f64 {
    if vals.len() <= 1 {
        return 0.0;
    }
    let m = vals.iter().sum::<f64>() / (vals.len() as f64);
    let v = vals.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (vals.len() as f64);
    v.sqrt()
}

/// Computes undirected weighted Newman modularity Q via deterministic greedy Louvain-style passes.
fn compute_greedy_modularity(web: &FoodWeb) -> (f64, usize) {
    let n = web.species_count();
    if n == 0 {
        return (0.0, 0);
    }
    let mut adj = vec![vec![0.0; n]; n];
    let mut deg = vec![0.0; n];
    let mut two_m = 0.0;
    for i in 0..n {
        for j in 0..n {
            let w = web.diet_matrix[i][j];
            if w > 0.0 {
                adj[i][j] += w;
                adj[j][i] += w;
                deg[i] += w;
                deg[j] += w;
                two_m += 2.0 * w;
            }
        }
    }
    if two_m <= 0.0 {
        return (0.0, n);
    }

    let mut comm: Vec<usize> = (0..n).collect();
    for _pass in 0..8 {
        let mut moved = false;
        for i in 0..n {
            let cur_c = comm[i];
            let mut comm_weights: BTreeMap<usize, f64> = BTreeMap::new();
            let mut tot_deg: BTreeMap<usize, f64> = BTreeMap::new();
            for j in 0..n {
                *tot_deg.entry(comm[j]).or_insert(0.0) += deg[j];
                if adj[i][j] > 0.0 && i != j {
                    *comm_weights.entry(comm[j]).or_insert(0.0) += adj[i][j];
                }
            }
            let cur_k_in = comm_weights.get(&cur_c).copied().unwrap_or(0.0);
            let cur_tot = tot_deg.get(&cur_c).copied().unwrap_or(0.0) - deg[i];
            let mut best_c = cur_c;
            let mut best_delta = 0.0;
            for (&cand_c, &k_in) in &comm_weights {
                if cand_c == cur_c {
                    continue;
                }
                let cand_tot = tot_deg.get(&cand_c).copied().unwrap_or(0.0);
                let delta = (k_in - cur_k_in) - (deg[i] * (cand_tot - cur_tot)) / two_m;
                if delta > best_delta + 1e-9 {
                    best_delta = delta;
                    best_c = cand_c;
                }
            }
            if best_c != cur_c {
                comm[i] = best_c;
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }

    let mut q = 0.0;
    for i in 0..n {
        for j in 0..n {
            if comm[i] == comm[j] {
                q += adj[i][j] - (deg[i] * deg[j]) / two_m;
            }
        }
    }
    q /= two_m;
    let unique_comms: std::collections::BTreeSet<usize> = comm.into_iter().collect();
    (q, unique_comms.len())
}

/// Counts fundamental 3-species food-web motifs and strongly connected cycle components (Tarjan SCC).
pub(crate) fn compute_motifs_and_sccs(web: &FoodWeb) -> MotifCensus {
    let n = web.species_count();
    let e = |u: usize, v: usize| web.diet_matrix[u][v] > 0.0;

    let mut self_loops = 0usize;
    for i in 0..n {
        if e(i, i) {
            self_loops += 1;
        }
    }

    let mut tri_trophic_chains = 0usize;
    let mut omnivory_triangles = 0usize;
    let mut apparent_competition = 0usize;
    let mut exploitative_competition = 0usize;

    for a in 0..n {
        for b in 0..n {
            if a == b {
                continue;
            }
            for c in 0..n {
                if c == a || c == b {
                    continue;
                }
                // Tri-trophic chain: a eats b, b eats c
                if e(a, b) && e(b, c) {
                    if e(a, c) {
                        omnivory_triangles += 1;
                    } else {
                        tri_trophic_chains += 1;
                    }
                }
                // Apparent competition (b < c): a eats b and a eats c (shared predator a)
                if b < c && e(a, b) && e(a, c) {
                    apparent_competition += 1;
                }
                // Exploitative competition (a < b): a eats c and b eats c (shared prey c)
                if a < b && e(a, c) && e(b, c) {
                    exploitative_competition += 1;
                }
            }
        }
    }

    let non_trivial_sccs = tarjan_scc_count(web);

    MotifCensus {
        tri_trophic_chains,
        omnivory_triangles,
        apparent_competition,
        exploitative_competition,
        non_trivial_sccs,
        self_loops,
    }
}

fn tarjan_scc_count(web: &FoodWeb) -> usize {
    struct State {
        idx: usize,
        indices: Vec<Option<usize>>,
        lowlink: Vec<usize>,
        on_stack: Vec<bool>,
        stack: Vec<usize>,
        sccs: usize,
    }

    fn strongconnect(v: usize, web: &FoodWeb, st: &mut State) {
        st.indices[v] = Some(st.idx);
        st.lowlink[v] = st.idx;
        st.idx += 1;
        st.stack.push(v);
        st.on_stack[v] = true;

        for w in 0..web.species_count() {
            if web.diet_matrix[v][w] <= 0.0 {
                continue;
            }
            if st.indices[w].is_none() {
                strongconnect(w, web, st);
                st.lowlink[v] = st.lowlink[v].min(st.lowlink[w]);
            } else if st.on_stack[w] {
                st.lowlink[v] = st.lowlink[v].min(st.indices[w].unwrap());
            }
        }

        if Some(st.lowlink[v]) == st.indices[v] {
            let mut size = 0usize;
            while let Some(w) = st.stack.pop() {
                st.on_stack[w] = false;
                size += 1;
                if w == v {
                    break;
                }
            }
            if size > 1 {
                st.sccs += 1;
            }
        }
    }

    let n = web.species_count();
    let mut st = State {
        idx: 0,
        indices: vec![None; n],
        lowlink: vec![0; n],
        on_stack: vec![false; n],
        stack: Vec::new(),
        sccs: 0,
    };
    for v in 0..n {
        if st.indices[v].is_none() {
            strongconnect(v, web, &mut st);
        }
    }
    st.sccs
}
