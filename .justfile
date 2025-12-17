run:
    cargo run

lint:
    cargo clippy -- -D warnings
    cargo fmt --all

test:
    cargo test
