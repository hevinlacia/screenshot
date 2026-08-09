set shell := ["bash", "-eu", "-o", "pipefail", "-c"]

help:
    cargo run -- --help

fmt:
    cargo fmt

fmt-check:
    cargo fmt --check

check:
    cargo fmt --check
    cargo check
    cargo test
    cargo clippy --all-targets --all-features -- -D warnings

lint:
    cargo clippy --all-targets --all-features

build:
    cargo build --release

capture-fullscreen:
    cargo run -- capture --mode fullscreen --output /tmp/pinshot-smoke.png

record-region:
    cargo run -- record --mode region

install-local:
    ./scripts/install-local.sh
