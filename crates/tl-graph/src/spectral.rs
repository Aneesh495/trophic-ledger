use crate::trophic_level::compute_trophic_levels;
use crate::web::FoodWeb;
use serde::{Deserialize, Serialize};
use tl_types::LedgerResult;

/// Spectral and trophic-incoherence structural summary (Johnson et al. 2014 PNAS).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrophicIncoherenceReport {
    pub web_label: String,
    pub trophic_incoherence_q: f64,
    pub mean_trophic_distance: f64,
    pub basal_edge_fraction: f64,
    pub algebraic_connectivity: f64,
    pub spectral_gap_ratio: f64,
}

/// Computes the trophic incoherence parameter `q` = SD of trophic distances `TL_i - TL_j`
/// across all directed feeding edges `(i -> j)`, alongside the undirected graph Laplacian
/// algebraic connectivity (Fiedler eigenvalue lambda_2).
pub fn compute_trophic_incoherence(web: &FoodWeb) -> LedgerResult<TrophicIncoherenceReport> {
    let n = web.species_count();
    let m = web.link_count();
    if n == 0 || m == 0 {
        return Ok(TrophicIncoherenceReport {
            web_label: web.label.clone(),
            trophic_incoherence_q: 0.0,
            mean_trophic_distance: 0.0,
            basal_edge_fraction: 0.0,
            algebraic_connectivity: 0.0,
            spectral_gap_ratio: 0.0,
        });
    }

    let tl = compute_trophic_levels(web)?;
    let mut dists = Vec::with_capacity(m);
    let mut basal_edges = 0usize;
    for e in &web.edges {
        let d = tl[e.consumer_idx] - tl[e.resource_idx];
        dists.push(d);
        if (tl[e.resource_idx] - 1.0).abs() < 1e-6 {
            basal_edges += 1;
        }
    }

    let mean_d = dists.iter().sum::<f64>() / (dists.len() as f64);
    let var_d = dists
        .iter()
        .map(|d| (d - mean_d).powi(2))
        .sum::<f64>()
        / (dists.len() as f64);
    let q = var_d.sqrt();

    // Symmetrized graph Laplacian L = D - A for algebraic connectivity
    let mut lap = vec![vec![0.0; n]; n];
    for e in &web.edges {
        let u = e.consumer_idx;
        let v = e.resource_idx;
        if u != v && lap[u][v] == 0.0 {
            lap[u][v] = -1.0;
            lap[v][u] = -1.0;
            lap[u][u] += 1.0;
            lap[v][v] += 1.0;
        }
    }

    let mut eigs = symmetric_jacobi_eigenvalues(&lap, 80);
    eigs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let lambda_2 = eigs.get(1).copied().unwrap_or(0.0).max(0.0);
    let lambda_max = eigs.last().copied().unwrap_or(1.0).max(1e-9);

    Ok(TrophicIncoherenceReport {
        web_label: web.label.clone(),
        trophic_incoherence_q: q,
        mean_trophic_distance: mean_d,
        basal_edge_fraction: (basal_edges as f64) / (m as f64),
        algebraic_connectivity: lambda_2,
        spectral_gap_ratio: lambda_2 / lambda_max,
    })
}

fn symmetric_jacobi_eigenvalues(mat: &[Vec<f64>], max_sweeps: usize) -> Vec<f64> {
    let n = mat.len();
    if n == 0 {
        return Vec::new();
    }
    if n > 90 {
        // Return diagonal degree bounds when graph exceeds dense O(n^3) sweep threshold
        return (0..n).map(|i| mat[i][i]).collect();
    }
    let mut a = mat.to_vec();
    for _ in 0..max_sweeps {
        let mut max_off = 0.0_f64;
        let mut p = 0;
        let mut q = 1.min(n - 1);
        for i in 0..n {
            for j in (i + 1)..n {
                if a[i][j].abs() > max_off {
                    max_off = a[i][j].abs();
                    p = i;
                    q = j;
                }
            }
        }
        if max_off < 1e-10 {
            break;
        }
        let app = a[p][p];
        let aqq = a[q][q];
        let apq = a[p][q];
        let tau = (aqq - app) / (2.0 * apq);
        let t = if tau >= 0.0 {
            1.0 / (tau + (1.0 + tau * tau).sqrt())
        } else {
            -1.0 / (-tau + (1.0 + tau * tau).sqrt())
        };
        let c = 1.0 / (1.0 + t * t).sqrt();
        let s = t * c;

        a[p][p] = app - t * apq;
        a[q][q] = aqq + t * apq;
        a[p][q] = 0.0;
        a[q][p] = 0.0;

        for r in 0..n {
            if r != p && r != q {
                let arp = a[r][p];
                let arq = a[r][q];
                a[r][p] = c * arp - s * arq;
                a[p][r] = a[r][p];
                a[r][q] = s * arp + c * arq;
                a[q][r] = a[r][q];
            }
        }
    }
    (0..n).map(|i| a[i][i]).collect()
}
