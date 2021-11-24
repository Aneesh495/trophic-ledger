//! Brown detrital & microbial-loop food web modeling: fast-green vs slow-brown
//! energy channel coupling asymmetry (Rooney et al. 2006), fungal-to-bacterial F:B
//! microbivore nitrogen mineralization, and CPOM-to-FPOM shredding efficiency.

pub mod detritivore_cascade;
pub mod energy_channels;
pub mod fungal_bacterial;

pub use detritivore_cascade::{
    model_cpom_fpom_fragmentation, DetritalFragmentationCascade,
};
pub use energy_channels::{
    evaluate_fast_slow_channel_coupling, ChannelCouplingStabilityReport,
};
pub use fungal_bacterial::{
    evaluate_fungal_bacterial_mineralization, SoilMicrobialLoopSummary,
};
