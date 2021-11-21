use crate::partitioning::{estimate_tissue_bmf, ChemicalCompoundProfile};
use crate::tmf_regression::{
    fit_trophic_magnification_factor, TmfRegressionResult, TrophicResiduePoint,
};
use serde::{Deserialize, Serialize};
use tl_graph::{compute_trophic_levels_with_uncertainty, FoodWeb};
use tl_types::taxonomy::TaxonId;
use tl_types::LedgerResult;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApexRiskSummary {
    pub taxon_id: TaxonId,
    pub accepted_name: String,
    pub trophic_level: f64,
    pub projected_concentration_ug_g: f64,
    pub hazard_quotient: f64,
    pub exceeds_threshold: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WebBioaccumReport {
    pub web_label: String,
    pub compound_name: String,
    pub baseline_basal_ug_g: f64,
    pub step_bmf_mean: f64,
    pub regression: TmfRegressionResult,
    pub top_exposed_taxa: Vec<ApexRiskSummary>,
}

/// Evaluates contaminant biomagnification across all fractional trophic levels of a `FoodWeb`,
/// returning TMF regression fit and top apex exposure hazard quotients.
pub fn evaluate_web_biomagnification(
    web: &FoodWeb,
    compound: &ChemicalCompoundProfile,
    baseline_basal_ug_g: f64,
) -> LedgerResult<WebBioaccumReport> {
    let tls = compute_trophic_levels_with_uncertainty(web, 16, 42)?;
    let bmf_ecto = estimate_tissue_bmf(compound, 0.045, 0.004, true)?;
    let bmf_endo = estimate_tissue_bmf(compound, 0.14, 0.003, false)?;
    let step_bmf = (0.65 * bmf_ecto.bmf_lipid_normalized + 0.35 * bmf_endo.bmf_lipid_normalized)
        .clamp(0.25, 12.0);

    let mut points = Vec::with_capacity(tls.len());
    let mut risks = Vec::with_capacity(tls.len());

    for (idx, tl_est) in tls.iter().enumerate() {
        let nd = &web.nodes[idx];
        let steps_above_basal = (tl_est.point_tl - 1.0).max(0.0);
        let conc = baseline_basal_ug_g.max(1e-6) * step_bmf.powf(steps_above_basal);
        let hq = conc / compound.reference_threshold_ug_g_lipid.max(1e-6);

        points.push(TrophicResiduePoint {
            taxon_id: nd.taxon_id.clone(),
            trophic_level: tl_est.point_tl,
            concentration_ug_g: conc,
        });
        risks.push(ApexRiskSummary {
            taxon_id: nd.taxon_id.clone(),
            accepted_name: nd.accepted_name.clone(),
            trophic_level: tl_est.point_tl,
            projected_concentration_ug_g: conc,
            hazard_quotient: hq,
            exceeds_threshold: hq > 1.0,
        });
    }

    let regression = fit_trophic_magnification_factor(&compound.compound_name, &points)?;
    risks.sort_by(|a, b| b.hazard_quotient.total_cmp(&a.hazard_quotient));

    Ok(WebBioaccumReport {
        web_label: web.label.clone(),
        compound_name: compound.compound_name.clone(),
        baseline_basal_ug_g,
        step_bmf_mean: step_bmf,
        regression,
        top_exposed_taxa: risks.into_iter().take(25).collect(),
    })
}
