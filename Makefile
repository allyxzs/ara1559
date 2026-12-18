.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1559 demo
serve: build
	./bin/ara1559 serve
grafico: build
	./bin/ara1559 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1559 grafico /tmp/ara1559-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1559-grafico-check.svg
	./bin/ara1559 demo > /dev/null
	./bin/ara1559 checklist exemplo/obligations.json > /dev/null
clean:
	cargo clean
