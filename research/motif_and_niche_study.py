#!/usr/bin/env python3
"""
Triad Motif Profile (S1-S5), Niche Overlap & Downsizing Cross-Biome Study.

Runs `trophic motifs`, `trophic niche`, and `trophic paleo` across terrestrial,
freshwater, and marine webs in the verified ledger and saves `docs/research/motif_niche_paleo.json`.
"""

from __future__ import annotations

import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BIN = ROOT / "target" / "release" / "trophic"
DEBUG_BIN = ROOT / "target" / "debug" / "trophic"
LEDGER = ROOT / "data" / "ledger"
OUT_JSON = ROOT / "docs" / "research" / "motif_niche_paleo.json"


def run_cmd(args: list[str]) -> dict:
    exe = BIN if BIN.exists() else DEBUG_BIN
    proc = subprocess.run([str(exe), *args], cwd=ROOT, check=True, capture_output=True, text=True)
    return json.loads(proc.stdout)


def main() -> None:
    rows = []
    for biome in ["forest", "lake", "kelp", "estuary"]:
        m = run_cmd(["motifs", "--ledger", str(LEDGER), "--biome", biome])
        n = run_cmd(["niche", "--ledger", str(LEDGER), "--biome", biome])
        p = run_cmd(["paleo", "--ledger", str(LEDGER), "--biome", biome])
        rows.append(
            {
                "biome": biome,
                "motifs": m["motifs"],
                "driver_fraction": m["controllability"]["driver_fraction"],
                "mean_niche_ba": n["niche"]["mean_standardized_breadth"],
                "mean_pianka": n["niche"]["mean_pianka_overlap"],
                "competition_density": n["competition"]["competition_density"],
                "apex_truncation_orders": p["downsizing"]["apex_truncation_orders_of_magnitude"],
                "r50_size_selective": p["defaunation"]["r50_size_selective"],
            }
        )
    OUT_JSON.write_text(json.dumps({"schema_version": "motif-niche-paleo/v1", "biomes": rows}, indent=2))
    print(f"Wrote motif/niche/paleo cross-biome study to {OUT_JSON}")


if __name__ == "__main__":
    main()
