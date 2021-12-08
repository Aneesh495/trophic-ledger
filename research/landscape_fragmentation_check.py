#!/usr/bin/env python3
"""
Hanski Landscape Fragmentation & Island Biogeography Sensitivity Sweep.
"""

from __future__ import annotations

import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT_JSON = ROOT / "docs" / "research" / "island_landscape_sweep.json"


def main() -> None:
    rows = []
    for area in [15.0, 60.0, 200.0, 500.0]:
        for iso in [5.0, 30.0, 80.0, 150.0]:
            i_rate = 0.45 * math.exp(-0.008 * iso)
            e_rate = 0.55 * (area ** -0.35) * 1.65
            s_star = 200.0 * (i_rate / (i_rate + e_rate))
            rows.append(
                {
                    "area_km2": area,
                    "isolation_km": iso,
                    "colonization_i": i_rate,
                    "extinction_e": e_rate,
                    "s_star": s_star,
                }
            )
    OUT_JSON.write_text(json.dumps({"schema_version": "island-landscape/v1", "grid": rows}, indent=2))
    print(f"Wrote island & landscape sweep to {OUT_JSON}")


if __name__ == "__main__":
    main()
