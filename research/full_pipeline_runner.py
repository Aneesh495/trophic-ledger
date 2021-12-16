#!/usr/bin/env python3
"""
Unified Reproducible Research Pipeline Runner for Trophic Ledger.

Executes all secondary statistical, parity, isotopic, FluxWeb, phenological,
conservation, and figure/notebook validation scripts sequentially, verifying exit 0.
"""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCRIPTS = [
    "research/campaign.py",
    "research/provenance_impact.py",
    "research/statistical_tests.py",
    "research/sklearn_cross_check.py",
    "research/isotope_benchmark.py",
    "research/fluxweb_validation.py",
    "research/phenology_mismatch_study.py",
    "research/robustness_sweep.py",
    "research/motif_and_niche_study.py",
    "research/tmf_bioaccumulation_study.py",
    "research/assembly_and_nestedness.py",
    "research/conformal_venn_abers_check.py",
    "research/conservation_reserve_opt.py",
    "research/mte_thermal_performance_study.py",
    "research/cross_crate_verification.py",
    "research/figures.py",
    ["research/build_notebooks.py", "--execute"],
]


def main() -> int:
    for item in SCRIPTS:
        cmd = item if isinstance(item, list) else [item]
        label = " ".join(cmd)
        print(f"=== Running {label} ===", flush=True)
        proc = subprocess.run([sys.executable, *cmd], cwd=ROOT)
        if proc.returncode != 0:
            print(f"FAILED: {label} (exit {proc.returncode})", file=sys.stderr)
            return proc.returncode
    print(f"All {len(SCRIPTS)} research pipeline scripts completed cleanly.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
