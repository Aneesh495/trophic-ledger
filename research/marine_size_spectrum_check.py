#!/usr/bin/env python3
"""
Sheldon Marine Biomass Size-Spectrum & DVM Carbon Pump Reference Check.
"""

from __future__ import annotations

import json
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parent.parent
OUT_JSON = ROOT / "docs" / "research" / "marine_pump_spectrum.json"


def main() -> None:
    masses = np.array([1e-3, 1e-1, 10.0, 1e3, 1e5])
    # Slightly exploited marine slope (-1.08 => abundance ~ M^-1.08 => biomass ~ M^-0.08)
    biomasses = 12.0 * (masses ** -0.08)
    abundances = biomasses / masses
    slope, intercept = np.polyfit(np.log10(masses), np.log10(abundances), 1)
    temps = np.linspace(2.0, 28.0, 14)
    pumps = []
    for sst in temps:
        f_ratio = float(np.clip(0.48 - 0.015 * sst, 0.06, 0.55))
        export_1000 = 850.0 * f_ratio * ((1000.0 / 100.0) ** -0.86)
        pumps.append({"sst_c": float(sst), "f_ratio": f_ratio, "export_1000m_mg_c_m2_d": float(export_1000)})

    OUT_JSON.write_text(
        json.dumps(
            {
                "schema_version": "marine-pump-spectrum/v1",
                "size_spectrum_slope_b": float(slope),
                "size_spectrum_intercept": float(intercept),
                "sst_export_curve": pumps,
            },
            indent=2,
        )
    )
    print(f"Wrote marine pump & spectrum check to {OUT_JSON}")


if __name__ == "__main__":
    main()
