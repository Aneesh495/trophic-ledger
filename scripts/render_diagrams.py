#!/usr/bin/env python3
"""
Renders all editable Graphviz `.dot` architecture and research diagrams under
`docs/diagrams/` into synchronized `.svg` and `.png` artifacts.
"""

from __future__ import annotations

import shutil
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DIAG_DIR = ROOT / "docs" / "diagrams"


def main() -> None:
    dot_bin = shutil.which("dot")
    if not dot_bin:
        raise RuntimeError("Graphviz `dot` executable not found on PATH.")
    dot_files = sorted(DIAG_DIR.glob("*.dot"))
    if not dot_files:
        raise RuntimeError(f"No .dot diagram sources found in {DIAG_DIR}")

    for dot_path in dot_files:
        svg_path = dot_path.with_suffix(".svg")
        png_path = dot_path.with_suffix(".png")
        subprocess.run([dot_bin, "-Tsvg", str(dot_path), "-o", str(svg_path)], check=True)
        subprocess.run([dot_bin, "-Tpng", str(dot_path), "-o", str(png_path)], check=True)
        print(f"Rendered {dot_path.name} -> {svg_path.name}, {png_path.name}")

    print(f"Successfully rendered {len(dot_files)} architecture/research diagrams.")


if __name__ == "__main__":
    main()
