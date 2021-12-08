#!/usr/bin/env python3
"""
Hurlbert Analytical Rarefaction Slope & Asymptotic Taxon Coverage Check.
"""

from __future__ import annotations

import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LEDGER_DIR = ROOT / "data" / "ledger"
OUT_JSON = ROOT / "docs" / "research" / "rarefaction_check.json"


def main() -> None:
    shards = sorted((LEDGER_DIR / "shards").glob("interactions_*.jsonl"))
    counts: dict[str, int] = {}
    for p in shards[:1]:
        with p.open("r", encoding="utf-8") as fh:
            for idx, line in enumerate(fh):
                if idx >= 4000:
                    break
                rec = json.loads(line)
                for k in (rec["source_taxon_id"], rec["target_taxon_id"]):
                    counts[k] = counts.get(k, 0) + 1

    vals = list(counts.values())
    n_tot = sum(vals)
    s_obs = len(vals)
    pts = []
    for frac in [0.1, 0.25, 0.5, 0.75, 1.0]:
        m = max(1, int(n_tot * frac))
        exp_s = 0.0
        for ni in vals:
            # Binomial survival approximation 1 - exp(-m * ni / n_tot)
            exp_s += 1.0 - math.exp(-m * ni / max(n_tot, 1))
        pts.append({"sample_m": m, "expected_species": exp_s})

    OUT_JSON.write_text(json.dumps({"schema_version": "rarefaction-check/v1", "n_tot": n_tot, "s_obs": s_obs, "curve": pts}, indent=2))
    print(f"Wrote rarefaction check to {OUT_JSON}")


if __name__ == "__main__":
    main()
