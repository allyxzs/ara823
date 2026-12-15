# ARA 823 — Trilha Sonora
.PHONY: build test demo climas cues serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara823 demo

climas: build
	./bin/ara823 climas

cues: build
	./bin/ara823 cues

serve: build
	./bin/ara823 serve

grafico: build
	./bin/ara823 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara823 grafico /tmp/grafico-823.svg
	diff assets/grafico.svg /tmp/grafico-823.svg

clean:
	cargo clean
