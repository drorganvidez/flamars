.PHONY: lint test run bench

lint:
	cargo fmt --all --check
	cargo clippy --workspace --all-targets -- -D warnings

test:
	cargo test --workspace

run:
	cargo run --release

bench:
	cargo bench
