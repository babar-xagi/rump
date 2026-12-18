#!/usr/bin/env bash
# Host-only checks. Device installation always stays separate.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo fmt --all --check
cargo tree --frozen --workspace
cargo clippy --frozen --workspace --all-targets -- -D warnings
cargo test --frozen --workspace
RUSTDOCFLAGS="-D warnings" cargo doc --frozen --workspace --lib --no-deps
for example in hello reading study-sessions urdu; do
    cargo run --quiet --frozen -p "$example" -- model
done
