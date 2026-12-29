"""Capture only native reports from a fresh synthetic ledger, never live records."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile

OUT = Path("web/synthetic-atlas/data")
LAYERS = ("direct_feeding_only", "feeding_plus_citations", "include_hypotheses")


def run(*args):
    return subprocess.check_output(["target/release/trophic", *map(str, args)], timeout=180)


def read(path):
    return json.loads(path.read_bytes())


def check_no_locations(value):
    if isinstance(value, dict):
        for key, child in value.items():
            assert key.lower() not in {"lat", "lon", "latitude", "longitude", "coordinates", "coordinate", "geolocation", "location"}, key
            check_no_locations(child)
    elif isinstance(value, list):
        for child in value:
            check_no_locations(child)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as stage:
        ledger = Path(stage) / "synthetic"
        receipt = json.loads(run("bootstrap", "--out-dir", ledger, "--source-revision", os.environ["GITHUB_SHA"]))
        assert receipt["status"] == "ok"
        records = []
        for biome in ("forest", "lake"):
            graph_path = OUT / (biome + "-graph.json")
            run("export", "--ledger", ledger, "--biome", biome, "--format", "json", "--out", graph_path)
            graph = read(graph_path)
            assert graph["schema_version"] == "trophic-web-export/v1"
            assert graph["nodes"] and len(graph["nodes"]) == graph["metrics"]["species_count"]
            assert len(graph["edges"]) == graph["metrics"]["link_count"]
            reports = {}
            for layer in LAYERS:
                path = OUT / (biome + "-" + layer + ".json")
                run("web", "--ledger", ledger, "--biome", biome, "--layer", layer, "--out", path)
                report = read(path)
                assert report["oracle"]["passed"], (biome, layer)
                reports[layer] = report
            assert graph["metrics"] == reports[LAYERS[0]]["metrics"]
            assert graph["trophic_levels"] == reports[LAYERS[0]]["trophic_levels"]
            scenario_path = OUT / (biome + "-scenario.json")
            run("scenario", "--ledger", ledger, "--biome", biome, "--delta-celsius", "2.5", "--producer-scale", "0.8", "--out", scenario_path)
            scenario = read(scenario_path)
            assert scenario["outcomes"]
            for item in [graph, *reports.values(), scenario]:
                check_no_locations(item)
            files = [graph_path, scenario_path, *(OUT / (biome + "-" + layer + ".json") for layer in LAYERS)]
            records.append({"biome": biome, "graph": graph, "layers": reports, "scenario": scenario,
                            "files": {path.name: hashlib.sha256(path.read_bytes()).hexdigest() for path in files}})
        (OUT / "index.json").write_text(json.dumps({"source_revision": os.environ["GITHUB_SHA"],
             "synthetic_ledger_sha256": receipt["manifest_sha256"], "records": records}, indent=2) + "\n")
    print("Two fresh synthetic biomes, six native graph/oracle reports, exact exports and conditional dynamics captured. No locations or live records exported.")


if __name__ == "__main__":
    main()
