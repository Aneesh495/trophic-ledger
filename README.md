# Trophic Ledger

Trophic Ledger is an academic food web laboratory with auditable evidence across predator, prey, producer, consumer, and decomposer interactions. It separates direct feeding observations from co-occurrence signals, literature citations, and trained model hypotheses inside a versioned taxonomic and spatial atlas.

## Quick start

```sh
make bootstrap
make demo RUN_ID=first-demo
make verify EVIDENCE=evidence/first-demo
```

To start the interactive atlas and counterfactual simulation server:

```sh
make serve PORT=8765
```

## Core invariants

1. **Separated evidence channels**: Direct feeding observations (gut contents, stable isotopes, metabarcoding, direct predation) are never merged into or promoted from co-occurrence records, literature citations, or model predictions.
2. **Sensitive species spatial aggregation**: Threatened or sensitive taxa are quantized to coarse grid cells (`>= 1.0` degree, `>= 2.0` degrees for critically protected taxa) with raw coordinates stripped from ledger shards and exported maps.
3. **Versioned taxon resolution**: Historical binomials, synonyms, homonym collisions, and rank mismatches are tracked with validity intervals and explicit ambiguity flags rather than silently collapsed.
4. **Independent verification**: Every ledger, ML benchmark, dynamical simulation, and counterfactual cascade is hashed and cross-checked against independent graph and stability oracles, alongside semantic negative controls.
