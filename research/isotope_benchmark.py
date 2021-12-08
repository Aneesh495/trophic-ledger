#!/usr/bin/env python3
"""
Bayesian Stable Isotope Mixing Benchmark & NumPy Reference Cross-Check.

Executes `trophic isotopes` across synthetic consumer mixtures with known ground-truth
prey proportions, compares Rust CLR-MCMC posterior recovery against constrained SciPy
SLSQP simplex optimization, and writes `docs/research/isotope_benchmark.json`.
"""

from __future__ import annotations

import json
import subprocess
from pathlib import Path
from typing import Dict, List

import numpy as np
from scipy.optimize import minimize

ROOT = Path(__file__).resolve().parent.parent
BIN = ROOT / "target" / "release" / "trophic"
DEBUG_BIN = ROOT / "target" / "debug" / "trophic"
OUT_JSON = ROOT / "docs" / "research" / "isotope_benchmark.json"

PREY = [
    {"id": "TL:Odocoileus_hemionus", "d13c": -26.8, "d15n": 4.5},
    {"id": "TL:Myodes_rutilus", "d13c": -24.1, "d15n": 5.0},
    {"id": "TL:Lepus_americanus", "d13c": -27.4, "d15n": 4.0},
]
TDF_C, TDF_N = 0.4, 3.4


def scipy_simplex_solve(obs_c: float, obs_n: float) -> np.ndarray:
    """Finds constrained MLE proportions on the 3-simplex matching (d13C, d15N)."""
    prey_c = np.array([p["d13c"] + TDF_C for p in PREY])
    prey_n = np.array([p["d15n"] + TDF_N for p in PREY])

    def loss(w: np.ndarray) -> float:
        return float((w @ prey_c - obs_c) ** 2 + (w @ prey_n - obs_n) ** 2 + 1e-4 * np.sum((w - 1.0 / 3.0) ** 2))

    res = minimize(
        loss,
        x0=np.full(3, 1.0 / 3.0),
        bounds=[(0.0, 1.0)] * 3,
        constraints={"type": "eq", "fun": lambda w: np.sum(w) - 1.0},
        method="SLSQP",
    )
    return res.x


def main() -> None:
    exe = BIN if BIN.exists() else DEBUG_BIN
    cases = [
        {"label": "vole_specialist", "true_w": [0.15, 0.70, 0.15]},
        {"label": "deer_carrion_shift", "true_w": [0.65, 0.20, 0.15]},
        {"label": "balanced_generalist", "true_w": [0.34, 0.33, 0.33]},
    ]
    rows: List[Dict[str, object]] = []
    for case in cases:
        w = np.asarray(case["true_w"], dtype=float)
        obs_c = float(w @ np.array([p["d13c"] + TDF_C for p in PREY]))
        obs_n = float(w @ np.array([p["d15n"] + TDF_N for p in PREY]))
        sp_w = scipy_simplex_solve(obs_c, obs_n)

        proc = subprocess.run(
            [
                str(exe),
                "isotopes",
                "--consumer",
                "TL:Vulpes_vulpes",
                "--d13c",
                f"{obs_c:.4f}",
                "--d15n",
                f"{obs_n:.4f}",
            ],
            cwd=ROOT,
            check=True,
            capture_output=True,
            text=True,
        )
        rust_out = json.loads(proc.stdout)
        rust_map = {f["prey_taxon_id"]: f["mean"] for f in rust_out["posterior"]["fractions"]}
        rust_w = np.array([rust_map[p["id"]] for p in PREY])
        mae_vs_scipy = float(np.mean(np.abs(rust_w - sp_w)))
        rows.append(
            {
                "case": case["label"],
                "obs_d13c": obs_c,
                "obs_d15n": obs_n,
                "true_fractions": w.tolist(),
                "scipy_slsqp": sp_w.tolist(),
                "rust_mcmc_mean": rust_w.tolist(),
                "max_rhat": rust_out["posterior"]["max_rhat"],
                "mae_vs_scipy_simplex": mae_vs_scipy,
            }
        )

    OUT_JSON.parent.mkdir(parents=True, exist_ok=True)
    OUT_JSON.write_text(json.dumps({"schema_version": "isotope-benchmark/v1", "cases": rows}, indent=2))
    print(f"Wrote isotope benchmark report to {OUT_JSON}")


if __name__ == "__main__":
    main()
