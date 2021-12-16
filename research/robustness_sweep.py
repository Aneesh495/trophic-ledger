#!/usr/bin/env python3
"""
Ledger Audit & Spatial Hotspot Sensitivity Sweep across Bandwidth Parameters.

Runs `trophic audit` and `trophic spatial-hotspots` across multiple KDE kernel bandwidths
to measure Getis-Ord Gi* hot/coldspot count stability and spatial Gini inequality.
"""

from __future__ import annotations

import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BIN = ROOT / "target" / "release" / "trophic"
DEBUG_BIN = ROOT / "target" / "debug" / "trophic"
LEDGER = ROOT / "data" / "ledger"
OUT_JSON = ROOT / "docs" / "research" / "robustness_sweep.json"


def main() -> None:
    exe = BIN if BIN.exists() else DEBUG_BIN
    audit_proc = subprocess.run(
        [str(exe), "audit", "--ledger", str(LEDGER)],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
    )
    audit = json.loads(audit_proc.stdout)

    spatial_rows = []
    for bw in [300, 650, 1000, 1500]:
        sp_proc = subprocess.run(
            [str(exe), "spatial-hotspots", "--ledger", str(LEDGER), "--bandwidth-km", str(bw)],
            cwd=ROOT,
            check=True,
            capture_output=True,
            text=True,
        )
        sp = json.loads(sp_proc.stdout)
        hs = sp["hotspots"]
        es = sp["effort_surface"]
        spatial_rows.append(
            {
                "bandwidth_km": bw,
                "cell_count": hs["cell_count"],
                "hotspots_p05": hs["hot_spot_count"],
                "coldspots_p05": hs["cold_spot_count"],
                "effort_gini": es["gini_inequality"],
            }
        )

    OUT_JSON.write_text(
        json.dumps(
            {
                "schema_version": "robustness-sweep/v1",
                "completeness_audit": audit["completeness"],
                "provenance_passed": audit["provenance"]["audit_passed"],
                "spatial_bandwidth_sweep": spatial_rows,
            },
            indent=2,
        )
    )
    print(f"Wrote robustness sweep to {OUT_JSON}")


if __name__ == "__main__":
    main()
