//! Marine pelagic-benthic biological carbon pump, diel vertical migration (DVM)
//! mesopelagic export attenuation (Martin curve), and Sheldon-Blanchard biomass size spectra.

pub mod biological_pump;
pub mod size_spectrum;

pub use biological_pump::{compute_dvm_biological_pump, BiologicalPumpSummary};
pub use size_spectrum::{fit_sheldon_size_spectrum, SizeSpectrumResult};
