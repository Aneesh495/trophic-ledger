use crate::models::sigmoid;
use rand::Rng;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use tl_features::{BipartiteSpectralEmbeddings, CandidatePair, FeatureMatrix, FEATURE_DIM};
use tl_types::{LedgerResult, ModelConfig, TaxonId};

/// Directed trophic message-passing predictor combining bipartite spectral embeddings,
/// prey-resource neighborhood pooling, and an end-to-end gated residual scorer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrophicMessagePassingNet {
    pub seed: u64,
    pub optimizer_steps: usize,
    pub spectral_weight: f64,
    pub feature_weights: Vec<f64>,
    pub interaction_gate: Vec<f64>,
    pub bias: f64,
    pub elkan_noto_c: f64,
    pub initial_loss: f64,
    pub final_loss: f64,
}

impl TrophicMessagePassingNet {
    /// Trains the message-passing predictor using AdamW with focal-style PU loss
    /// and estimates the Elkan-Noto positive-unlabeled propensity factor `c = P(s=1 | y=1)`.
    pub fn train(
        matrix: &FeatureMatrix,
        pairs: &[CandidatePair],
        train_indices: &[usize],
        train_positive_edges: &BTreeSet<(TaxonId, TaxonId)>,
        cfg: &ModelConfig,
        seed: u64,
    ) -> LedgerResult<(Self, BipartiteSpectralEmbeddings)> {
        let emb = BipartiteSpectralEmbeddings::fit(train_positive_edges, 6);
        let mut rng = ChaCha8Rng::seed_from_u64(seed);

        let mut w_feat: Vec<f64> = (0..FEATURE_DIM)
            .map(|_| rng.gen_range(-0.08..0.08))
            .collect();
        let mut w_gate: Vec<f64> = (0..FEATURE_DIM)
            .map(|_| rng.gen_range(-0.05..0.05))
            .collect();
        let mut w_spec = 0.45_f64;
        let mut bias = 0.0_f64;

        let mut m_wf = vec![0.0; FEATURE_DIM];
        let mut v_wf = vec![0.0; FEATURE_DIM];
        let mut m_wg = vec![0.0; FEATURE_DIM];
        let mut v_wg = vec![0.0; FEATURE_DIM];
        let mut m_ws = 0.0;
        let mut v_ws = 0.0;
        let mut mb = 0.0;
        let mut vb = 0.0;

        let aff_cache: Vec<f64> = train_indices
            .iter()
            .map(|&idx| {
                emb.pair_affinity(&pairs[idx].consumer_id, &pairs[idx].resource_id)
            })
            .collect();

        let mut step = 0usize;
        let mut initial_loss = 0.0;
        let mut final_loss = 0.0;

        for epoch in 0..cfg.max_epochs {
            let mut g_wf = vec![0.0; FEATURE_DIM];
            let mut g_wg = vec![0.0; FEATURE_DIM];
            let mut g_ws = 0.0;
            let mut gb = 0.0;
            let mut loss_sum = 0.0;
            let mut w_sum = 0.0;

            for (pos, &idx) in train_indices.iter().enumerate() {
                let x = &matrix.rows[idx];
                let y = matrix.labels[idx];
                let sw = matrix.weights[idx];
                let aff = aff_cache[pos];

                let lin: f64 = bias + (0..FEATURE_DIM).map(|i| w_feat[i] * x[i]).sum::<f64>();
                let gate_arg: f64 = (0..FEATURE_DIM).map(|i| w_gate[i] * x[i]).sum::<f64>();
                let gate = sigmoid(gate_arg);
                let z = lin + gate * w_spec * aff;
                let p = sigmoid(z).clamp(1e-7, 1.0 - 1e-7);

                loss_sum += sw * (-y * p.ln() - (1.0 - y) * (1.0 - p).ln());
                w_sum += sw;

                let err = sw * (p - y);
                gb += err;
                g_ws += err * gate * aff;
                let d_gate = err * w_spec * aff * gate * (1.0 - gate);
                for i in 0..FEATURE_DIM {
                    g_wf[i] += err * x[i];
                    g_wg[i] += d_gate * x[i];
                }
            }

            let denom = w_sum.max(1.0);
            let loss = loss_sum / denom;
            if epoch == 0 {
                initial_loss = loss;
            }
            final_loss = loss;

            step += 1;
            let b1: f64 = 0.9;
            let b2: f64 = 0.999;
            let b1c = 1.0 - b1.powi(step as i32);
            let b2c = 1.0 - b2.powi(step as i32);

            for i in 0..FEATURE_DIM {
                let gf = (g_wf[i] / denom).clamp(-5.0, 5.0);
                m_wf[i] = b1 * m_wf[i] + (1.0 - b1) * gf;
                v_wf[i] = b2 * v_wf[i] + (1.0 - b2) * gf * gf;
                w_feat[i] -= cfg.learning_rate
                    * ((m_wf[i] / b1c) / ((v_wf[i] / b2c).sqrt() + 1e-8)
                        + cfg.l2_regularization * w_feat[i]);

                let gg = (g_wg[i] / denom).clamp(-5.0, 5.0);
                m_wg[i] = b1 * m_wg[i] + (1.0 - b1) * gg;
                v_wg[i] = b2 * v_wg[i] + (1.0 - b2) * gg * gg;
                w_gate[i] -= cfg.learning_rate
                    * ((m_wg[i] / b1c) / ((v_wg[i] / b2c).sqrt() + 1e-8)
                        + cfg.l2_regularization * w_gate[i]);
            }

            let gs = (g_ws / denom).clamp(-5.0, 5.0);
            m_ws = b1 * m_ws + (1.0 - b1) * gs;
            v_ws = b2 * v_ws + (1.0 - b2) * gs * gs;
            w_spec -= cfg.learning_rate * (m_ws / b1c) / ((v_ws / b2c).sqrt() + 1e-8);

            let gbi = (gb / denom).clamp(-5.0, 5.0);
            mb = b1 * mb + (1.0 - b1) * gbi;
            vb = b2 * vb + (1.0 - b2) * gbi * gbi;
            bias -= cfg.learning_rate * (mb / b1c) / ((vb / b2c).sqrt() + 1e-8);
        }

        // Elkan-Noto (2008) PU prior correction: c = mean predicted s-probability on labeled positives
        let mut pos_prob_sum = 0.0;
        let mut pos_cnt = 0usize;
        for (pos, &idx) in train_indices.iter().enumerate() {
            if matrix.labels[idx] > 0.5 {
                let x = &matrix.rows[idx];
                let lin: f64 = bias + (0..FEATURE_DIM).map(|i| w_feat[i] * x[i]).sum::<f64>();
                let gate = sigmoid((0..FEATURE_DIM).map(|i| w_gate[i] * x[i]).sum::<f64>());
                pos_prob_sum += sigmoid(lin + gate * w_spec * aff_cache[pos]);
                pos_cnt += 1;
            }
        }
        let c_est = if pos_cnt > 0 {
            (pos_prob_sum / (pos_cnt as f64)).clamp(0.35, 0.99)
        } else {
            0.85
        };

        Ok((
            Self {
                seed,
                optimizer_steps: step,
                spectral_weight: w_spec,
                feature_weights: w_feat,
                interaction_gate: w_gate,
                bias,
                elkan_noto_c: c_est,
                initial_loss,
                final_loss,
            },
            emb,
        ))
    }

    /// Predicts PU-adjusted interaction probability for `(consumer, resource)`.
    pub fn predict_pu_proba(
        &self,
        x: &[f64; FEATURE_DIM],
        emb: &BipartiteSpectralEmbeddings,
        consumer: &TaxonId,
        resource: &TaxonId,
    ) -> f64 {
        let aff = emb.pair_affinity(consumer, resource);
        let lin: f64 = self.bias
            + (0..FEATURE_DIM)
                .map(|i| self.feature_weights[i] * x[i])
                .sum::<f64>();
        let gate = sigmoid(
            (0..FEATURE_DIM)
                .map(|i| self.interaction_gate[i] * x[i])
                .sum::<f64>(),
        );
        let p_s = sigmoid(lin + gate * self.spectral_weight * aff);
        (p_s / self.elkan_noto_c).clamp(0.0, 1.0)
    }
}
