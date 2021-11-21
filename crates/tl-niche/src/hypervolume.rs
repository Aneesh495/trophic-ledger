use rand::Rng;
use rand_chacha::rand_core::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use tl_types::taxonomy::TaxonId;
use tl_types::{LedgerError, LedgerResult};

/// Standardized 3D trait-space coordinate `(log10_mass, trophic_level, log10_dispersal)`
/// used to estimate Hutchinsonian niche hypervolumes and functional diversity indices.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TraitCoordinate {
    pub taxon_id: TaxonId,
    pub log10_body_mass_g: f64,
    pub trophic_level: f64,
    pub log10_dispersal_km: f64,
}

/// Villeger et al. (2008) functional diversity indices in standardized trait hypervolume.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FunctionalDiversitySummary {
    pub species_count: usize,
    /// Bounding-adjusted Monte Carlo hypervolume occupied by >= 1 species KDE cloud.
    pub functional_richness_hypervolume: f64,
    /// Functional evenness based on minimum-spanning-tree edge uniformity (`FEve in [0, 1]`).
    pub functional_evenness_feve: f64,
    /// Functional divergence (`FDiv in [0, 1]`): biomass/species distance from trait centroid.
    pub functional_divergence_fdiv: f64,
    pub trait_centroid: [f64; 3],
}

fn dist3(a: &[f64; 3], b: &[f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// Computes Prim minimum spanning tree edge lengths on normalized 3D coordinates for FEve.
fn mst_edge_lengths(pts: &[[f64; 3]]) -> Vec<f64> {
    let n = pts.len();
    if n < 2 {
        return Vec::new();
    }
    let mut in_tree = vec![false; n];
    let mut min_d = vec![f64::INFINITY; n];
    in_tree[0] = true;
    for j in 1..n {
        min_d[j] = dist3(&pts[0], &pts[j]);
    }
    let mut edges = Vec::with_capacity(n - 1);
    for _ in 0..(n - 1) {
        let mut best_u = 0;
        let mut best_w = f64::INFINITY;
        for u in 0..n {
            if !in_tree[u] && min_d[u] < best_w {
                best_w = min_d[u];
                best_u = u;
            }
        }
        in_tree[best_u] = true;
        edges.push(best_w);
        for v in 0..n {
            if !in_tree[v] {
                let d = dist3(&pts[best_u], &pts[v]);
                if d < min_d[v] {
                    min_d[v] = d;
                }
            }
        }
    }
    edges
}

/// Evaluates standardized functional hypervolume (`FRic` KDE proxy), `FEve`, and `FDiv`.
pub fn compute_functional_hypervolume(
    traits: &[TraitCoordinate],
    seed: u64,
    mc_samples: usize,
) -> LedgerResult<FunctionalDiversitySummary> {
    if traits.len() < 3 {
        return Err(LedgerError::InvalidConfigValue {
            field: "traits".into(),
            reason: "functional hypervolume requires at least 3 species".into(),
        });
    }

    let n = traits.len() as f64;
    let raw: Vec<[f64; 3]> = traits
        .iter()
        .map(|t| [t.log10_body_mass_g, t.trophic_level, t.log10_dispersal_km])
        .collect();
    let mut mean = [0.0; 3];
    let mut sd = [0.0; 3];
    for p in &raw {
        for d in 0..3 {
            mean[d] += p[d] / n;
        }
    }
    for p in &raw {
        for d in 0..3 {
            sd[d] += (p[d] - mean[d]).powi(2) / n;
        }
    }
    for d in 0..3 {
        sd[d] = sd[d].sqrt().max(0.25);
    }

    let zpts: Vec<[f64; 3]> = raw
        .iter()
        .map(|p| [
            (p[0] - mean[0]) / sd[0],
            (p[1] - mean[1]) / sd[1],
            (p[2] - mean[2]) / sd[2],
        ])
        .collect();

    // FEve from Prim's Minimum Spanning Tree in z-standardized space
    let mst = mst_edge_lengths(&zpts);
    let tot_l: f64 = mst.iter().sum::<f64>().max(1e-12);
    let ew_target = 1.0 / (mst.len().max(1) as f64);
    let sum_min_ew: f64 = mst.iter().map(|&l| (l / tot_l).min(ew_target)).sum();
    let feve = if mst.len() > 1 {
        ((sum_min_ew - ew_target) / (1.0 - ew_target)).clamp(0.0, 1.0)
    } else {
        1.0
    };

    // FDiv: coefficient-bounded spread around standardized centroid
    let centroid = [0.0, 0.0, 0.0];
    let dists: Vec<f64> = zpts.iter().map(|p| dist3(p, &centroid)).collect();
    let d_mean = dists.iter().sum::<f64>() / n;
    let num_div: f64 = dists.iter().map(|&d| (d - d_mean).abs()).sum();
    let fdiv = if d_mean > 1e-12 {
        (1.0 - num_div / (dists.iter().sum::<f64>().max(1e-12))).clamp(0.0, 1.0)
    } else {
        0.0
    };

    // Monte Carlo Gaussian KDE volume estimate within bounding box [-3.2, 3.2]^3
    let bw = (n.powf(-1.0 / 7.0) * 0.85).clamp(0.35, 1.2);
    let draws = mc_samples.max(800);
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut inside = 0usize;
    let thresh = (-0.5 * 1.5_f64.powi(2)).exp();
    for _ in 0..draws {
        let probe = [
            rng.gen_range(-3.0..3.0),
            rng.gen_range(-3.0..3.0),
            rng.gen_range(-3.0..3.0),
        ];
        let hit = zpts
            .iter()
            .any(|pt| (-0.5 * dist3(&probe, pt).powi(2) / bw.powi(2)).exp() >= thresh);
        if hit {
            inside += 1;
        }
    }
    let box_vol = 6.0_f64.powi(3);
    let hypervolume = box_vol * (inside as f64 / draws as f64);

    Ok(FunctionalDiversitySummary {
        species_count: traits.len(),
        functional_richness_hypervolume: hypervolume,
        functional_evenness_feve: feve,
        functional_divergence_fdiv: fdiv,
        trait_centroid: mean,
    })
}
