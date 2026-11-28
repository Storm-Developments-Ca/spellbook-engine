# Every cargo call goes through CARGO, `--locked` wherever cargo reads the
# lock: a drifted Cargo.lock reds instead of being rewritten in the job.
CARGO ?= cargo

.PHONY: gates fmt clippy test doc audit package python

# What CI runs, one target per step, in the order they red.
gates: fmt clippy test doc audit package

fmt: ## Formatting, read-only: a hunk is a red, never a rewrite
	$(CARGO) fmt --check

clippy: ## Every target, every warning an error
	$(CARGO) clippy --locked --all-targets -- -D warnings

test: ## Unit tests, integration tests and the README's examples
	$(CARGO) test --locked

doc: ## The docs build, every warning an error
	RUSTDOCFLAGS="-D warnings" $(CARGO) doc --locked --no-deps

audit: ## Advisories against Cargo.lock
	$(CARGO) audit --deny warnings

package: ## The crate packs and builds from its own tarball
	$(CARGO) package --locked --allow-dirty

# The Python glue (python/). Not in `gates`: the CI image carries no Python.
python: ## Lint the glue, build it into python/.venv and run its tests
	cd python && $(CARGO) fmt --check && $(CARGO) clippy --locked -- -D warnings
	cd python && uv venv -q --allow-existing .venv && uv pip install -q -p .venv/bin/python maturin pytest
	cd python && .venv/bin/maturin develop -q && .venv/bin/pytest -q tests
