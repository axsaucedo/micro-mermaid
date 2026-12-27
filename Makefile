.DEFAULT_GOAL := help
.PHONY: help setup build run test lint pictures clean install start serve tests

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

lint: ## clippy and the documentation, with warnings as errors
	@cargo clippy --quiet --all-targets -- -D warnings
	@RUSTDOCFLAGS="-D warnings" cargo doc --quiet --no-deps

pictures: ## draw the pictures of the README again, after a change of the look or the layout
	@for d in flowchart sequence state; do cargo run --quiet --example svg < examples/$$d.mmd > examples/$$d.svg || exit 1; done
	@python3 docs/film.py

clean: ## remove what was built
	@cargo clean
