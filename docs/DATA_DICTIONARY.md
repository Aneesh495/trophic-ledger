# Trophic Ledger Data Dictionary

This document defines the canonical schemas, units, identifiers, and invariants enforced across `tl-types`, `tl-ingest`, and persisted ledger shards under `data/ledger/`.

## 1. Configuration Contract (`ConfigV1`)

| Field | Type | Constraints / Semantics |
| --- | --- | --- |
| `schema_version` | string | Must equal `"trophic-ledger/v1"`. Incompatible versions fail before state mutation. |
| `resource_bounds.max_memory_bytes` | u64 | Minimum 64 MiB. Caps in-memory buffers during ingestion and ODE solving. |
| `resource_bounds.max_storage_bytes` | u64 | Must be `<= 5,000,000,000` bytes (5 GB project ceiling). |
| `resource_bounds.max_transfer_bytes` | u64 | Must be `> 0` and `<= max_storage_bytes`. Bounds remote GloBI/GBIF streams. |
| `ingestion.allowed_licenses` | list | Non-empty set of permissive/non-commercial licenses (`Cc0`, `CcBy`, `CcBySa`, `CcByNc`, `OpenGovernment`, `CustomPermissive`). `Restricted` is always rejected. |
| `ingestion.sensitive_min_grid_deg` | f64 | Must be finite and `>= 0.5` degrees (`1.0` degree default for `Sensitive`, `2.0` for `CriticallyProtected`). |

## 2. Taxonomic Records (`TaxonNode`, `TaxonNameRecord`)

| Field | Type | Semantics |
| --- | --- | --- |
| `taxon_id` | string | Canonical identifier (`TL:Canis_lupus`, `COL:FMD8`, `GBIF:5219243`). |
| `accepted_name` | string | Normalized binomial/uninomial scientific name stripped of parenthetical authorship. |
| `rank` | enum | `kingdom`, `phylum`, `class`, `order`, `family`, `genus`, `species`, `subspecies`, `unranked`. |
| `status` | enum | `accepted`, `synonym`, `homonym`, `doubtful`, `historical`. |
| `valid_from_year`, `valid_to_year` | i32 option | Temporal interval during which a historical synonym or binomial was in active usage. |
| `flags` | list | Explicit resolution flags: `exact_accepted`, `synonym_mapped`, `homonym_conflict`, `historical_usage`, `rank_mismatch`, `fuzzy_candidate`, `unresolved_token`. |

## 3. Separated Evidence Channels (`EvidenceEdgeBundle`)

| Field | Type | Invariant |
| --- | --- | --- |
| `feeding_evidence` | list | Strictly `EvidenceChannel::DirectFeeding` stamps with `is_hypothesis == false`. |
| `co_occurrence_evidence` | list | Strictly `EvidenceChannel::CoOccurrence` stamps. Never increments `feeding_support_score`. |
| `literature_citations` | list | Strictly `EvidenceChannel::LiteratureCitation` stamps. Never increments `feeding_support_score`. |
| `model_hypotheses` | list | Strictly `EvidenceChannel::ModelHypothesis` predictions. |
| `feeding_support_score` | f64 | Bounded saturation `1 - exp(-sum_w / 3)`. Must be `0.0` if `feeding_evidence` is empty. |

## 4. Spatial Generalization (`GeneralizedLocation`)

| Field | Type | Semantics |
| --- | --- | --- |
| `grid_id` | string | Deterministic cell identifier `G{res}_{center_lat}_{center_lon}`. |
| `resolution_deg` | f64 | Quantization cell width in degrees (`>= 1.0` for `Sensitive`, `>= 2.0` for `CriticallyProtected`). |
| `raw_lat_redacted`, `raw_lon_redacted` | f64 option | Guaranteed `null` whenever `sensitivity_tier != Public`. |

## 5. Functional Traits & Units (`FunctionalTraits`)

| Field | Unit | Semantics |
| --- | --- | --- |
| `body_mass` | grams (`g`) | Canonical body mass converted from `ug`, `mg`, `g`, or `kg`. |
| `biomass_g_m2` | `g / m^2` | Canonical areal biomass converted from `kg/ha` (`* 0.1`) or `mg/m^2` (`* 0.001`). |
| `temperature_kelvin` | Kelvin (`K`) | Canonical temperature converted from Celsius (`C + 273.15`). |
| `timestamp` | UTC ISO-8601 | Validated ecological survey range `[1700, 2030]`. |
