use crate::geo::Biome;
use crate::taxonomy::TaxonId;
use crate::units::MassGrams;
use serde::{Deserialize, Serialize};

/// Metabolic rate scaling group following Brown et al. / Brose et al. allometric food webs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MetabolicGroup {
    PrimaryProducer,
    Invertebrate,
    EctothermVertebrate,
    Endotherm,
    Microbe,
}

impl MetabolicGroup {
    /// Dimensionless allometric metabolic coefficient a_i (Yodzis & Innes 1992 / Brose 2006).
    pub fn metabolic_coeff(self) -> f64 {
        match self {
            Self::PrimaryProducer => 0.0,
            Self::Invertebrate => 0.314,
            Self::EctothermVertebrate => 0.88,
            Self::Endotherm => 2.32,
            Self::Microbe => 0.14,
        }
    }

    /// Typical assimilation / trophic transfer efficiency baseline with uncertainty half-width.
    pub fn baseline_assimilation(self) -> (f64, f64) {
        match self {
            Self::PrimaryProducer => (0.45, 0.10),
            Self::Invertebrate => (0.65, 0.12),
            Self::EctothermVertebrate => (0.82, 0.08),
            Self::Endotherm => (0.85, 0.07),
            Self::Microbe => (0.50, 0.15),
        }
    }
}

/// Functional feeding guild used for trait compatibility and negative sampling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrophicGuild {
    PrimaryProducer,
    Herbivore,
    Omnivore,
    Carnivore,
    Parasite,
    Detritivore,
    Decomposer,
    Pollinator,
}

impl TrophicGuild {
    /// Returns true if a consumer of `self` can plausibly consume a resource of `target`.
    pub fn compatible_with_resource(self, target: TrophicGuild) -> bool {
        match self {
            Self::PrimaryProducer => false,
            Self::Herbivore | Self::Pollinator => matches!(target, Self::PrimaryProducer),
            Self::Carnivore => !matches!(target, Self::PrimaryProducer),
            Self::Omnivore => true,
            Self::Parasite => !matches!(target, Self::Decomposer),
            Self::Detritivore | Self::Decomposer => true,
        }
    }
}

/// Functional trait profile for a resolved taxon.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FunctionalTraits {
    pub taxon_id: TaxonId,
    pub body_mass: MassGrams,
    pub body_mass_log10_sd: f64,
    pub guild: TrophicGuild,
    pub metabolic_group: MetabolicGroup,
    pub primary_biome: Biome,
    pub dispersal_km: f64,
    pub optimal_prey_mass_ratio_log10: f64,
    pub trait_source: String,
    pub imputed: bool,
}
