use crate::signatures::{IsotopeMeasurement, TrophicDiscriminationFactor};
use rand::Rng;
use rand_chacha::rand_core::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use tl_types::taxonomy::TaxonId;
use tl_types::{LedgerError, LedgerResult};

/// Two-baseline stable-isotope trophic position result (Post 2002 equation).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TwoBaselineTpResult {
    pub consumer_taxon_id: TaxonId,
    pub trophic_position_mean: f64,
    pub trophic_position_sd: f64,
    pub q025: f64,
    pub q975: f64,
    /// Estimated baseline-1 carbon reliance alpha in [0, 1].
    pub alpha_baseline1: f64,
}

/// Layman et al. (2007) community-wide isotopic niche breadth metrics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LaymanNicheMetrics {
    pub taxon_count: usize,
    pub nitrogen_range_nr: f64,
    pub carbon_range_cr: f64,
    pub convex_hull_area_ta: f64,
    pub centroid_distance_cd: f64,
    pub mean_nearest_neighbor_dist_mnnd: f64,
    pub sd_nearest_neighbor_dist_sdnnd: f64,
}

fn normal_sample<R: Rng>(rng: &mut R) -> f64 {
    let u1 = rng.gen::<f64>().clamp(1e-12, 1.0 - 1e-12);
    let u2 = rng.gen::<f64>();
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

/// Estimates continuous trophic position via Post (2002) two-baseline formulation:
/// `alpha = (d13C_consumer - d13C_base2) / (d13C_base1 - d13C_base2)`,
/// `TP = lambda_base + (d15N_consumer - [d15N_base1 * alpha + d15N_base2 * (1 - alpha)]) / Delta_15N`.
pub fn estimate_two_baseline_tp(
    consumer_taxon_id: TaxonId,
    consumer_d13c: f64,
    consumer_d15n: f64,
    base1_d13c: f64,
    base1_d15n: f64,
    base2_d13c: f64,
    base2_d15n: f64,
    lambda_base: f64,
    tdf: &TrophicDiscriminationFactor,
    seed: u64,
    mc_draws: usize,
) -> LedgerResult<TwoBaselineTpResult> {
    if tdf.delta_15n <= 0.1 {
        return Err(LedgerError::InvalidConfigValue {
            field: "delta_15n".into(),
            reason: "trophic discrimination factor delta_15N must exceed 0.1".into(),
        });
    }
    let denom_c = base1_d13c - base2_d13c;
    let point_alpha = if denom_c.abs() < 1e-4 {
        0.5
    } else {
        ((consumer_d13c - base2_d13c) / denom_c).clamp(0.0, 1.0)
    };

    let draws = mc_draws.max(200);
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut tps = Vec::with_capacity(draws);

    for _ in 0..draws {
        let dc = consumer_d13c + normal_sample(&mut rng) * 0.25;
        let dn = consumer_d15n + normal_sample(&mut rng) * 0.25;
        let b1c = base1_d13c + normal_sample(&mut rng) * 0.30;
        let b2c = base2_d13c + normal_sample(&mut rng) * 0.30;
        let b1n = base1_d15n + normal_sample(&mut rng) * 0.30;
        let b2n = base2_d15n + normal_sample(&mut rng) * 0.30;
        let deltan = (tdf.delta_15n + normal_sample(&mut rng) * tdf.delta_15n_sd).max(1.2);
        let alpha = if (b1c - b2c).abs() < 1e-4 {
            0.5
        } else {
            ((dc - b2c) / (b1c - b2c)).clamp(0.0, 1.0)
        };
        let tp = lambda_base + (dn - (b1n * alpha + b2n * (1.0 - alpha))) / deltan;
        tps.push(tp.max(1.0));
    }

    tps.sort_by(|a, b| a.total_cmp(b));
    let mean = tps.iter().sum::<f64>() / tps.len() as f64;
    let var = tps.iter().map(|&v| (v - mean).powi(2)).sum::<f64>() / (tps.len() - 1) as f64;
    let q025 = tps[((tps.len() - 1) as f64 * 0.025).round() as usize];
    let q975 = tps[((tps.len() - 1) as f64 * 0.975).round() as usize];

    Ok(TwoBaselineTpResult {
        consumer_taxon_id,
        trophic_position_mean: mean,
        trophic_position_sd: var.sqrt(),
        q025,
        q975,
        alpha_baseline1: point_alpha,
    })
}

fn cross(o: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
}

/// Computes monotone-chain 2D convex hull total area (Layman's TA) in `(d13C, d15N)` space.
fn convex_hull_area(points: &[(f64, f64)]) -> f64 {
    if points.len() < 3 {
        return 0.0;
    }
    let mut pts = points.to_vec();
    pts.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    pts.dedup_by(|a, b| (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9);
    if pts.len() < 3 {
        return 0.0;
    }
    let mut lower = Vec::new();
    for &p in &pts {
        while lower.len() >= 2 && cross(lower[lower.len() - 2], lower[lower.len() - 1], p) <= 0.0 {
            lower.pop();
        }
        lower.push(p);
    }
    let mut upper = Vec::new();
    for &p in pts.iter().rev() {
        while upper.len() >= 2 && cross(upper[upper.len() - 2], upper[upper.len() - 1], p) <= 0.0 {
            upper.pop();
        }
        upper.push(p);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    let mut area2 = 0.0;
    for i in 0..lower.len() {
        let j = (i + 1) % lower.len();
        area2 += lower[i].0 * lower[j].1 - lower[j].0 * lower[i].1;
    }
    0.5 * area2.abs()
}

/// Computes Layman et al. (2007) isotopic niche width metrics from taxon mean centroids.
pub fn compute_layman_niche_metrics(samples: &[IsotopeMeasurement]) -> LaymanNicheMetrics {
    let mut by_taxon = std::collections::BTreeMap::<TaxonId, Vec<(f64, f64)>>::new();
    for s in samples {
        by_taxon
            .entry(s.taxon_id.clone())
            .or_default()
            .push((s.d13c_permil, s.d15n_permil));
    }
    let centroids: Vec<(f64, f64)> = by_taxon
        .values()
        .map(|pts| {
            let n = pts.len() as f64;
            (
                pts.iter().map(|p| p.0).sum::<f64>() / n,
                pts.iter().map(|p| p.1).sum::<f64>() / n,
            )
        })
        .collect();

    if centroids.is_empty() {
        return LaymanNicheMetrics {
            taxon_count: 0,
            nitrogen_range_nr: 0.0,
            carbon_range_cr: 0.0,
            convex_hull_area_ta: 0.0,
            centroid_distance_cd: 0.0,
            mean_nearest_neighbor_dist_mnnd: 0.0,
            sd_nearest_neighbor_dist_sdnnd: 0.0,
        };
    }

    let min_c = centroids.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
    let max_c = centroids.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max);
    let min_n = centroids.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
    let max_n = centroids.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);

    let cx = centroids.iter().map(|p| p.0).sum::<f64>() / centroids.len() as f64;
    let cy = centroids.iter().map(|p| p.1).sum::<f64>() / centroids.len() as f64;
    let cd = centroids
        .iter()
        .map(|p| ((p.0 - cx).powi(2) + (p.1 - cy).powi(2)).sqrt())
        .sum::<f64>()
        / centroids.len() as f64;

    let mut nnds = Vec::new();
    for i in 0..centroids.len() {
        let mut best = f64::INFINITY;
        for j in 0..centroids.len() {
            if i != j {
                let d = ((centroids[i].0 - centroids[j].0).powi(2)
                    + (centroids[i].1 - centroids[j].1).powi(2))
                .sqrt();
                best = best.min(d);
            }
        }
        if best.is_finite() {
            nnds.push(best);
        }
    }
    let mnnd = if nnds.is_empty() {
        0.0
    } else {
        nnds.iter().sum::<f64>() / nnds.len() as f64
    };
    let sdnnd = if nnds.len() > 1 {
        (nnds.iter().map(|&d| (d - mnnd).powi(2)).sum::<f64>() / (nnds.len() - 1) as f64).sqrt()
    } else {
        0.0
    };

    LaymanNicheMetrics {
        taxon_count: centroids.len(),
        nitrogen_range_nr: max_n - min_n,
        carbon_range_cr: max_c - min_c,
        convex_hull_area_ta: convex_hull_area(&centroids),
        centroid_distance_cd: cd,
        mean_nearest_neighbor_dist_mnnd: mnnd,
        sd_nearest_neighbor_dist_sdnnd: sdnnd,
    }
}
