#!/usr/bin/env python3
"""
Phenological Trophic Mismatch & Epoch Beta-Diversity Study across Real Biomes.

Runs `trophic phenology` across cutoff years and terrestrial/freshwater/marine biomes
to quantify turnover (Baselga beta_SIM) vs nestedness (beta_SNE).
"""

from __future__ import annotations

import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BIN = ROOT / "target" / "release" / "trophic"
DEBUG_BIN = ROOT / "target" / "debug" / "trophic"
LEDGER = ROOT / "data" / "ledger"
OUT_JSON = ROOT / "docs" / "research" / "phenology_study.json"


def main() -> None:
    exe = BIN if BIN.exists() else DEBUG_BIN
    rows = []
    for biome in ["forest", "lake", "kelp", "estuary"]:
        for cutoff in [1995, 2005, 2015]:
            proc = subprocess.run(
                [
                    str(exe),
                    "phenology",
                    "--ledger",
                    str(LEDGER),
                    "--biome",
                    biome,
                    "--cutoff-year",
                    str(cutoff),
                ],
                cwd=ROOT,
                check=True,
                capture_output=True,
                text=True,
            )
            data = json.loads(proc.stdout)
            es = data["epoch_shift"]
            pm = data["phenology_mismatch"]
            rows.append(
                {
                    "biome": biome,
                    "cutoff_year": cutoff,
                    "historical_n": es["historical_interactions"],
                    "contemporary_n": es["contemporary_interactions"],
                    "taxon_beta_sor": es["taxon_beta"]["beta_sorensen"],
                    "taxon_beta_sim": es["taxon_beta"]["beta_sim_turnover"],
                    "edge_beta_sor": es["edge_beta"]["beta_sorensen"],
                    "mismatch_days_per_decade": pm["mismatch_trend_days_per_decade"],
                }
            )
    OUT_JSON.write_text(json.dumps({"schema_version": "phenology-study/v1", "rows": rows}, indent=2))
    print(f"Wrote phenology study to {OUT_JSON}")


if __name__ == "__main__":
    main()
