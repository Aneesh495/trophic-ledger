"""Verify native graph, layer metrics, scenarios, hashes and mobile."""
import hashlib
import json
import os
import sys
from urllib.request import urlopen
from playwright.sync_api import sync_playwright


def run(base):
    with urlopen(base + "data/index.json", timeout=30) as response:
        index = json.load(response)
    assert index["source_revision"] == os.environ["GITHUB_SHA"]
    with sync_playwright() as pw:
        browser = pw.chromium.launch()
        page = browser.new_page(viewport={"width":1280,"height":900}, accept_downloads=True)
        errors = []
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.goto(base, wait_until="networkidle")
        page.locator("#view").wait_for()
        for record in index["records"]:
            graph = record["graph"]
            page.select_option("#biome", record["biome"])
            assert page.locator("#graph circle[data-taxon]").count() == len(graph["nodes"])
            assert page.locator("#graph [data-edge]").count() == len(graph["edges"])
            for layer, native in record["layers"].items():
                page.select_option("#layer", layer)
                assert json.loads(page.locator("#oracle").inner_text()) == native["oracle"]
                assert page.locator("#metrics strong").nth(1).inner_text() == str(native["metrics"]["link_count"])
            for n in graph["nodes"][:3]:
                page.select_option("#taxon", str(n["index"]))
                assert page.locator("#taxon-name").inner_text() == n["accepted_name"]
                assert page.locator("#edges tr").count() == sum(e["consumer_idx"] == n["index"] or e["resource_idx"] == n["index"] for e in graph["edges"])
            assert page.locator("#scenarios tr").count() == len(record["scenario"]["outcomes"])
            for name, digest in record["files"].items():
                with page.expect_download() as info:
                    page.locator(f'a[download="{name}"]').click()
                with open(info.value.path(), "rb") as file:
                    assert hashlib.sha256(file.read()).hexdigest() == digest
        page.set_viewport_size({"width":375,"height":800})
        assert page.evaluate("document.documentElement.scrollWidth <= window.innerWidth"), page.evaluate("Array.from(document.querySelectorAll('body *')).filter(e=>e.getBoundingClientRect().right>innerWidth+1).map(e=>[e.tagName,e.id,e.className?.baseVal||e.className]).slice(0,20)")
        assert not errors, errors
        browser.close()
    print("Native synthetic graphs, separated evidence layers, numerical oracles, scenario outcomes, exports and mobile verified.")


if __name__ == "__main__":
    run(sys.argv[1])
