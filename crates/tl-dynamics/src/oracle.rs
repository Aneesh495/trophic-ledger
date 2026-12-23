use crate::integrator::{integrate_rk4, integrate_rk45};
use crate::models::TrophicOdeSystem;
use crate::stability::{analyze_stability, compute_jacobian, compute_real_eigenvalues_qr};
use serde::{Deserialize, Serialize};
use tl_types::{LedgerError, LedgerResult};

/// Comparison report between primary RK45/QR solver and independent RK4/trace-det/Gershgorin oracle.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StabilityOracleReport {
    pub rk4_vs_rk45_max_diff: f64,
    pub trace_identity_error: f64,
    pub gershgorin_bound_satisfied: bool,
    pub spectral_abscissa: f64,
    pub passed: bool,
}

/// Independent stability oracle verifying:
/// 1. RK4 and adaptive Dormand-Prince RK45 trajectories agree within tolerance.
/// 2. Sum of QR eigenvalues equals Jacobian trace `sum_i J[i][i]` (Frobenius/trace identity).
/// 3. Every eigenvalue satisfies Gershgorin disk bounds `max_i (J[i][i] + sum_{j!=i} |J[i][j]|)`.
pub fn verify_stability_against_oracle(
    sys: &TrophicOdeSystem,
    traj_tol: f64,
) -> LedgerResult<StabilityOracleReport> {
    let traj_rk4 = integrate_rk4(sys)?;
    let traj_rk45 = integrate_rk45(sys, 1e-6, 1e-7)?;

    let max_diff = traj_rk4
        .final_biomass
        .iter()
        .zip(traj_rk45.final_biomass.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0_f64, f64::max);

    let stab = analyze_stability(sys, &traj_rk45.final_biomass)?;
    let jac = compute_jacobian(sys, &traj_rk45.final_biomass)?;
    let m = jac.len();
    let mut trace_identity_error = 0.0;
    let mut gershgorin_ok = true;

    if m > 0 {
        let trace: f64 = (0..m).map(|i| jac[i][i]).sum();
        let eigs = compute_real_eigenvalues_qr(&jac);
        let eig_sum: f64 = eigs.iter().sum();
        trace_identity_error = (trace - eig_sum).abs();

        let gershgorin_upper = (0..m)
            .map(|i| {
                let off: f64 = (0..m)
                    .filter(|&j| j != i)
                    .map(|j| jac[i][j].abs())
                    .sum();
                jac[i][i] + off
            })
            .fold(f64::NEG_INFINITY, f64::max);
        gershgorin_ok = stab.spectral_abscissa <= gershgorin_upper + 1e-7;
    }

    let passed = max_diff <= traj_tol && trace_identity_error <= 1e-6 && gershgorin_ok;
    if !passed {
        return Err(LedgerError::VerificationMismatch {
            check: "stability_oracle".into(),
            reason: format!(
                "rk_diff={:.3e}, trace_err={:.3e}, gershgorin={}",
                max_diff, trace_identity_error, gershgorin_ok
            ),
        });
    }

    Ok(StabilityOracleReport {
        rk4_vs_rk45_max_diff: max_diff,
        trace_identity_error,
        gershgorin_bound_satisfied: gershgorin_ok,
        spectral_abscissa: stab.spectral_abscissa,
        passed,
    })
}
