.PHONY: build test bootstrap demo acceptance verify neg-controls research diagrams lint release clean

RUN_ID ?= first-demo
EVIDENCE ?= evidence/$(RUN_ID)
PORT ?= 8765

build:
	cargo build --workspace --release

test:
	cargo test --workspace

bootstrap:
	cargo run --release -p tl-cli -- bootstrap --out-dir data/ledger

demo:
	cargo run --release -p tl-cli -- demo --run-id $(RUN_ID) --out-dir $(EVIDENCE)

acceptance:
	cargo run --release -p tl-cli -- acceptance --out-dir evidence/acceptance

verify:
	cargo run --release -p tl-cli -- verify --bundle $(EVIDENCE) --out $(EVIDENCE)/verification_report.json

neg-controls:
	cargo run --release -p tl-cli -- neg-controls --bundle evidence/acceptance --out evidence/negative_controls.json

serve:
	cargo run --release -p tl-cli -- serve --ledger data/ledger --port $(PORT)

research:
	python3 research/campaign.py
	python3 research/figures.py
	python3 research/provenance_impact.py
	python3 research/build_notebooks.py --execute

diagrams:
	python3 scripts/render_diagrams.py

lint:
	python3 scripts/lint_docs.py
	cargo clippy --workspace --all-targets -- -D warnings

clean:
	cargo clean
	rm -rf evidence dist_pkg upload_assets
