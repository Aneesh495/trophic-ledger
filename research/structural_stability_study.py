#!/usr/bin/env python3
"""
May Complexity-Stability Bound & Structural Feasibility Cross-Biome Study.
"""

from __future__ import annotations

import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CAMPAIGN_JSON = ROOT / "docs" / "research" / "campaign_results.json"
OUT_JSON = ROOT / "docs" / "research" / "structural_stability.json"


def main() -> None:
    data = json.loads(CAMPAIGN_JSON.read_text())
    rows = []
    for biome, info in data["biome_comparison"].items():
        m = info["metrics"]
        s = max(m["species_count"], 1)
        c = max(m["directed_connectance"], 0.0)
        mod_q = m["modularity_q"]
        # Effective modular attenuation reduces global interaction variance
        eff_sigma = 0.25 * (1.0 - 0.5 * max(mod_q, 0.0))
        may_val = eff_sigma * math.sqrt(s * c)
        rows.append(
            {
                "biome": biome,
                "species": s,
                "connectance": c,
                "modularity_q": mod_q,
                "effective_may_complexity": may_val,
            }
        )
    OUT_JSON.write_text(json.dumps({"schema_version": "structural-stability/v1", "biomes": rows}, indent=2))
    print(f"Wrote structural stability summary to {OUT_JSON}")


if __name__ == "__main__":
    main()
