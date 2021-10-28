//! Energetic food-web flux solver (Gauzens et al. 2019 FluxWeb equations),
//! Ulanowicz Ecological Network Analysis (ENA) flow-diversity & ascendency indices,
//! Libralato keystoneness & trophic cascade amplification metrics, and ledger quality auditing.

pub mod cascade_amplification;
pub mod ena_indices;
pub mod fluxweb;
pub mod quality_audit;

pub use cascade_amplification::{compute_keystoneness_and_cascades, CascadeAmplificationReport, TaxonKeystoneness};
pub use ena_indices::{compute_ulanowicz_ena_indices, UlanowiczEnaReport};
pub use fluxweb::{solve_energetic_fluxweb, FluxWebEdge, FluxWebNodeInput, FluxWebSolution};
pub use quality_audit::{audit_ledger_completeness, LedgerCompletenessAudit};
