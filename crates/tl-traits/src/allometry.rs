use serde::{Deserialize, Serialize};
use tl_types::traits::{FunctionalTraits, MetabolicGroup, TrophicGuild};

/// Derived ecological allometric scaling profile for a taxon.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AllometricProfile {
    pub taxon_id: String,
    pub body_mass_g: f64,
    pub expected_density_ind_km2: f64,
    pub ingestion_rate_g_per_day: f64,
    pub handling_time_hours: f64,
    pub home_range_km2: f64,
    pub optimal_prey_mass_g: f64,
}

/// Damuth (1981) cross-taxon population density scaling `D ~ M^{-0.75}` (individuals / km^2).
pub fn damuth_population_density(body_mass_g: f64, metabolic: MetabolicGroup) -> f64 {
    let m_kg = (body_mass_g.max(1e-6)) / 1000.0;
    let coeff = match metabolic {
        MetabolicGroup::PrimaryProducer => 850.0,
        MetabolicGroup::Invertebrate => 420.0,
        MetabolicGroup::EctothermVertebrate => 140.0,
        MetabolicGroup::Endotherm => 35.0,
        MetabolicGroup::Microbe => 1800.0,
    };
    (coeff * m_kg.powf(-0.75)).clamp(0.05, 1e8)
}

/// Peters (1983) / Yodzis-Innes basal ingestion scaling `I ~ a * M^{0.75}` (g wet mass / day).
pub fn peterson_ingestion_rate(body_mass_g: f64, metabolic: MetabolicGroup) -> f64 {
    let m_kg = (body_mass_g.max(1e-6)) / 1000.0;
    let factor = match metabolic {
        MetabolicGroup::PrimaryProducer => 0.0,
        MetabolicGroup::Invertebrate => 3.5,
        MetabolicGroup::EctothermVertebrate => 8.2,
        MetabolicGroup::Endotherm => 58.0,
        MetabolicGroup::Microbe => 1.2,
    };
    factor * m_kg.powf(0.75)
}

/// Returns empirical log10 predator/prey body-mass optimum (Brose et al. 2006).
pub fn optimal_prey_mass_ratio_log10(guild: TrophicGuild, metabolic: MetabolicGroup) -> f64 {
    match (guild, metabolic) {
        (TrophicGuild::Parasite, _) => -3.2,
        (TrophicGuild::Carnivore, MetabolicGroup::Endotherm) => 0.95,
        (TrophicGuild::Carnivore, MetabolicGroup::EctothermVertebrate) => 2.1,
        (TrophicGuild::Carnivore, MetabolicGroup::Invertebrate) => 1.3,
        (TrophicGuild::Herbivore, _) => 1.8,
        _ => 1.5,
    }
}

/// Computes Ricker/Gaussian body-size foraging suitability in `[0, 1]` between consumer and resource.
pub fn ricker_foraging_suitability(
    consumer: &FunctionalTraits,
    resource: &FunctionalTraits,
    niche_width_log10: f64,
) -> f64 {
    if !consumer.guild.compatible_with_resource(resource.guild) {
        return 0.0;
    }
    let ratio_log10 =
        (consumer.body_mass.as_grams() / resource.body_mass.as_grams().max(1e-9)).log10();
    let opt = consumer.optimal_prey_mass_ratio_log10;
    let width = niche_width_log10.max(0.35);
    (-(ratio_log10 - opt).powi(2) / (2.0 * width * width)).exp()
}

/// Computes the full allometric parameter bundle for a `FunctionalTraits` record.
pub fn compute_allometric_profile(traits: &FunctionalTraits) -> AllometricProfile {
    let m_g = traits.body_mass.as_grams().max(1e-6);
    let density = damuth_population_density(m_g, traits.metabolic_group);
    let ingestion = peterson_ingestion_rate(m_g, traits.metabolic_group);
    let opt_ratio = 10.0_f64.powf(traits.optimal_prey_mass_ratio_log10);
    let optimal_prey_mass_g = m_g / opt_ratio.max(1e-4);
    let home_range_km2 = match traits.metabolic_group {
        MetabolicGroup::Endotherm => (0.04 * (m_g / 1000.0).powf(1.08)).max(0.01),
        MetabolicGroup::EctothermVertebrate => (0.005 * (m_g / 1000.0).powf(0.92)).max(0.002),
        _ => 0.001,
    };
    let handling_time_hours = (0.4 * (m_g / 100.0).powf(0.25)).clamp(0.05, 48.0);

    AllometricProfile {
        taxon_id: traits.taxon_id.as_str().to_string(),
        body_mass_g: m_g,
        expected_density_ind_km2: density,
        ingestion_rate_g_per_day: ingestion,
        handling_time_hours,
        home_range_km2,
        optimal_prey_mass_g,
    }
}
