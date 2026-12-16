.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo:
	./bin/ara217 demo
grafico:
	./bin/ara217 grafico assets/grafico.svg
serve:
	./bin/ara217 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara217 grafico /tmp/ara217-grafico-check.svg
	diff assets/grafico.svg /tmp/ara217-grafico-check.svg
	./bin/ara217 demo > /dev/null
	./bin/ara217 analisar exemplo/grupo-exemplo.json > /dev/null
clean:
	cargo clean
