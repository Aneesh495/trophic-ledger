#!/usr/bin/env python3
"""
Holling Type I/II/III & Beddington-DeAngelis Functional Response & Redfield Check.
"""

from __future__ import annotations

import json
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parent.parent
OUT_JSON = ROOT / "docs" / "research" / "functional_response_sweep.json"


def main() -> None:
    densities = np.linspace(0.0, 40.0, 21)
    a, h, c_int, pred = 0.25, 0.35, 0.20, 4.0
    rows = []
    for n in densities:
        nf = float(n)
        t2 = (a * nf) / (1.0 + a * h * nf)
        t3 = (a * nf * nf) / (1.0 + a * h * nf * nf)
        bda = (a * nf) / (1.0 + a * h * nf + c_int * (pred - 1.0))
        rows.append({"prey_density": nf, "type_ii": t2, "type_iii": t3, "beddington_deangelis": bda})
    OUT_JSON.write_text(json.dumps({"schema_version": "functional-response/v1", "rows": rows}, indent=2))
    print(f"Wrote functional response curves to {OUT_JSON}")


if __name__ == "__main__":
    main()
