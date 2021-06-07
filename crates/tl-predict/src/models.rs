use rand::Rng;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use tl_features::{FeatureMatrix, FEATURE_DIM, FEATURE_NAMES};
use tl_types::{LedgerResult, ModelConfig};

/// Model architecture family compared in Gate G03 relation prediction benchmarks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PredictorKind {
    AbundanceTaxonomyBaseline,
    BilinearTraitModel,
    GraphTraitMlp,
    GradientBoostedTrees,
}

impl PredictorKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::AbundanceTaxonomyBaseline => "Abundance+Taxonomy Logistic",
            Self::BilinearTraitModel => "Bilinear Trait Compatibility",
            Self::GraphTraitMlp => "Graph+Trait MLP (AdamW)",
            Self::GradientBoostedTrees => "Graph+Trait GBDT",
        }
    }
}

/// Auditable training receipt recording exact random seed, optimizer steps, and loss trajectory.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrainingReceipt {
    pub kind: PredictorKind,
    pub seed: u64,
    pub optimizer_steps: usize,
    pub epochs: usize,
    pub initial_train_loss: f64,
    pub final_train_loss: f64,
}

/// Serialized regression tree node used inside `GradientBoostedTrees`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TreeNode {
    pub feature_idx: Option<usize>,
    pub threshold: f64,
    pub value: f64,
    pub left: Option<Box<TreeNode>>,
    pub right: Option<Box<TreeNode>>,
}

impl TreeNode {
    fn predict(&self, x: &[f64; FEATURE_DIM]) -> f64 {
        match (self.feature_idx, &self.left, &self.right) {
            (Some(idx), Some(l), Some(r)) => {
                if x[idx] <= self.threshold {
                    l.predict(x)
                } else {
                    r.predict(x)
                }
            }
            _ => self.value,
        }
    }
}

/// Underlying learned parameters for any relation predictor variant.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ModelWeights {
    Linear {
        weights: Vec<f64>,
        bias: f64,
        active_dim: usize,
    },
    Bilinear {
        linear: Vec<f64>,
        factor_left: Vec<Vec<f64>>,
        factor_right: Vec<Vec<f64>>,
        bias: f64,
        rank: usize,
    },
    Mlp {
        w1: Vec<Vec<f64>>,
        b1: Vec<f64>,
        w2: Vec<Vec<f64>>,
        b2: Vec<f64>,
        w3: Vec<f64>,
        b3: f64,
    },
    Gbdt {
        base_logit: f64,
        learning_rate: f64,
        trees: Vec<TreeNode>,
    },
}

/// Complete trained model with feature standardization metadata and training receipt.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrainedRelationModel {
    pub kind: PredictorKind,
    pub weights: ModelWeights,
    pub receipt: TrainingReceipt,
    pub platt_a: f64,
    pub platt_b: f64,
    pub feature_means: [f64; FEATURE_DIM],
    pub feature_stds: [f64; FEATURE_DIM],
}

impl TrainedRelationModel {
    /// Predicts uncalibrated raw log-odds on standardized feature vector `x`.
    pub fn predict_logit(&self, x: &[f64; FEATURE_DIM]) -> f64 {
        match &self.weights {
            ModelWeights::Linear {
                weights,
                bias,
                active_dim,
            } => {
                let mut z = *bias;
                for i in 0..(*active_dim).min(FEATURE_DIM) {
                    z += weights[i] * x[i];
                }
                z
            }
            ModelWeights::Bilinear {
                linear,
                factor_left,
                factor_right,
                bias,
                rank,
            } => {
                let mut z = *bias;
                for i in 0..13.min(FEATURE_DIM) {
                    z += linear[i] * x[i];
                }
                // Cross interaction between consumer/abundance/taxonomy (0..8) and traits (8..13)
                for r in 0..*rank {
                    let u: f64 = (0..8).map(|i| factor_left[r][i] * x[i]).sum();
                    let v: f64 = (8..13).map(|j| factor_right[r][j - 8] * x[j]).sum();
                    z += u * v;
                }
                z
            }
            ModelWeights::Mlp {
                w1,
                b1,
                w2,
                b2,
                w3,
                b3,
            } => {
                let h1: Vec<f64> = (0..b1.len())
                    .map(|j| {
                        let z = b1[j] + (0..FEATURE_DIM).map(|i| w1[j][i] * x[i]).sum::<f64>();
                        silu(z)
                    })
                    .collect();
                let h2: Vec<f64> = (0..b2.len())
                    .map(|k| {
                        let z = b2[k] + (0..h1.len()).map(|j| w2[k][j] * h1[j]).sum::<f64>();
                        silu(z)
                    })
                    .collect();
                *b3 + (0..h2.len()).map(|k| w3[k] * h2[k]).sum::<f64>()
            }
            ModelWeights::Gbdt {
                base_logit,
                learning_rate,
                trees,
            } => {
                let mut z = *base_logit;
                for t in trees {
                    z += learning_rate * t.predict(x);
                }
                z
            }
        }
    }

    /// Predicts Platt-calibrated interaction probability in `[0.0, 1.0]`.
    pub fn predict_proba(&self, x: &[f64; FEATURE_DIM]) -> f64 {
        let logit = self.predict_logit(x);
        sigmoid(self.platt_a * logit + self.platt_b)
    }

    /// Computes finite-difference sensitivity attributions per feature name for explainability.
    pub fn explain_features(&self, x: &[f64; FEATURE_DIM]) -> Vec<(String, f64)> {
        let base = self.predict_logit(x);
        let mut out = Vec::with_capacity(FEATURE_DIM);
        for i in 0..FEATURE_DIM {
            let mut xp = *x;
            xp[i] += 0.25;
            let slope = (self.predict_logit(&xp) - base) / 0.25;
            out.push((FEATURE_NAMES[i].to_string(), slope * x[i]));
        }
        out.sort_by(|a, b| b.1.abs().partial_cmp(&a.1.abs()).unwrap_or(std::cmp::Ordering::Equal));
        out
    }
}

/// Trains a relation predictor from random initialization using the specified seed and config.
pub fn train_relation_model(
    kind: PredictorKind,
    matrix: &FeatureMatrix,
    train_indices: &[usize],
    cfg: &ModelConfig,
    seed: u64,
) -> LedgerResult<TrainedRelationModel> {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    match kind {
        PredictorKind::AbundanceTaxonomyBaseline => {
            train_linear_adam(kind, matrix, train_indices, 8, cfg, seed, &mut rng)
        }
        PredictorKind::BilinearTraitModel => {
            train_bilinear_adam(matrix, train_indices, cfg, seed, &mut rng)
        }
        PredictorKind::GraphTraitMlp => train_mlp_adamw(matrix, train_indices, cfg, seed, &mut rng),
        PredictorKind::GradientBoostedTrees => train_gbdt(matrix, train_indices, cfg, seed),
    }
}

fn train_linear_adam(
    kind: PredictorKind,
    matrix: &FeatureMatrix,
    train_indices: &[usize],
    active_dim: usize,
    cfg: &ModelConfig,
    seed: u64,
    rng: &mut ChaCha8Rng,
) -> LedgerResult<TrainedRelationModel> {
    let mut w: Vec<f64> = (0..active_dim).map(|_| rng.gen_range(-0.05..0.05)).collect();
    let mut b = 0.0_f64;
    let mut mw = vec![0.0; active_dim];
    let mut vw = vec![0.0; active_dim];
    let mut mb = 0.0;
    let mut vb = 0.0;
    let mut step = 0usize;
    let mut initial_loss = 0.0;
    let mut final_loss = 0.0;

    for epoch in 0..cfg.max_epochs {
        let mut gw = vec![0.0; active_dim];
        let mut gb = 0.0;
        let mut loss_sum = 0.0;
        let mut w_sum = 0.0;

        for &idx in train_indices {
            let x = &matrix.rows[idx];
            let y = matrix.labels[idx];
            let sw = matrix.weights[idx];
            let mut z = b;
            for i in 0..active_dim {
                z += w[i] * x[i];
            }
            let p = sigmoid(z).clamp(1e-7, 1.0 - 1e-7);
            loss_sum += sw * (-y * p.ln() - (1.0 - y) * (1.0 - p).ln());
            w_sum += sw;
            let err = sw * (p - y);
            gb += err;
            for i in 0..active_dim {
                gw[i] += err * x[i];
            }
        }
        let denom = w_sum.max(1.0);
        let loss = loss_sum / denom;
        if epoch == 0 {
            initial_loss = loss;
        }
        final_loss = loss;

        step += 1;
        adam_update_slice(&mut w, &gw, &mut mw, &mut vw, denom, cfg.learning_rate, cfg.l2_regularization, step);
        adam_update_scalar(&mut b, gb / denom, &mut mb, &mut vb, cfg.learning_rate, step);
    }

    Ok(TrainedRelationModel {
        kind,
        weights: ModelWeights::Linear {
            weights: w,
            bias: b,
            active_dim,
        },
        receipt: TrainingReceipt {
            kind,
            seed,
            optimizer_steps: step,
            epochs: cfg.max_epochs,
            initial_train_loss: initial_loss,
            final_train_loss: final_loss,
        },
        platt_a: 1.0,
        platt_b: 0.0,
        feature_means: matrix.feature_means,
        feature_stds: matrix.feature_stds,
    })
}

fn train_bilinear_adam(
    matrix: &FeatureMatrix,
    train_indices: &[usize],
    cfg: &ModelConfig,
    seed: u64,
    rng: &mut ChaCha8Rng,
) -> LedgerResult<TrainedRelationModel> {
    let rank = 4usize;
    let mut linear: Vec<f64> = (0..13).map(|_| rng.gen_range(-0.05..0.05)).collect();
    let mut factor_left: Vec<Vec<f64>> = (0..rank)
        .map(|_| (0..8).map(|_| rng.gen_range(-0.08..0.08)).collect())
        .collect();
    let mut factor_right: Vec<Vec<f64>> = (0..rank)
        .map(|_| (0..5).map(|_| rng.gen_range(-0.08..0.08)).collect())
        .collect();
    let mut bias = 0.0_f64;

    let mut m_lin = vec![0.0; 13];
    let mut v_lin = vec![0.0; 13];
    let mut m_fl = vec![vec![0.0; 8]; rank];
    let mut v_fl = vec![vec![0.0; 8]; rank];
    let mut m_fr = vec![vec![0.0; 5]; rank];
    let mut v_fr = vec![vec![0.0; 5]; rank];
    let mut mb = 0.0;
    let mut vb = 0.0;

    let mut step = 0usize;
    let mut initial_loss = 0.0;
    let mut final_loss = 0.0;

    for epoch in 0..cfg.max_epochs {
        let mut g_lin = vec![0.0; 13];
        let mut g_fl = vec![vec![0.0; 8]; rank];
        let mut g_fr = vec![vec![0.0; 5]; rank];
        let mut gb = 0.0;
        let mut loss_sum = 0.0;
        let mut w_sum = 0.0;

        for &idx in train_indices {
            let x = &matrix.rows[idx];
            let y = matrix.labels[idx];
            let sw = matrix.weights[idx];
            let mut z = bias;
            for i in 0..13 {
                z += linear[i] * x[i];
            }
            let mut u_vals = vec![0.0; rank];
            let mut v_vals = vec![0.0; rank];
            for r in 0..rank {
                u_vals[r] = (0..8).map(|i| factor_left[r][i] * x[i]).sum();
                v_vals[r] = (8..13).map(|j| factor_right[r][j - 8] * x[j]).sum();
                z += u_vals[r] * v_vals[r];
            }
            let p = sigmoid(z).clamp(1e-7, 1.0 - 1e-7);
            loss_sum += sw * (-y * p.ln() - (1.0 - y) * (1.0 - p).ln());
            w_sum += sw;
            let err = sw * (p - y);
            gb += err;
            for i in 0..13 {
                g_lin[i] += err * x[i];
            }
            for r in 0..rank {
                for i in 0..8 {
                    g_fl[r][i] += err * v_vals[r] * x[i];
                }
                for j in 0..5 {
                    g_fr[r][j] += err * u_vals[r] * x[j + 8];
                }
            }
        }
        let denom = w_sum.max(1.0);
        let loss = loss_sum / denom;
        if epoch == 0 {
            initial_loss = loss;
        }
        final_loss = loss;

        step += 1;
        adam_update_slice(&mut linear, &g_lin, &mut m_lin, &mut v_lin, denom, cfg.learning_rate, cfg.l2_regularization, step);
        for r in 0..rank {
            adam_update_slice(&mut factor_left[r], &g_fl[r], &mut m_fl[r], &mut v_fl[r], denom, cfg.learning_rate, cfg.l2_regularization, step);
            adam_update_slice(&mut factor_right[r], &g_fr[r], &mut m_fr[r], &mut v_fr[r], denom, cfg.learning_rate, cfg.l2_regularization, step);
        }
        adam_update_scalar(&mut bias, gb / denom, &mut mb, &mut vb, cfg.learning_rate, step);
    }

    Ok(TrainedRelationModel {
        kind: PredictorKind::BilinearTraitModel,
        weights: ModelWeights::Bilinear {
            linear,
            factor_left,
            factor_right,
            bias,
            rank,
        },
        receipt: TrainingReceipt {
            kind: PredictorKind::BilinearTraitModel,
            seed,
            optimizer_steps: step,
            epochs: cfg.max_epochs,
            initial_train_loss: initial_loss,
            final_train_loss: final_loss,
        },
        platt_a: 1.0,
        platt_b: 0.0,
        feature_means: matrix.feature_means,
        feature_stds: matrix.feature_stds,
    })
}

fn train_mlp_adamw(
    matrix: &FeatureMatrix,
    train_indices: &[usize],
    cfg: &ModelConfig,
    seed: u64,
    rng: &mut ChaCha8Rng,
) -> LedgerResult<TrainedRelationModel> {
    let h1_dim = 24usize;
    let h2_dim = 12usize;
    let s1 = (2.0 / FEATURE_DIM as f64).sqrt();
    let s2 = (2.0 / h1_dim as f64).sqrt();
    let s3 = (2.0 / h2_dim as f64).sqrt();

    let mut w1: Vec<Vec<f64>> = (0..h1_dim)
        .map(|_| (0..FEATURE_DIM).map(|_| rng.gen_range(-s1..s1)).collect())
        .collect();
    let mut b1 = vec![0.0; h1_dim];
    let mut w2: Vec<Vec<f64>> = (0..h2_dim)
        .map(|_| (0..h1_dim).map(|_| rng.gen_range(-s2..s2)).collect())
        .collect();
    let mut b2 = vec![0.0; h2_dim];
    let mut w3: Vec<f64> = (0..h2_dim).map(|_| rng.gen_range(-s3..s3)).collect();
    let mut b3 = 0.0_f64;

    let mut m_w1 = vec![vec![0.0; FEATURE_DIM]; h1_dim];
    let mut v_w1 = vec![vec![0.0; FEATURE_DIM]; h1_dim];
    let mut m_b1 = vec![0.0; h1_dim];
    let mut v_b1 = vec![0.0; h1_dim];
    let mut m_w2 = vec![vec![0.0; h1_dim]; h2_dim];
    let mut v_w2 = vec![vec![0.0; h1_dim]; h2_dim];
    let mut m_b2 = vec![0.0; h2_dim];
    let mut v_b2 = vec![0.0; h2_dim];
    let mut m_w3 = vec![0.0; h2_dim];
    let mut v_w3 = vec![0.0; h2_dim];
    let mut m_b3 = 0.0;
    let mut v_b3 = 0.0;

    let mut step = 0usize;
    let mut initial_loss = 0.0;
    let mut final_loss = 0.0;

    for epoch in 0..cfg.max_epochs {
        let mut gw1 = vec![vec![0.0; FEATURE_DIM]; h1_dim];
        let mut gb1 = vec![0.0; h1_dim];
        let mut gw2 = vec![vec![0.0; h1_dim]; h2_dim];
        let mut gb2 = vec![0.0; h2_dim];
        let mut gw3 = vec![0.0; h2_dim];
        let mut gb3 = 0.0;
        let mut loss_sum = 0.0;
        let mut w_sum = 0.0;

        for &idx in train_indices {
            let x = &matrix.rows[idx];
            let y = matrix.labels[idx];
            let sw = matrix.weights[idx];

            let mut z1 = vec![0.0; h1_dim];
            let mut a1 = vec![0.0; h1_dim];
            for j in 0..h1_dim {
                let mut z = b1[j];
                for i in 0..FEATURE_DIM {
                    z += w1[j][i] * x[i];
                }
                z1[j] = z;
                a1[j] = silu(z);
            }

            let mut z2 = vec![0.0; h2_dim];
            let mut a2 = vec![0.0; h2_dim];
            for k in 0..h2_dim {
                let mut z = b2[k];
                for j in 0..h1_dim {
                    z += w2[k][j] * a1[j];
                }
                z2[k] = z;
                a2[k] = silu(z);
            }

            let logit = b3 + (0..h2_dim).map(|k| w3[k] * a2[k]).sum::<f64>();
            let p = sigmoid(logit).clamp(1e-7, 1.0 - 1e-7);
            loss_sum += sw * (-y * p.ln() - (1.0 - y) * (1.0 - p).ln());
            w_sum += sw;

            let dz3 = sw * (p - y);
            gb3 += dz3;
            let mut da2 = vec![0.0; h2_dim];
            for k in 0..h2_dim {
                gw3[k] += dz3 * a2[k];
                da2[k] = dz3 * w3[k];
            }

            let mut da1 = vec![0.0; h1_dim];
            for k in 0..h2_dim {
                let dz2 = da2[k] * silu_grad(z2[k]);
                gb2[k] += dz2;
                for j in 0..h1_dim {
                    gw2[k][j] += dz2 * a1[j];
                    da1[j] += dz2 * w2[k][j];
                }
            }

            for j in 0..h1_dim {
                let dz1 = da1[j] * silu_grad(z1[j]);
                gb1[j] += dz1;
                for i in 0..FEATURE_DIM {
                    gw1[j][i] += dz1 * x[i];
                }
            }
        }

        let denom = w_sum.max(1.0);
        let loss = loss_sum / denom;
        if epoch == 0 {
            initial_loss = loss;
        }
        final_loss = loss;

        step += 1;
        let lr_t = cfg.learning_rate * (0.4 + 0.6 * (0.5 * (1.0 + (std::f64::consts::PI * (epoch as f64) / (cfg.max_epochs as f64)).cos())));
        for j in 0..h1_dim {
            adam_update_slice(&mut w1[j], &gw1[j], &mut m_w1[j], &mut v_w1[j], denom, lr_t, cfg.l2_regularization, step);
        }
        adam_update_slice(&mut b1, &gb1, &mut m_b1, &mut v_b1, denom, lr_t, 0.0, step);
        for k in 0..h2_dim {
            adam_update_slice(&mut w2[k], &gw2[k], &mut m_w2[k], &mut v_w2[k], denom, lr_t, cfg.l2_regularization, step);
        }
        adam_update_slice(&mut b2, &gb2, &mut m_b2, &mut v_b2, denom, lr_t, 0.0, step);
        adam_update_slice(&mut w3, &gw3, &mut m_w3, &mut v_w3, denom, lr_t, cfg.l2_regularization, step);
        adam_update_scalar(&mut b3, gb3 / denom, &mut m_b3, &mut v_b3, lr_t, step);
    }

    Ok(TrainedRelationModel {
        kind: PredictorKind::GraphTraitMlp,
        weights: ModelWeights::Mlp {
            w1,
            b1,
            w2,
            b2,
            w3,
            b3,
        },
        receipt: TrainingReceipt {
            kind: PredictorKind::GraphTraitMlp,
            seed,
            optimizer_steps: step,
            epochs: cfg.max_epochs,
            initial_train_loss: initial_loss,
            final_train_loss: final_loss,
        },
        platt_a: 1.0,
        platt_b: 0.0,
        feature_means: matrix.feature_means,
        feature_stds: matrix.feature_stds,
    })
}

fn train_gbdt(
    matrix: &FeatureMatrix,
    train_indices: &[usize],
    cfg: &ModelConfig,
    seed: u64,
) -> LedgerResult<TrainedRelationModel> {
    let n_trees = 24usize;
    let lr = 0.18;
    let lambda = (cfg.l2_regularization * 500.0).max(1.0);

    let mut pos_w = 0.0;
    let mut tot_w = 0.0;
    for &i in train_indices {
        pos_w += matrix.weights[i] * matrix.labels[i];
        tot_w += matrix.weights[i];
    }
    let prior = (pos_w / tot_w.max(1.0)).clamp(0.02, 0.98);
    let base_logit = (prior / (1.0 - prior)).ln();
    let mut logits = vec![base_logit; train_indices.len()];
    let mut initial_loss = 0.0;
    let mut final_loss = 0.0;
    let mut trees = Vec::with_capacity(n_trees);

    for t_idx in 0..n_trees {
        let mut grads = Vec::with_capacity(train_indices.len());
        let mut hess = Vec::with_capacity(train_indices.len());
        let mut loss_sum = 0.0;

        for (pos, &row_idx) in train_indices.iter().enumerate() {
            let p = sigmoid(logits[pos]).clamp(1e-7, 1.0 - 1e-7);
            let y = matrix.labels[row_idx];
            let sw = matrix.weights[row_idx];
            loss_sum += sw * (-y * p.ln() - (1.0 - y) * (1.0 - p).ln());
            grads.push(sw * (p - y));
            hess.push(sw * p * (1.0 - p));
        }
        let loss = loss_sum / tot_w.max(1.0);
        if t_idx == 0 {
            initial_loss = loss;
        }
        final_loss = loss;

        let local_idxs: Vec<usize> = (0..train_indices.len()).collect();
        let tree = fit_reg_tree(matrix, train_indices, &local_idxs, &grads, &hess, lambda, 0, 3);
        for (pos, &row_idx) in train_indices.iter().enumerate() {
            logits[pos] += lr * tree.predict(&matrix.rows[row_idx]);
        }
        trees.push(tree);
    }

    Ok(TrainedRelationModel {
        kind: PredictorKind::GradientBoostedTrees,
        weights: ModelWeights::Gbdt {
            base_logit,
            learning_rate: lr,
            trees,
        },
        receipt: TrainingReceipt {
            kind: PredictorKind::GradientBoostedTrees,
            seed,
            optimizer_steps: n_trees,
            epochs: n_trees,
            initial_train_loss: initial_loss,
            final_train_loss: final_loss,
        },
        platt_a: 1.0,
        platt_b: 0.0,
        feature_means: matrix.feature_means,
        feature_stds: matrix.feature_stds,
    })
}

fn fit_reg_tree(
    matrix: &FeatureMatrix,
    train_indices: &[usize],
    local_indices: &[usize],
    grads: &[f64],
    hess: &[f64],
    lambda: f64,
    depth: usize,
    max_depth: usize,
) -> TreeNode {
    let g_sum: f64 = local_indices.iter().map(|&i| grads[i]).sum();
    let h_sum: f64 = local_indices.iter().map(|&i| hess[i]).sum();
    let leaf_val = -g_sum / (h_sum + lambda).max(1e-6);

    if depth >= max_depth || local_indices.len() < 6 {
        return TreeNode {
            feature_idx: None,
            threshold: 0.0,
            value: leaf_val,
            left: None,
            right: None,
        };
    }

    let parent_score = (g_sum * g_sum) / (h_sum + lambda).max(1e-6);
    let mut best_gain = 1e-6;
    let mut best_feat = None;
    let mut best_thresh = 0.0;

    for f in 0..FEATURE_DIM {
        let mut vals: Vec<(f64, usize)> = local_indices
            .iter()
            .map(|&li| (matrix.rows[train_indices[li]][f], li))
            .collect();
        vals.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

        let mut g_left = 0.0;
        let mut h_left = 0.0;
        for pos in 0..(vals.len() - 1) {
            let li = vals[pos].1;
            g_left += grads[li];
            h_left += hess[li];
            if (vals[pos + 1].0 - vals[pos].0).abs() < 1e-9 || pos + 1 < 3 || vals.len() - pos - 1 < 3 {
                continue;
            }
            let g_right = g_sum - g_left;
            let h_right = h_sum - h_left;
            let gain = (g_left * g_left) / (h_left + lambda).max(1e-6)
                + (g_right * g_right) / (h_right + lambda).max(1e-6)
                - parent_score;
            if gain > best_gain {
                best_gain = gain;
                best_feat = Some(f);
                best_thresh = 0.5 * (vals[pos].0 + vals[pos + 1].0);
            }
        }
    }

    let Some(feat) = best_feat else {
        return TreeNode {
            feature_idx: None,
            threshold: 0.0,
            value: leaf_val,
            left: None,
            right: None,
        };
    };

    let mut left_idx = Vec::new();
    let mut right_idx = Vec::new();
    for &li in local_indices {
        if matrix.rows[train_indices[li]][feat] <= best_thresh {
            left_idx.push(li);
        } else {
            right_idx.push(li);
        }
    }

    TreeNode {
        feature_idx: Some(feat),
        threshold: best_thresh,
        value: leaf_val,
        left: Some(Box::new(fit_reg_tree(
            matrix,
            train_indices,
            &left_idx,
            grads,
            hess,
            lambda,
            depth + 1,
            max_depth,
        ))),
        right: Some(Box::new(fit_reg_tree(
            matrix,
            train_indices,
            &right_idx,
            grads,
            hess,
            lambda,
            depth + 1,
            max_depth,
        ))),
    }
}

pub fn sigmoid(z: f64) -> f64 {
    if z >= 0.0 {
        1.0 / (1.0 + (-z).exp())
    } else {
        let e = z.exp();
        e / (1.0 + e)
    }
}

fn silu(z: f64) -> f64 {
    z * sigmoid(z)
}

fn silu_grad(z: f64) -> f64 {
    let s = sigmoid(z);
    s * (1.0 + z * (1.0 - s))
}

fn adam_update_slice(
    params: &mut [f64],
    grads: &[f64],
    m: &mut [f64],
    v: &mut [f64],
    denom: f64,
    lr: f64,
    wd: f64,
    step: usize,
) {
    let b1: f64 = 0.9;
    let b2: f64 = 0.999;
    let eps = 1e-8;
    let b1_corr = 1.0 - b1.powi(step as i32);
    let b2_corr = 1.0 - b2.powi(step as i32);
    for i in 0..params.len() {
        let g = (grads[i] / denom).clamp(-5.0, 5.0);
        m[i] = b1 * m[i] + (1.0 - b1) * g;
        v[i] = b2 * v[i] + (1.0 - b2) * g * g;
        let m_hat = m[i] / b1_corr;
        let v_hat = v[i] / b2_corr;
        params[i] -= lr * (m_hat / (v_hat.sqrt() + eps) + wd * params[i]);
    }
}

fn adam_update_scalar(
    param: &mut f64,
    grad: f64,
    m: &mut f64,
    v: &mut f64,
    lr: f64,
    step: usize,
) {
    let b1: f64 = 0.9;
    let b2: f64 = 0.999;
    let eps = 1e-8;
    let g = grad.clamp(-5.0, 5.0);
    *m = b1 * *m + (1.0 - b1) * g;
    *v = b2 * *v + (1.0 - b2) * g * g;
    let m_hat = *m / (1.0 - b1.powi(step as i32));
    let v_hat = *v / (1.0 - b2.powi(step as i32));
    *param -= lr * m_hat / (v_hat.sqrt() + eps);
}
