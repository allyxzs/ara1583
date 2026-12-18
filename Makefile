.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo:
	./bin/ara1583 demo
grafico:
	./bin/ara1583 grafico assets/grafico.svg
serve:
	./bin/ara1583 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara1583 grafico /tmp/ara1583-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1583-grafico-check.svg
	./bin/ara1583 demo > /dev/null
	./bin/ara1583 plan exemplo/incidents.json > /dev/null
clean:
	rm -rf target __pycache__ node_modules dist bin/.ara1583-bin
	find . -name __pycache__ -type d -prune -exec rm -rf {} + 2>/dev/null || true
