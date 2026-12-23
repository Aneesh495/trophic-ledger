use crate::params::{DynamicsFamily, DynamicsParameters};
use serde::{Deserialize, Serialize};
use tl_graph::FoodWeb;
use tl_types::traits::MetabolicGroup;
use tl_types::{LedgerError, LedgerResult};

/// Compiled ecological ODE system parameterized from a `FoodWeb` and functional traits.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrophicOdeSystem {
    pub params: DynamicsParameters,
    pub species_names: Vec<String>,
    pub initial_biomass: Vec<f64>,
    pub is_basal: Vec<bool>,
    pub growth_or_mortality: Vec<f64>,
    pub metabolic_rate_x: Vec<f64>,
    pub max_consumption_y: Vec<f64>,
    pub carrying_capacity: Vec<f64>,
    /// Consumer preference weights omega[i][j] (sum_j omega[i][j] == 1 for consumers).
    pub preference: Vec<Vec<f64>>,
    /// Assimilation efficiency e[i][j] of consumer i feeding on resource j.
    pub assimilation: Vec<Vec<f64>>,
    /// Per-edge assimilation efficiency SD for uncertainty propagation.
    pub assimilation_sd: Vec<Vec<f64>>,
    /// Effective GLV interaction matrix A[i][j].
    pub glv_alpha: Vec<Vec<f64>>,
}

/// Builds a parameterized ODE system from a `FoodWeb` under declared `DynamicsParameters`.
pub fn build_system_from_web(
    web: &FoodWeb,
    params: DynamicsParameters,
) -> LedgerResult<TrophicOdeSystem> {
    let n = web.species_count();
    let thermal = params.thermal_rate_multiplier();
    let mut initial_biomass = Vec::with_capacity(n);
    let mut is_basal = Vec::with_capacity(n);
    let mut growth_or_mortality = Vec::with_capacity(n);
    let mut metabolic_rate_x = Vec::with_capacity(n);
    let mut max_consumption_y = Vec::with_capacity(n);
    let mut carrying_capacity = Vec::with_capacity(n);
    let mut species_names = Vec::with_capacity(n);

    for i in 0..n {
        let node = &web.nodes[i];
        species_names.push(node.accepted_name.clone());
        let prey_sum: f64 = web.diet_matrix[i].iter().sum();
        let basal = prey_sum <= 0.0;
        is_basal.push(basal);

        let b_init = node.mean_biomass_g_m2.max(0.5);
        initial_biomass.push(b_init);

        let mass_g = node.body_mass_g.max(1e-6);
        // Allometric metabolic scaling M^{-0.25} normalized gently for ecological year scale
        let scaling = (mass_g / 100.0).powf(-0.25).clamp(0.15, 4.5);
        let metab_group = match node.guild {
            tl_types::traits::TrophicGuild::PrimaryProducer => MetabolicGroup::PrimaryProducer,
            tl_types::traits::TrophicGuild::Decomposer => MetabolicGroup::Microbe,
            _ if mass_g > 500.0 => MetabolicGroup::Endotherm,
            _ if mass_g > 20.0 => MetabolicGroup::EctothermVertebrate,
            _ => MetabolicGroup::Invertebrate,
        };

        if basal {
            growth_or_mortality.push(params.basal_growth_rate * thermal);
            metabolic_rate_x.push(0.0);
            max_consumption_y.push(0.0);
            carrying_capacity.push(params.carrying_capacity);
        } else {
            let x_i = (0.28 * metab_group.metabolic_coeff().max(0.25) * scaling * thermal)
                .clamp(0.08, 1.8);
            let y_i = if metab_group == MetabolicGroup::Endotherm {
                4.2
            } else {
                7.5
            };
            growth_or_mortality.push(-x_i);
            metabolic_rate_x.push(x_i);
            max_consumption_y.push(y_i);
            carrying_capacity.push(params.carrying_capacity * 0.5);
        }
    }

    let mut preference = vec![vec![0.0; n]; n];
    let mut assimilation = vec![vec![0.0; n]; n];
    let mut assimilation_sd = vec![vec![0.0; n]; n];
    let mut glv_alpha = vec![vec![0.0; n]; n];

    for i in 0..n {
        let row_sum: f64 = web.diet_matrix[i].iter().sum();
        if row_sum <= 0.0 {
            continue;
        }
        for j in 0..n {
            let w = web.diet_matrix[i][j];
            if w > 0.0 {
                let pref = w / row_sum;
                preference[i][j] = pref;
                let (eff, eff_sd) = if let Some(u) = params.uniform_transfer_efficiency {
                    (u.clamp(0.02, 0.95), 0.02)
                } else {
                    let prey_basal = is_basal[j];
                    if prey_basal {
                        (0.45, 0.08)
                    } else {
                        (0.72, 0.10)
                    }
                };
                assimilation[i][j] = eff;
                assimilation_sd[i][j] = eff_sd;
                let rate = params.attack_rate_scale * pref * thermal;
                glv_alpha[i][j] += eff * rate;
                glv_alpha[j][i] -= rate;
            }
        }
    }

    Ok(TrophicOdeSystem {
        params,
        species_names,
        initial_biomass,
        is_basal,
        growth_or_mortality,
        metabolic_rate_x,
        max_consumption_y,
        carrying_capacity,
        preference,
        assimilation,
        assimilation_sd,
        glv_alpha,
    })
}

/// Evaluates `dB/dt` at state `biomass` for either GLV or Bioenergetic ATN.
pub fn eval_rhs(sys: &TrophicOdeSystem, biomass: &[f64]) -> LedgerResult<Vec<f64>> {
    let n = sys.species_names.len();
    if biomass.len() != n {
        return Err(LedgerError::InvalidConfigValue {
            field: "biomass_state".into(),
            reason: format!("expected length {}, got {}", n, biomass.len()),
        });
    }
    let mut deriv = vec![0.0; n];
    let b_pos: Vec<f64> = biomass.iter().map(|&b| b.max(0.0)).collect();

    match sys.params.family {
        DynamicsFamily::GeneralizedLotkaVolterra => {
            for i in 0..n {
                if b_pos[i] <= 0.0 {
                    continue;
                }
                let mut per_capita = sys.growth_or_mortality[i];
                if sys.is_basal[i] {
                    per_capita *= 1.0 - b_pos[i] / sys.carrying_capacity[i].max(1e-6);
                } else {
                    // Weak intra-specific self-damping
                    per_capita -= 0.004 * b_pos[i];
                }
                for j in 0..n {
                    per_capita += sys.glv_alpha[i][j] * b_pos[j];
                }
                deriv[i] = b_pos[i] * per_capita;
            }
        }
        DynamicsFamily::AllometricTrophicNetwork => {
            let q = sys.params.hill_exponent_q;
            let b0_q = sys.params.half_saturation_b0.powf(q);
            let c = sys.params.predator_interference_c;

            // Precompute F[i][j] = functional response of predator i on prey j
            let mut func_resp = vec![vec![0.0; n]; n];
            for i in 0..n {
                if sys.is_basal[i] || b_pos[i] <= 0.0 {
                    continue;
                }
                let mut denom = b0_q * (1.0 + c * b_pos[i]);
                let mut numer = vec![0.0; n];
                for j in 0..n {
                    let w = sys.preference[i][j];
                    if w > 0.0 && b_pos[j] > 0.0 {
                        let num = w * b_pos[j].powf(q);
                        numer[j] = num;
                        denom += num;
                    }
                }
                if denom > 0.0 {
                    for j in 0..n {
                        func_resp[i][j] = numer[j] / denom;
                    }
                }
            }

            for i in 0..n {
                if b_pos[i] <= 0.0 {
                    continue;
                }
                if sys.is_basal[i] {
                    deriv[i] += sys.growth_or_mortality[i]
                        * b_pos[i]
                        * (1.0 - b_pos[i] / sys.carrying_capacity[i].max(1e-6));
                } else {
                    deriv[i] -= sys.metabolic_rate_x[i] * b_pos[i];
                    let mut gain = 0.0;
                    for j in 0..n {
                        gain += func_resp[i][j];
                    }
                    deriv[i] += sys.metabolic_rate_x[i] * sys.max_consumption_y[i] * b_pos[i] * gain;
                }
                // Predation losses from all consumers k eating i
                for k in 0..n {
                    if b_pos[k] > 0.0 && func_resp[k][i] > 0.0 {
                        let eff = sys.assimilation[k][i].max(0.05);
                        deriv[i] -= (sys.metabolic_rate_x[k]
                            * sys.max_consumption_y[k]
                            * b_pos[k]
                            * func_resp[k][i])
                            / eff;
                    }
                }
            }
        }
    }

    for &d in &deriv {
        if !d.is_finite() {
            return Err(LedgerError::NumericInstability {
                stage: "eval_rhs".into(),
                reason: "non-finite ODE derivative".into(),
            });
        }
    }
    Ok(deriv)
}
