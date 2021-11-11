use serde::{Deserialize, Serialize};
use tl_dynamics::{build_system_from_web, integrate_rk4, DynamicsFamily, DynamicsParameters};
use tl_graph::FoodWeb;
use tl_types::LedgerResult;

/// Morris Elementary Effects global parameter sensitivity summary for one ecological ODE knob.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParameterMorrisSensitivity {
    pub parameter_name: String,
    pub mu_star_abs_mean: f64,
    pub sigma_sd: f64,
    pub sensitivity_class: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GlobalSensitivityReport {
    pub web_label: String,
    pub baseline_biomass_g_m2: f64,
    pub ranked_parameters: Vec<ParameterMorrisSensitivity>,
}

fn eval_biomass(web: &FoodWeb, params: &DynamicsParameters) -> LedgerResult<f64> {
    let sys = build_system_from_web(web, params.clone())?;
    let traj = integrate_rk4(&sys)?;
    Ok(traj.total_final_biomass)
}

/// Evaluates Morris one-at-a-time normalized elementary effects across 4 biophysical parameters:
/// `carrying_capacity`, `temperature_kelvin`, `half_saturation_b0`, and `attack_rate_scale`.
pub fn rank_dynamics_parameter_sensitivity(
    web: &FoodWeb,
    base_params: &DynamicsParameters,
) -> LedgerResult<GlobalSensitivityReport> {
    let mut p = base_params.clone();
    p.family = DynamicsFamily::AllometricTrophicNetwork;
    p.horizon_years = 15.0;

    let base_bio = eval_biomass(web, &p)?;
    let deltas = [-0.20, -0.10, 0.10, 0.20];
    let param_names = [
        "carrying_capacity",
        "temperature_kelvin",
        "half_saturation_b0",
        "attack_rate_scale",
    ];

    let mut ranked = Vec::new();
    for &pname in &param_names {
        let mut effects = Vec::with_capacity(deltas.len());
        for &d in &deltas {
            let mut perturbed = p.clone();
            match pname {
                "carrying_capacity" => perturbed.carrying_capacity *= 1.0 + d,
                "temperature_kelvin" => perturbed.temperature_kelvin += d * 12.0,
                "half_saturation_b0" => perturbed.half_saturation_b0 *= 1.0 + d,
                "attack_rate_scale" => perturbed.attack_rate_scale *= 1.0 + d,
                _ => {}
            }
            let val = eval_biomass(web, &perturbed)?;
            let eff = (val - base_bio) / (d.abs() * base_bio.max(1.0));
            effects.push(eff);
        }
        let mu_star = effects.iter().map(|e| e.abs()).sum::<f64>() / effects.len() as f64;
        let mean_e = effects.iter().sum::<f64>() / effects.len() as f64;
        let sigma = (effects.iter().map(|e| (e - mean_e).powi(2)).sum::<f64>() / effects.len() as f64).sqrt();
        let cls = if mu_star > 0.35 && sigma > 0.12 {
            "dominant_nonlinear_driver"
        } else if mu_star > 0.15 {
            "moderate_linear_driver"
        } else {
            "low_sensitivity_parameter"
        }
        .to_string();

        ranked.push(ParameterMorrisSensitivity {
            parameter_name: pname.into(),
            mu_star_abs_mean: mu_star,
            sigma_sd: sigma,
            sensitivity_class: cls,
        });
    }

    ranked.sort_by(|a, b| b.mu_star_abs_mean.total_cmp(&a.mu_star_abs_mean));
    Ok(GlobalSensitivityReport {
        web_label: web.label.clone(),
        baseline_biomass_g_m2: base_bio,
        ranked_parameters: ranked,
    })
}
