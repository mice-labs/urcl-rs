.PHONY: build check

build:
	cargo build

# Target-specific: make exports this only to the check target's recipe (and its
# prerequisites), itself, so it needs no shell env syntax and works the same under
# the Windows runner's shell. The doc build checks links only in what rustdoc
# documents here, the public items (no --document-private-items).
check: export RUSTDOCFLAGS := -D warnings

check:
	cargo fmt --all --check
	cargo clippy --all-targets --all-features -- -D warnings
	cargo test --all-features
	cargo doc --workspace --all-features --no-deps
