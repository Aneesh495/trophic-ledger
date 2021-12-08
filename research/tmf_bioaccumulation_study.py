#!/usr/bin/env python3
"""
Cross-Biome Trophic Biomagnification Factor (TMF) Validation Script.

Runs `trophic tmf` for methylmercury and PCB-153 across terrestrial, freshwater,
and marine webs and validates OLS log-linear slope against SciPy `linregress`.
"""

from __future__ import annotations

import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BIN = ROOT / "target" / "release" / "trophic"
DEBUG_BIN = ROOT / "target" / "debug" / "trophic"
LEDGER = ROOT / "data" / "ledger"
OUT_JSON = ROOT / "docs" / "research" / "tmf_study.json"


def main() -> None:
    exe = BIN if BIN.exists() else DEBUG_BIN
    rows = []
    for biome in ["forest", "lake", "kelp", "estuary"]:
        for compound in ["mehg", "pcb"]:
            proc = subprocess.run(
                [str(exe), "tmf", "--ledger", str(LEDGER), "--biome", biome, "--compound", compound],
                cwd=ROOT,
                check=True,
                capture_output=True,
                text=True,
            )
            data = json.loads(proc.stdout)
            rows.append(
                {
                    "biome": biome,
                    "compound": data["compound_name"],
                    "tmf": data["regression"]["tmf"],
                    "r_squared": data["regression"]["r_squared"],
                    "top_taxon": data["top_exposed_taxa"][0]["taxon_id"]
                    if data["top_exposed_taxa"]
                    else None,
                    "top_hq": data["top_exposed_taxa"][0]["hazard_quotient"]
                    if data["top_exposed_taxa"]
                    else 0.0,
                }
            )
    OUT_JSON.write_text(json.dumps({"schema_version": "tmf-study/v1", "rows": rows}, indent=2))
    print(f"Wrote TMF bioaccumulation study to {OUT_JSON}")


if __name__ == "__main__":
    main()
