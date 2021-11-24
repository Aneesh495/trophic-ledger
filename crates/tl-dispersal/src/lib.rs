//! Mechanistic organismal dispersal kernels (Clark 2Dt fat-tailed, exponential, riverine
//! asymmetric drift) and MacArthur-Wilson equilibrium island biogeography richness models.

pub mod island_biogeography;
pub mod kernels;

pub use island_biogeography::{evaluate_island_equilibrium, IslandEquilibriumResult};
pub use kernels::{
    dispersal_kernel_density, expected_dispersal_reach_km, DispersalKernelKind,
};
