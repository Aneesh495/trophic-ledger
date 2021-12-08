#!/usr/bin/env python3
"""
Host-Parasite Dilution Effect & Cophylogenetic Congruence Benchmark Script.

Runs `trophic conservation` and `trophic parasite` CLI diagnostics on the ledger
to evaluate spatial complementarity reserve plans and biodiversity dilution R0.
"""

from __future__ import annotations

import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BIN = ROOT / "target" / "release" / "trophic"
DEBUG_BIN = ROOT / "target" / "debug" / "trophic"
LEDGER = ROOT / "data" / "ledger"
OUT_JSON = ROOT / "docs" / "research" / "conservation_parasite.json"


def run_cmd(args: list[str]) -> dict:
    exe = BIN if BIN.exists() else DEBUG_BIN
    return json.loads(subprocess.run([str(exe), *args], cwd=ROOT, check=True, capture_output=True, text=True).stdout)


def main() -> None:
    par = run_cmd(["parasite", "--ledger", str(LEDGER)])
    con = run_cmd(["conservation", "--ledger", str(LEDGER), "--biome", "forest"])
    OUT_JSON.write_text(json.dumps({"schema_version": "conservation-parasite/v1", "parasite": par, "conservation": con}, indent=2))
    print(f"Wrote conservation & parasite report to {OUT_JSON}")


if __name__ == "__main__":
    main()
