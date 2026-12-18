.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1659 demo
grafico: build
	./bin/ara1659 grafico assets/grafico.svg
serve: build
	./bin/ara1659 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1659 grafico assets/.grafico-check.svg
	diff assets/grafico.svg assets/.grafico-check.svg
	rm -f assets/.grafico-check.svg
	./bin/ara1659 demo > /dev/null
	./bin/ara1659 analyze exemplo/input.json > /dev/null
clean:
	cargo clean
	rm -f assets/.grafico-check.svg
