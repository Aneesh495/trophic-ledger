//! Host-parasite, mutualistic pollination specialization (`d'` Blüthgen),
//! vector-borne disease dilution/amplification (`R0`), and cophylogenetic congruence metrics.

pub mod cophylogeny;
pub mod pollinator_network;
pub mod vector_borne;

pub use cophylogeny::{evaluate_cophylogenetic_congruence, CophylogenyCongruenceReport};
pub use pollinator_network::{
    compute_bluthgen_specialization_dprime, BipartiteSpecializationReport, TaxonSpecializationRow,
};
pub use vector_borne::{evaluate_biodiversity_dilution_r0, DilutionEffectReport};
