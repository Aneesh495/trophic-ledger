use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use tl_types::TaxonId;

/// Bipartite spectral SVD embeddings computed strictly on training-fold feeding edges
/// (`D = U * Sigma * V^T`) capturing latent consumer foraging niches and prey vulnerabilities.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BipartiteSpectralEmbeddings {
    pub rank: usize,
    pub taxon_to_idx: BTreeMap<TaxonId, usize>,
    pub consumer_factors: Vec<Vec<f64>>,
    pub resource_factors: Vec<Vec<f64>>,
    pub singular_values: Vec<f64>,
}

impl BipartiteSpectralEmbeddings {
    /// Fits rank-`k` deflated power-iteration SVD over directed `(consumer, resource)` edges.
    pub fn fit(edges: &BTreeSet<(TaxonId, TaxonId)>, rank: usize) -> Self {
        let mut taxa_set: BTreeSet<TaxonId> = BTreeSet::new();
        for (c, r) in edges {
            taxa_set.insert(c.clone());
            taxa_set.insert(r.clone());
        }
        let taxa: Vec<TaxonId> = taxa_set.into_iter().collect();
        let n = taxa.len();
        let taxon_to_idx: BTreeMap<TaxonId, usize> =
            taxa.into_iter().enumerate().map(|(i, t)| (t, i)).collect();
        let k = rank.min(n).max(1);

        if n == 0 || edges.is_empty() {
            return Self {
                rank: k,
                taxon_to_idx,
                consumer_factors: Vec::new(),
                resource_factors: Vec::new(),
                singular_values: Vec::new(),
            };
        }

        // Build normalized symmetric-degree bipartite matrix A[c][r]
        let mut deg_c = vec![0.0_f64; n];
        let mut deg_r = vec![0.0_f64; n];
        for (c, r) in edges {
            deg_c[taxon_to_idx[c]] += 1.0;
            deg_r[taxon_to_idx[r]] += 1.0;
        }
        let mut mat = vec![vec![0.0; n]; n];
        for (c, r) in edges {
            let ci = taxon_to_idx[c];
            let ri = taxon_to_idx[r];
            mat[ci][ri] = 1.0 / (deg_c[ci] * deg_r[ri]).sqrt().max(1e-6);
        }

        let mut u_vecs = vec![vec![0.0; k]; n];
        let mut v_vecs = vec![vec![0.0; k]; n];
        let mut sigmas = vec![0.0; k];

        for comp in 0..k {
            let mut u: Vec<f64> = (0..n).map(|i| 1.0 / ((i + 1) as f64).sqrt()).collect();
            normalize_vec(&mut u);
            let mut v = vec![0.0; n];
            let mut sigma = 0.0;

            for _ in 0..35 {
                // v = M^T u
                v.fill(0.0);
                for (i, row) in mat.iter().enumerate() {
                    let ui = u[i];
                    if ui.abs() > 0.0 {
                        for (j, &mij) in row.iter().enumerate() {
                            v[j] += mij * ui;
                        }
                    }
                }
                normalize_vec(&mut v);

                // u = M v
                u.fill(0.0);
                for (i, row) in mat.iter().enumerate() {
                    let mut s = 0.0;
                    for (j, &mij) in row.iter().enumerate() {
                        s += mij * v[j];
                    }
                    u[i] = s;
                }
                sigma = norm_vec(&u);
                if sigma > 1e-12 {
                    for ui in &mut u {
                        *ui /= sigma;
                    }
                } else {
                    break;
                }
            }

            sigmas[comp] = sigma;
            let scale = sigma.sqrt();
            for i in 0..n {
                u_vecs[i][comp] = u[i] * scale;
                v_vecs[i][comp] = v[i] * scale;
            }
            // Deflate matrix: M <- M - sigma * u v^T
            for i in 0..n {
                for j in 0..n {
                    mat[i][j] -= sigma * u[i] * v[j];
                }
            }
        }

        Self {
            rank: k,
            taxon_to_idx,
            consumer_factors: u_vecs,
            resource_factors: v_vecs,
            singular_values: sigmas,
        }
    }

    /// Computes bilinear spectral dot-product affinity between `consumer` and `resource`.
    pub fn pair_affinity(&self, consumer: &TaxonId, resource: &TaxonId) -> f64 {
        let (Some(&ci), Some(&ri)) = (self.taxon_to_idx.get(consumer), self.taxon_to_idx.get(resource))
        else {
            return 0.0;
        };
        self.consumer_factors[ci]
            .iter()
            .zip(self.resource_factors[ri].iter())
            .map(|(a, b)| a * b)
            .sum()
    }
}

fn norm_vec(v: &[f64]) -> f64 {
    v.iter().map(|x| x * x).sum::<f64>().sqrt()
}

fn normalize_vec(v: &mut [f64]) {
    let n = norm_vec(v);
    if n > 1e-12 {
        for x in v {
            *x /= n;
        }
    }
}
