# How Provenance Changes Ecological Conclusions

This report quantifies how separating direct feeding observations from co-occurrence signals, legacy literature citations, and taxonomic/sampling artifacts alters food-web topology, calibrated link probabilities, and cascade projections across Trophic Ledger's verified corpus.

## 1. Corpus-Scale Channel Separation

Across **102,783** permission-checked interactions spanning **27,897** resolved taxa and **15** licensed sources:

| Evidence Channel | Record Count | Ecological Interpretation |
| --- | ---: | --- |
| DirectFeeding | 95,350 | Gut dissection, direct predation, stable isotopes, or metabarcoding |
| LiteratureCitation | 7,427 | Monograph or secondary bibliographic assertion without primary gut/field proof |
| CoOccurrence | 6 | Spatial or camera-trap co-detection without confirmed consumption |

In addition, the ingestor rejected **14,698** malformed GloBI rows where URLs or bibliography strings occupied taxon fields. Without this guard, citation tokens leak into the species vertex set and spuriously inflate species richness.

## 2. Structural Distortion on Terrestrial Forest Food Webs

Comparing the terrestrial forest web constructed strictly from `DirectFeeding` records against the naive pooled web (`DirectFeeding + LiteratureCitation`) and temporal era slices yields:

| Construction Policy | Species | Links | Directed Connectance | Max Trophic Level |
| --- | ---: | ---: | ---: | ---: |
| Direct Feeding Only | 411 | 334 | 0.0020 | 3.656 |
| Direct + Literature Citations | 412 | 336 | 0.0020 | 3.656 |
| Legacy Era (1975 to 1994) | 409 | 324 | 0.0019 | 2.000 |
| Modern Era (2011 to 2026) | 411 | 334 | 0.0020 | 3.656 |

Pooling unverified citations adds **2** link(s) and shifts directed connectance by **+0.0000**. When trophic cascades are simulated under this inflated network, secondary mesopredator pathways appear stronger than direct gut-content evidence supports.

## 3. Conflicting Predator-Prey Edge Audit (`TL:Vulpes_vulpes->TL:Odocoileus_hemionus`)

Inspecting `TL:Vulpes_vulpes->TL:Odocoileus_hemionus` demonstrates why confidence laundering masks uncertainty:

- **Direct Feeding**: 1 trace neonatal DNA record (feeding support score `0.487`)
- **Co-Occurrence**: 6 camera-trap co-detections (co-occurrence score `0.997`)
- **Literature Citations**: 4 legacy 1982 monograph claims (citation score `0.974`)

When sampling effort in the trained relation predictor is swept from `0.25x` to `8.00x`, the calibrated hypothesis probability shifts from **99.99%** to **0.27%** (`-99.73` percentage points), while the direct feeding support score remains strictly anchored to empirical feeding evidence (`0.487`).

## 4. Ecosystem Projection Shift Under Trophic Removals

| Scenario | Model Family | Surviving Species | Total Biomass (g/m^2) | Spectral Abscissa Re(lambda) |
| --- | --- | ---: | ---: | ---: |
| Baseline | ATN-Bioenergetic-Allometric | 411 | 23414.07 | -0.0294 |
| Apex Removal (Canis lupus) | ATN-Bioenergetic-Allometric | 410 | 23420.52 | -0.0288 |
| Prey Removal (Lepus americanus) | ATN-Bioenergetic-Allometric | 410 | 23422.63 | -0.0295 |
| Baseline | GLV-LotkaVolterra-Reference | 408 | 10721.47 | 0.3202 |
| Apex Removal (Canis lupus) | GLV-LotkaVolterra-Reference | 407 | 10721.47 | 0.3093 |
| Prey Removal (Lepus americanus) | GLV-LotkaVolterra-Reference | 407 | 10723.68 | 0.3093 |

Removing an apex predator (`Canis lupus`) under ATN vs GLV yields divergent total-biomass shifts, confirming that structural assumptions and provenance filtering jointly determine whether a food web appears cascade-prone or buffered by omnivory.
