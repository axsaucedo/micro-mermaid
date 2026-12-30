.DEFAULT_GOAL := help
.PHONY: help setup build run test test-all lint pictures clean install start serve tests

install: setup
start serve: run
tests: test

help: ## list the targets
	@grep -E '^[a-zA-Z_-]+:.*## ' $(MAKEFILE_LIST) | awk -F ':.*## ' '{printf "  %-10s %s\n", $$1, $$2}'

setup: ## look for the tools that the other targets need
	@for t in cargo python3; do command -v $$t || { echo "missing: $$t"; exit 1; }; done

build: ## build the crate and its example
	@cargo build --examples

run: ## a diagram as SVG on the output: FILE=examples/flowchart.mmd
	@cargo run --quiet --example svg < $(or $(FILE),examples/flowchart.mmd)

test: ## the rules of the layout, on the examples and on random and broken diagrams
	@cargo test

# Every test there is, and none is left out: the files of tests/, those in src/ and the examples in the documentation. `make
# pictures` judges nothing. None goes by the clock. It is red too if a test is marked as ignored.
JOBS ?= 4
# override: test-all writes over it, so nobody else says where it is.
override OUT := tmp/test-all.txt
test-all: setup ## all tests, to the end whatever one of them says, and how many there were: JOBS=4
	@mkdir -p $(dir $(OUT)) && cargo test --no-run
	@all=$$(cargo test --quiet --no-fail-fast -- --list 2>/dev/null | grep -c ': test$$'); \
	  cargo test --no-fail-fast -- --test-threads=$(JOBS) > $(OUT) 2>&1; code=$$?; cat $(OUT); \
	  awk -v all=$$all -v code=$$code '/^test result:/ { ok += $$4; red += $$6 } \
	    END { none = all - ok - red; printf "test-all: %d of %d tests passed, %d failed, %d did not run\n", ok, all, red, none; exit code ? code : (none != 0 || !all) }' $(OUT)

# Without cargo fmt --check: the code is laid out by hand, and rustfmt would change it in 209 places.
lint: ## clippy, the documentation and the Python of docs/, with warnings as errors
	@command -v ruff > /dev/null || { echo "missing: ruff, which reads the Python"; exit 1; }
	@ruff check --quiet --no-cache --select F,E9 docs
	@cargo clippy --quiet --all-targets -- -D warnings
	@RUSTDOCFLAGS="-D warnings" cargo doc --quiet --no-deps

pictures: ## draw the pictures of the README again, after a change of the look or the layout
	@for d in flowchart sequence state; do cargo run --quiet --example svg < examples/$$d.mmd > examples/$$d.svg || exit 1; done
	@python3 docs/film.py

clean: ## remove what was built
	@cargo clean
