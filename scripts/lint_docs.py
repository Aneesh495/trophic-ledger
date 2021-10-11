#!/usr/bin/env python3
"""
Lints public Markdown documentation, README, ADRs, and walkthroughs for:
1. Absence of em-dash characters and double-hyphen prose dashes
2. Absence of unsupported superlatives or career-portfolio phrasing
3. Presence of required ADR, diagram, and walkthrough artifacts
4. Valid relative file links
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FORBIDDEN_WORDS = [
    "revolutionary",
    "groundbreaking",
    "world-class",
    "best-in-class",
    "state-of-the-art",
    "cutting-edge",
    "unprecedented",
    "game-changing",
    "hire me",
    "resume",
    "job market",
    "recruiter",
]

LINK_RE = re.compile(r"\[[^\]]+\]\(([^)]+)\)")


def check_file(path: Path) -> list[str]:
    errors: list[str] = []
    text = path.read_text(encoding="utf-8")
    in_code_block = False

    for lineno, line in enumerate(text.splitlines(), start=1):
        stripped = line.strip()
        if stripped.startswith("```"):
            in_code_block = not in_code_block
            continue
        if in_code_block:
            continue

        if "\u2014" in line or "\u2013" in line:
            errors.append(f"{path.relative_to(ROOT)}:{lineno}: contains Unicode em/en dash")
        if " -- " in line:
            errors.append(f"{path.relative_to(ROOT)}:{lineno}: contains prose '--' dash")

        lower = line.lower()
        for word in FORBIDDEN_WORDS:
            if word in lower:
                errors.append(f"{path.relative_to(ROOT)}:{lineno}: forbidden phrasing '{word}'")

        for m in LINK_RE.finditer(line):
            target = m.group(1)
            if target.startswith(("http://", "https://", "mailto:", "#")):
                continue
            clean = target.split("#")[0]
            if not clean:
                continue
            resolved = (path.parent / clean).resolve()
            if not resolved.exists():
                errors.append(
                    f"{path.relative_to(ROOT)}:{lineno}: broken relative link '{target}'"
                )

    return errors


def main() -> int:
    md_files = [ROOT / "README.md"] + sorted((ROOT / "docs").rglob("*.md"))
    all_errors: list[str] = []
    for p in md_files:
        if p.exists():
            all_errors.extend(check_file(p))

    adrs = sorted((ROOT / "docs" / "adr").glob("ADR-*.md"))
    dots = sorted((ROOT / "docs" / "diagrams").glob("*.dot"))
    walks = sorted((ROOT / "docs" / "walkthroughs").glob("*.md"))
    if len(adrs) < 12:
        all_errors.append(f"Expected >= 12 ADRs in docs/adr/, found {len(adrs)}")
    if len(dots) < 12:
        all_errors.append(f"Expected >= 12 .dot diagrams in docs/diagrams/, found {len(dots)}")
    if len(walks) < 4:
        all_errors.append(f"Expected >= 4 walkthroughs in docs/walkthroughs/, found {len(walks)}")

    for d in dots:
        if not d.with_suffix(".svg").exists():
            all_errors.append(f"Missing rendered SVG for {d.relative_to(ROOT)}")

    if all_errors:
        for err in all_errors:
            print(f"LINT ERROR: {err}", file=sys.stderr)
        return 1

    print(
        f"Docs lint passed: {len(md_files)} Markdown files, "
        f"{len(adrs)} ADRs, {len(dots)} diagrams, {len(walks)} walkthroughs."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
