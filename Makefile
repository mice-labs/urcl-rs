.PHONY: build check

build:
	cargo build

# Make exports this to each recipe itself, so it needs no shell env syntax and
# works the same under the Windows runner's shell.
check: export RUSTDOCFLAGS := -D warnings

check:
	cargo fmt --all --check
	cargo clippy --all-targets --all-features -- -D warnings
	cargo test --all-features
	cargo doc --workspace --all-features --no-deps
