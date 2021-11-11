//! Gate G01-G06 acceptance bundle generation, independent verification,
//! and semantic negative-control testing with recomputed hashes.

pub mod acceptance;
pub mod merkle_audit;
pub mod neg_controls;
pub mod provenance_audit;
pub mod telemetry_audit;
pub mod verifier;

pub use acceptance::{
    generate_acceptance_bundle, AcceptanceBundle, GateStatus, UnitTimestampCheckReport,
};
pub use merkle_audit::{compute_bundle_merkle_root, MerkleIntegrityTree};
pub use neg_controls::{run_semantic_negative_controls, NegativeControlCase, NegativeControlSuiteReport};
pub use provenance_audit::{audit_ledger_provenance, DeepProvenanceAudit};
pub use telemetry_audit::{build_acceptance_merkle_receipt, BundleMerkleReceipt};
pub use verifier::{verify_acceptance_bundle, VerificationCheck, VerificationReport};
