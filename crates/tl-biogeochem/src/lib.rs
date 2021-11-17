//! Ecological stoichiometry (Sterner & Elser Threshold Elemental Ratios),
//! consumer C:N:P nutrient excretion & recycling rates, and temperature-dependent
//! detrital decomposition kinetics (Q10 exponential breakdown).

pub mod decomposition;
pub mod nutrient_recycling;
pub mod pelagic_benthic_coupling;
pub mod threshold_ratio;

pub use decomposition::{
    simulate_detrital_decomposition, DecompositionKineticResult, DetritusCohort,
};
pub use nutrient_recycling::{
    compute_consumer_excretion_stoichiometry, ConsumerExcretionBudget,
};
pub use pelagic_benthic_coupling::{
    evaluate_pelagic_benthic_coupling, PelagicBenthicBudget,
};
pub use threshold_ratio::{
    evaluate_stoichiometric_limitation, StoichiometricLimitationReport,
};
