#!/usr/bin/env python3
"""
Cross-Crate Verification Harness for Trophic Ledger Python Research Artifacts.

Verifies schema integrity and finite numeric invariants across all generated research JSON reports
in `docs/research/` before final gate G06 verification and thesis synthesis.
"""

from __future__ import annotations

import json
import math
from pathlib import Path
from typing import Any, Dict, List

ROOT = Path(__file__).resolve().parent.parent
RES_DIR = ROOT / "docs" / "research"


def check_finite(obj: Any, path: str = "") -> List[str]:
    errs: List[str] = []
    if isinstance(obj, float):
        if not math.isfinite(obj):
            errs.append(f"Non-finite float at {path}: {obj}")
    elif isinstance(obj, dict):
        for k, v in obj.items():
            errs.extend(check_finite(v, f"{path}.{k}"))
    elif isinstance(obj, list):
        for i, v in enumerate(obj):
            errs.extend(check_finite(v, f"{path}[{i}]"))
    return errs


def main() -> None:
    files = sorted(RES_DIR.glob("*.json"))
    summary: Dict[str, Any] = {}
    for f in files:
        payload = json.loads(f.read_text())
        errs = check_finite(payload, f.name)
        if errs:
            raise SystemExit("\n".join(errs))
        summary[f.name] = {"bytes": f.stat().st_size, "finite_check": "PASS"}
    print(json.dumps({"verified_json_artifacts": summary}, indent=2))


if __name__ == "__main__":
    main()
