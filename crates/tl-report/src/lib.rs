//! Publication export & interoperability formatters for Trophic Ledger:
//! privacy-safe GeoJSON spatial effort grids, standalone SVG trophic-level diagrams,
//! Darwin Core Archive (`DwC-A`) crosswalk exports, and LaTeX comparative tables.

pub mod dwc_export;
pub mod geojson_atlas;
pub mod latex_tables;
pub mod svg_web;

pub use dwc_export::{export_darwin_core_eml_xml, export_darwin_core_occurrences_tsv};
pub use geojson_atlas::export_grid_geojson;
pub use latex_tables::format_biome_metrics_latex;
pub use svg_web::render_food_web_svg;
