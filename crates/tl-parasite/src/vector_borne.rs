use serde::{Deserialize, Serialize};
use tl_types::taxonomy::TaxonId;
use tl_types::{LedgerError, LedgerResult};

/// Host-vector reservoir dilution vs amplification assessment (Ostfeld & Keesing 2012).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HostReservoirCompetence {
    pub taxon_id: TaxonId,
    pub density_per_ha: f64,
    pub reservoir_competence: f64,
    pub bite_preference_weight: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DilutionEffectReport {
    pub host_species_count: usize,
    pub community_weighted_competence: f64,
    pub effective_r0_scaled: f64,
    pub monoculture_baseline_r0: f64,
    pub dilution_ratio: f64,
    pub disease_regime: String,
}

/// Evaluates whether non-competent host diversity dilutes multi-host vector transmission `R0`
/// relative to a high-competence monoculture reservoir host.
pub fn evaluate_biodiversity_dilution_r0(
    hosts: &[HostReservoirCompetence],
    vector_biting_rate_day: f64,
    vector_mortality_rate_day: f64,
) -> LedgerResult<DilutionEffectReport> {
    if hosts.is_empty() || vector_biting_rate_day <= 0.0 || vector_mortality_rate_day <= 0.0 {
        return Err(LedgerError::InvalidConfigValue {
            field: "dilution_r0".into(),
            reason: "non-empty hosts and positive vector rates required".into(),
        });
    }
    let total_weighted_dens: f64 = hosts
        .iter()
        .map(|h| h.density_per_ha.max(0.0) * h.bite_preference_weight.max(0.0))
        .sum();
    if total_weighted_dens <= 1e-12 {
        return Err(LedgerError::InvalidConfigValue {
            field: "hosts".into(),
            reason: "positive total host biting availability required".into(),
        });
    }

    let c_bar: f64 = hosts
        .iter()
        .map(|h| {
            let frac = (h.density_per_ha.max(0.0) * h.bite_preference_weight.max(0.0)) / total_weighted_dens;
            frac * h.reservoir_competence.clamp(0.0, 1.0)
        })
        .sum();
    let max_comp = hosts
        .iter()
        .map(|h| h.reservoir_competence.clamp(0.0, 1.0))
        .fold(0.0_f64, f64::max)
        .max(1e-6);

    // Ross-Macdonald multi-host community competence factor squared (`a^2 / mu * c_bar`)
    let base_scale = (vector_biting_rate_day.powi(2) / vector_mortality_rate_day) * 2.5;
    let r0_comm = base_scale * c_bar;
    let r0_mono = base_scale * max_comp;
    let ratio = r0_comm / r0_mono.max(1e-9);
    let regime = if ratio < 0.75 {
        "strong_diversity_dilution"
    } else if ratio <= 1.0 {
        "weak_dilution"
    } else {
        "amplification"
    }
    .to_string();

    Ok(DilutionEffectReport {
        host_species_count: hosts.len(),
        community_weighted_competence: c_bar,
        effective_r0_scaled: r0_comm,
        monoculture_baseline_r0: r0_mono,
        dilution_ratio: ratio,
        disease_regime: regime,
    })
}
