# ARA 923 — Transporte Autônomo
.PHONY: build test demo rota serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara923 demo

rota: build
	./bin/ara923 rota

serve: build
	./bin/ara923 serve

grafico: build
	./bin/ara923 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test build
	./bin/ara923 grafico /tmp/ara923-grafico-check.svg
	diff assets/grafico.svg /tmp/ara923-grafico-check.svg
	./bin/ara923 demo > /dev/null

clean:
	cargo clean
