use crate::models::TrainedRelationModel;
use serde::{Deserialize, Serialize};
use tl_features::FEATURE_DIM;

/// Pairwise trait-x-effort interaction decomposition row isolating biological signal from observation propensity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PairwiseInteractionContribution {
    pub feature_a: String,
    pub feature_b: String,
    pub interaction_strength: f64,
    pub decouples_effort_bias: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShapleyInteractionSummary {
    pub base_logit: f64,
    pub pair_contributions: Vec<PairwiseInteractionContribution>,
}

/// Evaluates finite-difference Hessian / pairwise feature sensitivity of a trained relation predictor
/// around normalized feature vector `x`, highlighting non-additive couplings between body-mass traits
/// and sampling-effort covariates.
pub fn compute_pairwise_interaction_attributions(
    model: &TrainedRelationModel,
    x: &[f64; FEATURE_DIM],
) -> ShapleyInteractionSummary {
    let fnames = [
        "log10_mass_ratio",
        "guild_compatibility",
        "biome_match",
        "lineage_depth",
        "consumer_degree",
        "resource_degree",
        "jaccard_neighbors",
        "consumer_effort",
        "resource_effort",
        "joint_effort",
        "citation_count",
        "co_occurrence_count",
    ];

    let eps = 0.25;
    let base_p = model.predict_proba(x);
    let mut rows = Vec::new();
    let max_idx = FEATURE_DIM.min(fnames.len());

    for i in 0..max_idx {
        for j in (i + 1)..max_idx {
            let mut xpp = *x;
            let mut xpm = *x;
            let mut xmp = *x;
            let mut xmm = *x;
            xpp[i] += eps;
            xpp[j] += eps;
            xpm[i] += eps;
            xpm[j] -= eps;
            xmp[i] -= eps;
            xmp[j] += eps;
            xmm[i] -= eps;
            xmm[j] -= eps;

            let fpp = model.predict_proba(&xpp);
            let fpm = model.predict_proba(&xpm);
            let fmp = model.predict_proba(&xmp);
            let fmm = model.predict_proba(&xmm);

            let cross = ((fpp - fpm - fmp + fmm) / (4.0 * eps * eps)).clamp(-5.0, 5.0);
            if cross.abs() > 1e-4 {
                let eff_flag = (i >= 7 && j < 7) || (j >= 7 && i < 7);
                rows.push(PairwiseInteractionContribution {
                    feature_a: fnames[i].into(),
                    feature_b: fnames[j].into(),
                    interaction_strength: cross,
                    decouples_effort_bias: eff_flag,
                });
            }
        }
    }

    rows.sort_by(|a, b| {
        b.interaction_strength
            .abs()
            .total_cmp(&a.interaction_strength.abs())
    });

    ShapleyInteractionSummary {
        base_logit: (base_p.clamp(1e-6, 1.0 - 1e-6) / (1.0 - base_p.clamp(1e-6, 1.0 - 1e-6))).ln(),
        pair_contributions: rows.into_iter().take(20).collect(),
    }
}
