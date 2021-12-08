#!/usr/bin/env python3
"""
Metabolic Theory of Ecology & Deutsch Thermal Performance Curve Sweep.

Computes Boltzmann-Arrhenius metabolic amplification (`E = 0.65 eV`) and asymmetric
thermal performance mismatches across temperature anomalies (-2 C to +6 C) for
reproducibility cross-checks in `THESIS.md`.
"""

from __future__ import annotations

import json
import math
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parent.parent
OUT_JSON = ROOT / "docs" / "research" / "mte_thermal_sweep.json"
KB_EV = 8.617333262e-5


def main() -> None:
    temps = np.linspace(4.0, 30.0, 27)
    t_ref = 288.15
    e_act = 0.65
    rows = []
    for t_c in temps:
        t_k = float(t_c) + 273.15
        arrh = math.exp(-e_act * (1.0 / t_k - 1.0 / t_ref) / KB_EV)
        # Predator cooler optimum (16 C) vs prey warmer optimum (21 C)
        p_pred = math.exp(-((t_c - 16.0) / 9.0) ** 2) if t_c <= 16.0 else max(0.0, 1.0 - ((t_c - 16.0) / 8.0) ** 2)
        p_prey = math.exp(-((t_c - 21.0) / 10.0) ** 2) if t_c <= 21.0 else max(0.0, 1.0 - ((t_c - 21.0) / 10.0) ** 2)
        rows.append(
            {
                "temp_c": float(t_c),
                "arrhenius_multiplier": float(arrh),
                "predator_perf": float(p_pred),
                "prey_perf": float(p_prey),
                "thermal_mismatch": float(p_pred - p_prey),
            }
        )
    OUT_JSON.write_text(json.dumps({"schema_version": "mte-thermal-sweep/v1", "rows": rows}, indent=2))
    print(f"Wrote MTE thermal sweep to {OUT_JSON}")


if __name__ == "__main__":
    main()
