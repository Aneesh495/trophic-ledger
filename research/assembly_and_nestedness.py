#!/usr/bin/env python3
"""
Community Assembly & NODF Nestedness Cross-Biome Benchmarking Script.

Runs `trophic assembly` and `trophic nestedness` across biomes and writes summary metrics
to `docs/research/assembly_nestedness.json`.
"""

from __future__ import annotations

import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BIN = ROOT / "target" / "release" / "trophic"
DEBUG_BIN = ROOT / "target" / "debug" / "trophic"
LEDGER = ROOT / "data" / "ledger"
OUT_JSON = ROOT / "docs" / "research" / "assembly_nestedness.json"


def run_json(args: list[str]) -> dict:
    exe = BIN if BIN.exists() else DEBUG_BIN
    return json.loads(subprocess.run([str(exe), *args], cwd=ROOT, check=True, capture_output=True, text=True).stdout)


def main() -> None:
    rows = []
    for biome in ["forest", "lake", "kelp", "estuary"]:
        asm = run_json(["assembly", "--ledger", str(LEDGER), "--biome", biome])
        nodf = run_json(["nestedness", "--ledger", str(LEDGER), "--biome", biome])
        rows.append(
            {
                "biome": biome,
                "established_count": asm["assembly"]["established_count"],
                "blocked_count": asm["assembly"]["blocked_by_trophic_dependency"],
                "betweenness_centralization": asm["centralities"]["betweenness_centralization"],
                "nodf_total": nodf["nodf_total"],
                "connectance_incidence": nodf["connectance_incidence"],
            }
        )
    OUT_JSON.write_text(json.dumps({"schema_version": "assembly-nestedness/v1", "rows": rows}, indent=2))
    print(f"Wrote assembly & nestedness benchmark to {OUT_JSON}")


if __name__ == "__main__":
    main()
