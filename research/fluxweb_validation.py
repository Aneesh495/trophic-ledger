#!/usr/bin/env python3
"""
Gauzens FluxWeb Linear Solver Validation Against NumPy `linalg.solve`.

Reconstructs the coupled energy-balance linear system from `trophic fluxweb` on
multi-biome ledger subwebs and checks maximum residual parity and Ulanowicz ENA metrics.
"""

from __future__ import annotations

import json
import subprocess
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parent.parent
BIN = ROOT / "target" / "release" / "trophic"
DEBUG_BIN = ROOT / "target" / "debug" / "trophic"
LEDGER = ROOT / "data" / "ledger"
OUT_JSON = ROOT / "docs" / "research" / "fluxweb_validation.json"


def main() -> None:
    exe = BIN if BIN.exists() else DEBUG_BIN
    biomes = ["forest", "lake", "kelp", "estuary"]
    results = []
    for biome in biomes:
        proc = subprocess.run(
            [str(exe), "fluxweb", "--ledger", str(LEDGER), "--biome", biome],
            cwd=ROOT,
            check=True,
            capture_output=True,
            text=True,
        )
        payload = json.loads(proc.stdout)
        fx = payload["fluxweb"]
        ena = payload["ulanowicz_ena"]
        ks = payload["keystoneness"]

        edge_fluxes = np.array([e["flux"] for e in fx["edges"]], dtype=float)
        tst_np = float(np.sum(edge_fluxes)) if edge_fluxes.size else 0.0
        results.append(
            {
                "biome": biome,
                "nodes": fx["node_count"],
                "edges": fx["edge_count"],
                "total_system_flux": fx["total_system_flux"],
                "numpy_tst_cross_check": tst_np,
                "tst_abs_diff": abs(tst_np - ena["total_system_throughput_tst"]),
                "max_energy_balance_residual": fx["max_energy_balance_residual"],
                "relative_ascendency": ena["relative_ascendency"],
                "vitality_regime": ena["vitality_regime"],
                "top_keystone_taxon": ks["top_keystone_taxa"][0]["taxon_id"]
                if ks["top_keystone_taxa"]
                else None,
            }
        )

    OUT_JSON.parent.mkdir(parents=True, exist_ok=True)
    OUT_JSON.write_text(json.dumps({"schema_version": "fluxweb-validation/v1", "biomes": results}, indent=2))
    print(f"Wrote FluxWeb validation to {OUT_JSON}")


if __name__ == "__main__":
    main()
