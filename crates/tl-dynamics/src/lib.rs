//! Ecological population dynamics (GLV and Bioenergetic ATN), adaptive ODE
//! integration, Jacobian community-matrix stability, transfer-efficiency uncertainty,
//! Dunne et al. (2002) sequential removal robustness, and an independent stability oracle.

pub mod bifurcation;
pub mod integrator;
pub mod lyapunov;
pub mod models;
pub mod oracle;
pub mod params;
pub mod stability;
pub mod stoichiometry;
pub mod structural_stability;

pub use bifurcation::{
    sweep_enrichment_bifurcation, EnrichmentBifurcationPoint, EnrichmentSweepReport,
};
pub use integrator::{integrate_rk4, integrate_rk45, TrajectoryResult};
pub use lyapunov::{estimate_maximal_lyapunov_exponent, LyapunovTrajectoryReport};
pub use models::{build_system_from_web, eval_rhs, TrophicOdeSystem};
pub use oracle::{verify_stability_against_oracle, StabilityOracleReport};
pub use params::{DynamicsFamily, DynamicsParameters};
pub use stability::{
    compute_jacobian, compute_real_eigenvalues_qr, compute_robustness_curve,
    propagate_transfer_uncertainty, RemovalOrder, RobustnessSummary, StabilityMetrics,
    TransferUncertaintySummary,
};
pub use stoichiometry::{
    integrate_seasonal_stoichiometry, stoichiometric_transfer_multiplier,
    SeasonalStoichiometryConfig, SeasonalTrajectorySummary,
};
pub use structural_stability::{estimate_structural_stability, StructuralStabilityReport};
