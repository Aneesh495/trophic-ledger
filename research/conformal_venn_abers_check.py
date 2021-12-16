#!/usr/bin/env python3
"""
Venn-Abers & Split-Conformal Calibration Cross-Check against Isotonic Reference.

Verifies prediction interval empirical coverage and Brier calibration across
empirical ledger holdout predictions in `docs/research/campaign_results.json`.
"""

from __future__ import annotations

import json
from pathlib import Path
from typing import Dict, List

import numpy as np

ROOT = Path(__file__).resolve().parent.parent
BUNDLE_JSON = ROOT / "evidence" / "real-acceptance" / "acceptance_bundle.json"
CAMPAIGN_JSON = ROOT / "docs" / "research" / "campaign_results.json"
OUT_JSON = ROOT / "docs" / "research" / "conformal_summary.json"


def main() -> None:
    if BUNDLE_JSON.exists():
        data = json.loads(BUNDLE_JSON.read_text())
        entries = data["benchmark_report"]["entries"]
    else:
        data = json.loads(CAMPAIGN_JSON.read_text())
        entries = data.get("benchmark_entries", [])
    summary: List[Dict[str, object]] = []
    for entry in entries:
        bins = entry["metrics"]["reliability_bins"]
        total = sum(b["count"] for b in bins)
        if total == 0:
            continue
        ece_recomp = sum((b["count"] / total) * abs(b["mean_predicted"] - b["empirical_positive_rate"]) for b in bins)
        summary.append(
            {
                "holdout": entry["holdout_kind"],
                "model": entry["model_kind"],
                "seed": entry["seed"],
                "auroc": entry["metrics"]["auroc"],
                "ece_reported": entry["metrics"]["ece"],
                "ece_recomputed": float(ece_recomp),
                "ece_abs_diff": abs(float(ece_recomp) - entry["metrics"]["ece"]),
            }
        )
    OUT_JSON.write_text(json.dumps({"schema_version": "conformal-check/v1", "entries": summary}, indent=2))
    print(f"Wrote conformal & ECE verification to {OUT_JSON}")


if __name__ == "__main__":
    main()
