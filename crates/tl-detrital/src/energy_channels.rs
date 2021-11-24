use serde::{Deserialize, Serialize};
use tl_types::{LedgerError, LedgerResult};

/// Rooney et al. (2006) asymmetric fast-green vs slow-brown energy channel coupling index.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChannelCouplingStabilityReport {
    pub green_channel_flux: f64,
    pub brown_channel_flux: f64,
    pub brown_turnover_delay_factor: f64,
    pub channel_asymmetry_index: f64,
    pub predator_coupling_evenness: f64,
    pub buffered_stability_gain: f64,
    pub regime: String,
}

/// Evaluates whether asymmetric predator coupling between fast pelagic/foliar ("green")
/// and slow detrital ("brown") channels stabilizes higher trophic levels against boom-bust oscillations.
pub fn evaluate_fast_slow_channel_coupling(
    green_flux: f64,
    brown_flux: f64,
    green_turnover_rate_yr: f64,
    brown_turnover_rate_yr: f64,
) -> LedgerResult<ChannelCouplingStabilityReport> {
    if green_flux < 0.0
        || brown_flux < 0.0
        || green_turnover_rate_yr <= 0.0
        || brown_turnover_rate_yr <= 0.0
    {
        return Err(LedgerError::InvalidConfigValue {
            field: "energy_channels".into(),
            reason: "non-negative fluxes and positive turnover rates required".into(),
        });
    }
    let tot = (green_flux + brown_flux).max(1e-9);
    let p_g = green_flux / tot;
    let p_b = brown_flux / tot;
    // Maximal stability occurs when coupling weights approach intermediate evenness AND timescales diverge.
    let evenness = 4.0 * p_g * p_b;
    let delay_factor = (green_turnover_rate_yr / brown_turnover_rate_yr).clamp(0.1, 50.0);
    let asym = ((p_g - p_b).abs() * (delay_factor.ln().abs() + 1.0)).clamp(0.0, 4.0);
    let gain = 1.0 + evenness * delay_factor.ln().max(0.0) * 0.45;

    let regime = if evenness >= 0.65 && delay_factor >= 2.0 {
        "asymmetric_channel_portfolio_buffered"
    } else if p_g > 0.85 {
        "green_channel_dominated_oscillatory"
    } else if p_b > 0.85 {
        "brown_detrital_subsidized"
    } else {
        "weakly_coupled_dual_channel"
    }
    .into();

    Ok(ChannelCouplingStabilityReport {
        green_channel_flux: green_flux,
        brown_channel_flux: brown_flux,
        brown_turnover_delay_factor: delay_factor,
        channel_asymmetry_index: asym,
        predator_coupling_evenness: evenness,
        buffered_stability_gain: gain,
        regime,
    })
}
