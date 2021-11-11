use crate::web::FoodWeb;
use rand::Rng;
use rand_chacha::rand_core::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use tl_types::LedgerResult;

/// Canonical 3-species trophic motif counts and standardized null z-scores (Stouffer et al. 2007).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TriadMotifZScores {
    pub web_label: String,
    pub species_evaluated: usize,
    pub tri_trophic_chain_s1: usize,
    pub omnivory_loop_s2: usize,
    pub cyclic_loop_s3: usize,
    pub exploitative_competition_s4: usize,
    pub apparent_competition_s5: usize,
    pub z_s1_chain: f64,
    pub z_s2_omnivory: f64,
    pub z_s4_exploitative: f64,
    pub z_s5_apparent: f64,
    pub z_s3_cycle: f64,
}

fn count_5_motifs(n: usize, adj: &[Vec<bool>]) -> [usize; 5] {
    // [S1 chain, S2 omnivory, S3 3-cycle, S4 exploitative competition, S5 apparent competition]
    let mut counts = [0usize; 5];
    let limit = n.min(90);
    for a in 0..limit {
        for b in (a + 1)..limit {
            for c in (b + 1)..limit {
                // Edge bits among ordered (a,b,c) -> classify canonical non-isomorphic directed triads
                let mut deg = 0usize;
                let pairs = [(a, b), (b, a), (a, c), (c, a), (b, c), (c, b)];
                for &(u, v) in &pairs {
                    if adj[u][v] {
                        deg += 1;
                    }
                }
                if deg < 2 || deg > 3 {
                    continue;
                }
                if deg == 2 {
                    // Check out-degrees among the 3 vertices
                    let nodes = [a, b, c];
                    let outs: Vec<usize> = nodes
                        .iter()
                        .map(|&u| nodes.iter().filter(|&&v| u != v && adj[u][v]).count())
                        .collect();
                    let ins: Vec<usize> = nodes
                        .iter()
                        .map(|&v| nodes.iter().filter(|&&u| u != v && adj[u][v]).count())
                        .collect();
                    if outs.contains(&2) {
                        // One consumer feeds on two prey -> apparent competition S5
                        counts[4] += 1;
                    } else if ins.contains(&2) {
                        // Two consumers share one prey -> exploitative competition S4
                        counts[3] += 1;
                    } else if outs.contains(&1) && ins.contains(&1) {
                        // Linear chain u -> v -> w (no mutual edge) -> S1
                        counts[0] += 1;
                    }
                } else if deg == 3 {
                    // Distinguish transitive omnivory triangle (S2) from directed 3-cycle (S3)
                    let nodes = [a, b, c];
                    let is_cycle = (adj[a][b] && adj[b][c] && adj[c][a])
                        || (adj[a][c] && adj[c][b] && adj[b][a]);
                    let has_bidirectional = (adj[a][b] && adj[b][a])
                        || (adj[a][c] && adj[c][a])
                        || (adj[b][c] && adj[c][b]);
                    if is_cycle && !has_bidirectional {
                        counts[2] += 1;
                    } else if !has_bidirectional
                        && nodes.iter().any(|&u| nodes.iter().filter(|&&v| u != v && adj[u][v]).count() == 2)
                    {
                        counts[1] += 1;
                    }
                }
            }
        }
    }
    counts
}

/// Computes canonical 3-node ecological motif profiles (S1..S5) and standardizes them
/// against degree-preserving configuration switching null webs.
pub fn compute_triad_motif_z_scores(
    web: &FoodWeb,
    null_replicates: usize,
    seed: u64,
) -> LedgerResult<TriadMotifZScores> {
    let n = web.nodes.len();
    let mut adj = vec![vec![false; n]; n];
    let mut edge_list: Vec<(usize, usize)> = Vec::new();
    let mut seen = BTreeSet::new();
    for e in &web.edges {
        if e.consumer_idx != e.resource_idx && seen.insert((e.consumer_idx, e.resource_idx)) {
            adj[e.consumer_idx][e.resource_idx] = true;
            edge_list.push((e.consumer_idx, e.resource_idx));
        }
    }

    let obs = count_5_motifs(n, &adj);
    let reps = null_replicates.max(4).min(30);
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut null_samples = vec![Vec::with_capacity(reps); 5];

    for _ in 0..reps {
        let mut radj = vec![vec![false; n]; n];
        let mut redges = edge_list.clone();
        for &(u, v) in &redges {
            radj[u][v] = true;
        }
        let swaps = redges.len().saturating_mul(4).min(2000);
        if redges.len() >= 2 {
            for _ in 0..swaps {
                let i = rng.gen_range(0..redges.len());
                let j = rng.gen_range(0..redges.len());
                if i == j {
                    continue;
                }
                let (u1, v1) = redges[i];
                let (u2, v2) = redges[j];
                if u1 == v2 || u2 == v1 || radj[u1][v2] || radj[u2][v1] {
                    continue;
                }
                radj[u1][v1] = false;
                radj[u2][v2] = false;
                radj[u1][v2] = true;
                radj[u2][v1] = true;
                redges[i] = (u1, v2);
                redges[j] = (u2, v1);
            }
        }
        let c = count_5_motifs(n, &radj);
        for m in 0..5 {
            null_samples[m].push(c[m] as f64);
        }
    }

    let z = |idx: usize| -> f64 {
        let vals = &null_samples[idx];
        let mean = vals.iter().sum::<f64>() / vals.len() as f64;
        let var = vals.iter().map(|&v| (v - mean).powi(2)).sum::<f64>() / vals.len().max(1) as f64;
        let sd = var.sqrt().max(1e-6);
        (obs[idx] as f64 - mean) / sd
    };

    Ok(TriadMotifZScores {
        web_label: web.label.clone(),
        species_evaluated: n.min(90),
        tri_trophic_chain_s1: obs[0],
        omnivory_loop_s2: obs[1],
        cyclic_loop_s3: obs[2],
        exploitative_competition_s4: obs[3],
        apparent_competition_s5: obs[4],
        z_s1_chain: z(0),
        z_s2_omnivory: z(1),
        z_s4_exploitative: z(3),
        z_s5_apparent: z(4),
        z_s3_cycle: z(2),
    })
}
