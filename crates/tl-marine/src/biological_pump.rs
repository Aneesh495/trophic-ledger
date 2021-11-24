use serde::{Deserialize, Serialize};
use tl_types::{LedgerError, LedgerResult};

/// Eppley-Peterson export efficiency and Martin curve (`b = -0.86`) pelagic carbon pump budget.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BiologicalPumpSummary {
    pub net_primary_production_mg_c_m2_day: f64,
    pub passive_sinking_export_100m: f64,
    pub dvm_active_transport_100m: f64,
    pub flux_reaching_bathypelagic_1000m: f64,
    pub eppley_f_ratio: f64,
    pub transfer_efficiency_t_eff: f64,
}

/// Evaluates pelagic carbon export across euphotic zone -> mesopelagic twilight zone (1000 m),
/// combining Martin power-law gravitational attenuation `(z / z0)^(-b)` with active Diel Vertical Migration.
pub fn compute_dvm_biological_pump(
    npp_mg_c_m2_day: f64,
    sea_surface_temp_c: f64,
    dvm_migrator_biomass_share: f64,
    martin_b: f64,
) -> LedgerResult<BiologicalPumpSummary> {
    if npp_mg_c_m2_day < 0.0 || !sea_surface_temp_c.is_finite() {
        return Err(LedgerError::InvalidConfigValue {
            field: "marine_pump".into(),
            reason: "non-negative NPP and finite SST required".into(),
        });
    }
    // Laws et al. temperature-dependent f-ratio: cooler productive seas export higher fraction than stratified tropics.
    let f_ratio = (0.48 - 0.015 * sea_surface_temp_c.clamp(-2.0, 32.0)).clamp(0.06, 0.55);
    let passive_100 = npp_mg_c_m2_day * f_ratio;
    let dvm_active = passive_100 * 0.35 * dvm_migrator_biomass_share.clamp(0.0, 1.0);
    let b = martin_b.clamp(0.35, 1.6);
    // Passive particle flux follows Martin curve (1000 / 100)^(-b); active DVM bypasses shallow remineralization.
    let deep_passive = passive_100 * (1000.0_f64 / 100.0).powf(-b);
    let deep_dvm = dvm_active * 0.55;
    let total_deep = deep_passive + deep_dvm;
    let t_eff = if passive_100 + dvm_active > 1e-9 {
        total_deep / (passive_100 + dvm_active)
    } else {
        0.0
    };

    Ok(BiologicalPumpSummary {
        net_primary_production_mg_c_m2_day: npp_mg_c_m2_day,
        passive_sinking_export_100m: passive_100,
        dvm_active_transport_100m: dvm_active,
        flux_reaching_bathypelagic_1000m: total_deep,
        eppley_f_ratio: f_ratio,
        transfer_efficiency_t_eff: t_eff,
    })
}
