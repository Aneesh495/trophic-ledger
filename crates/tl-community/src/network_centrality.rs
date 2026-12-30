use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use tl_graph::FoodWeb;
use tl_types::taxonomy::TaxonId;

/// Topological importance scores (Brandes unweighted betweenness + degree + PageRank energy flow).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaxonNetworkCentrality {
    pub taxon_id: TaxonId,
    pub accepted_name: String,
    pub in_degree_prey: usize,
    pub out_degree_predators: usize,
    pub betweenness_centrality: f64,
    pub flow_pagerank: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WebCentralitySummary {
    pub web_label: String,
    pub species_evaluated: usize,
    pub betweenness_centralization: f64,
    pub top_connectors: Vec<TaxonNetworkCentrality>,
}

/// Evaluates Brandes (2001) shortest-path betweenness centrality and iterative PageRank
/// along directed resource -> consumer feeding pathways.
pub fn compute_web_network_centralities(web: &FoodWeb) -> WebCentralitySummary {
    let n = web.nodes.len();
    if n == 0 {
        return WebCentralitySummary {
            web_label: web.label.clone(),
            species_evaluated: 0,
            betweenness_centralization: 0.0,
            top_connectors: Vec::new(),
        };
    }

    let mut adj = vec![Vec::new(); n];
    let mut in_deg = vec![0usize; n];
    let mut out_deg = vec![0usize; n];
    for e in &web.edges {
        if e.consumer_idx != e.resource_idx {
            // Undirected neighborhood for Brandes trophic pathway mediation
            adj[e.resource_idx].push(e.consumer_idx);
            adj[e.consumer_idx].push(e.resource_idx);
            in_deg[e.consumer_idx] += 1;
            out_deg[e.resource_idx] += 1;
        }
    }
    for row in &mut adj {
        row.sort_unstable();
        row.dedup();
    }

    // Brandes algorithm (O(V * E))
    let mut cb = vec![0.0_f64; n];
    // The stated unweighted centrality is exact: every vertex is a source.
    // Truncating the first 200 made the metric depend on vertex ordering.
    for s in 0..n {
        let mut stack = Vec::new();
        let mut pred: Vec<Vec<usize>> = vec![Vec::new(); n];
        let mut sigma = vec![0.0_f64; n];
        let mut dist = vec![-1_isize; n];
        sigma[s] = 1.0;
        dist[s] = 0;

        let mut q = VecDeque::new();
        q.push_back(s);
        while let Some(v) = q.pop_front() {
            stack.push(v);
            for &w in &adj[v] {
                if dist[w] < 0 {
                    q.push_back(w);
                    dist[w] = dist[v] + 1;
                }
                if dist[w] == dist[v] + 1 {
                    sigma[w] += sigma[v];
                    pred[w].push(v);
                }
            }
        }

        let mut delta = vec![0.0_f64; n];
        while let Some(w) = stack.pop() {
            for &v in &pred[w] {
                delta[v] += (sigma[v] / sigma[w].max(1e-12)) * (1.0 + delta[w]);
            }
            if w != s {
                cb[w] += delta[w];
            }
        }
    }

    let norm = if n > 2 { ((n - 1) * (n - 2)) as f64 } else { 1.0 };
    for val in &mut cb {
        *val /= norm;
    }

    // Power-iteration flow PageRank along resource -> consumer directed edges
    let mut dir_out = vec![Vec::new(); n];
    for e in &web.edges {
        if e.resource_idx != e.consumer_idx {
            dir_out[e.resource_idx].push(e.consumer_idx);
        }
    }
    let mut pr = vec![1.0 / n as f64; n];
    let d = 0.85;
    for _ in 0..30 {
        let mut next = vec![(1.0 - d) / n as f64; n];
        let mut dangling = 0.0;
        for u in 0..n {
            if dir_out[u].is_empty() {
                dangling += pr[u];
            } else {
                let share = d * pr[u] / dir_out[u].len() as f64;
                for &v in &dir_out[u] {
                    next[v] += share;
                }
            }
        }
        let d_add = d * dangling / n as f64;
        for val in &mut next {
            *val += d_add;
        }
        pr = next;
    }

    let max_cb = cb.iter().copied().fold(0.0_f64, f64::max);
    let cent = if n > 1 {
        cb.iter().map(|&c| max_cb - c).sum::<f64>() / (n - 1) as f64
    } else {
        0.0
    };

    let mut rows: Vec<TaxonNetworkCentrality> = (0..n)
        .map(|i| TaxonNetworkCentrality {
            taxon_id: web.nodes[i].taxon_id.clone(),
            accepted_name: web.nodes[i].accepted_name.clone(),
            in_degree_prey: in_deg[i],
            out_degree_predators: out_deg[i],
            betweenness_centrality: cb[i],
            flow_pagerank: pr[i],
        })
        .collect();
    rows.sort_by(|a, b| b.betweenness_centrality.total_cmp(&a.betweenness_centrality));

    WebCentralitySummary {
        web_label: web.label.clone(),
        species_evaluated: n,
        betweenness_centralization: cent,
        top_connectors: rows.into_iter().take(25).collect(),
    }
}
