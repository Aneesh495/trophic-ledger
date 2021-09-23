use serde::{Deserialize, Serialize};
use tl_types::traits::{MetabolicGroup, TrophicGuild};

/// Elemental stoichiometry (molar C:N, C:P, N:P) and stable-isotope enrichment baseline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ElementalProfile {
    pub c_to_n_molar: f64,
    pub c_to_p_molar: f64,
    pub n_to_p_molar: f64,
    pub delta_15n_trophic_step: f64,
    pub delta_13c_trophic_step: f64,
}

/// Returns empirical ecological stoichiometry baselines by trophic guild and metabolic group
/// (Sterner & Elser 2002; Post 2002 stable-isotope enrichment).
pub fn stoichiometric_guild_profile(
    guild: TrophicGuild,
    metabolic: MetabolicGroup,
) -> ElementalProfile {
    match (guild, metabolic) {
        (TrophicGuild::PrimaryProducer, _) => ElementalProfile {
            c_to_n_molar: 24.0,
            c_to_p_molar: 320.0,
            n_to_p_molar: 13.3,
            delta_15n_trophic_step: 2.2,
            delta_13c_trophic_step: 0.4,
        },
        (TrophicGuild::Herbivore, MetabolicGroup::Invertebrate) => ElementalProfile {
            c_to_n_molar: 6.2,
            c_to_p_molar: 95.0,
            n_to_p_molar: 15.3,
            delta_15n_trophic_step: 2.9,
            delta_13c_trophic_step: 0.8,
        },
        (_, MetabolicGroup::Endotherm) => ElementalProfile {
            c_to_n_molar: 4.8,
            c_to_p_molar: 52.0,
            n_to_p_molar: 10.8,
            delta_15n_trophic_step: 3.4,
            delta_13c_trophic_step: 1.0,
        },
        (_, MetabolicGroup::EctothermVertebrate) => ElementalProfile {
            c_to_n_molar: 5.1,
            c_to_p_molar: 64.0,
            n_to_p_molar: 12.5,
            delta_15n_trophic_step: 3.2,
            delta_13c_trophic_step: 0.9,
        },
        _ => ElementalProfile {
            c_to_n_molar: 5.8,
            c_to_p_molar: 85.0,
            n_to_p_molar: 14.6,
            delta_15n_trophic_step: 3.0,
            delta_13c_trophic_step: 0.8,
        },
    }
}

/// Estimates continuous trophic position from bulk consumer delta-15N and baseline producer delta-15N
/// using Post (2002): `TL = 1 + (d15N_consumer - d15N_baseline) / delta_15N_step`.
pub fn estimate_isotope_trophic_position(
    consumer_d15n: f64,
    baseline_d15n: f64,
    trophic_fractionation_step: f64,
) -> f64 {
    let step = trophic_fractionation_step.clamp(1.5, 5.0);
    (1.0 + (consumer_d15n - baseline_d15n) / step).clamp(1.0, 7.0)
}
