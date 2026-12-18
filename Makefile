.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1735 demo
serve: build
	./bin/ara1735 serve
grafico: build
	./bin/ara1735 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1735 grafico /tmp/ara1735-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1735-grafico-check.svg
	./bin/ara1735 demo > /dev/null
	./bin/ara1735 score exemplo/game.json > /dev/null
clean:
	cargo clean
