# Walkthrough 02: Versioned Taxon Resolution and Spatial Sensitivity

This walkthrough explains how Trophic Ledger resolves historical synonyms, homonyms, and sensitive species spatial coordinates.

## Source Links

- Taxonomic name normalizer: [normalize.rs](../../crates/tl-taxonomy/src/normalize.rs)
- Versioned snapshot and atomic seal: [snapshot.rs](../../crates/tl-taxonomy/src/snapshot.rs)
- Synonym/homonym resolver and rank rollup: [resolver.rs](../../crates/tl-taxonomy/src/resolver.rs)
- Inverted trigram fuzzy index: [fuzzy_index.rs](../../crates/tl-taxonomy/src/fuzzy_index.rs)
- Spatial sensitivity grid quantization: [geo.rs](../../crates/tl-types/src/geo.rs)

## Execution Flow

1. `normalize_scientific_name` strips parenthetical authorship and uncertainty qualifiers (`cf.`, `aff.`, `sp.`).
2. `TaxonResolver::resolve` checks exact accepted names and historical alias validity intervals (`valid_from_year..=valid_to_year`), resolving `Felis concolor` in `1985` to `TL:Puma_concolor` with `AmbiguityFlag::SynonymMapped`.
3. Cross-kingdom homonyms (such as `Morus` in Plantae vs Animalia) trigger `AmbiguityFlag::HomonymConflict`, retaining all candidate IDs while prioritizing the matching `kingdom_hint`.
4. Protected taxa in `default_sensitive_taxa()` or flagged with GBIF IUCN threat categories (`CR`, `EN`, `VU`, `NT`) are passed through `GeneralizedLocation::from_coordinate`, quantizing to `>= 1.0` degree cells (`>= 2.0` for `CriticallyProtected`) and setting `raw_lat_redacted = None` and `raw_lon_redacted = None`.
