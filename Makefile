.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1155 demo
serve: build
	./bin/ara1155 serve
grafico: build
	./bin/ara1155 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1155 grafico /tmp/ara1155-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1155-grafico-check.svg
	./bin/ara1155 demo > /dev/null
	./bin/ara1155 plan exemplo/rotina.json > /dev/null
clean:
	cargo clean
