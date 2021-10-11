# Data Sources, Provenance, and Licensing

Trophic Ledger separates external licensed ecological corpora from synthetic deterministic fixtures and marks model-derived hypotheses separately from empirical records.

## 1. Authorized External Sources

| Source | Endpoint / Revision | Posted License Handling | Role in Trophic Ledger |
| --- | --- | --- | --- |
| Global Biotic Interactions (GloBI) | `interactions.tsv.gz` snapshot & `/interaction` API | Per-namespace license mapping (`Cc0`, `CcBy`, `CcByNc`); restricted/unlicensed rejected | Primary feeding (`preysOn`, `eats`, `parasiteOf`, `pollinates`) and literature citation edges |
| Global Biodiversity Information Facility (GBIF) | `/v1/occurrence/search` | Parsed per-record license (`CC0_1_0`, `CC_BY_4_0`, `CC_BY_NC_4_0`) | Population abundance observations, survey context, and IUCN Red List sensitivity tagging |
| Curated Allometric Trait Baseline | `crates/tl-ingest/src/traits_store.rs` | CC0 (PanTHERIA / FishBase / EltonTraits inspired priors) | Body mass (g), trophic guild, metabolic group, dispersal range, and optimal predator-prey mass ratio |

## 2. Sensitive Species Protection

Following GBIF sensitive-species best practices, taxa listed under `default_sensitive_taxa()` or flagged by GBIF with `iucnRedListCategory` in `{CR, EN, VU, NT}` are quantized onto spatial grids of `>= 1.0` degree (`>= 2.0` degrees for critically protected taxa). Raw latitude and longitude fields are stripped prior to shard serialization, API responses, and map exports.

## 3. Noise Rejection and Deduplication

GloBI raw interaction dumps include occasional bibliographic references and URLs in taxon columns. `tl-taxonomy` rejects any token containing HTTP URLs, DOIs, `et al.`, journal metadata, or multi-author comma lists before vertex creation, logging rejected counts in `GlobiIngestStats`.
