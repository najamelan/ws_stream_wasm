#!/usr/bin/bash

# fail fast
#
set -e

# print each command before it's executed
#
set -x

export RUSTFLAGS="-D warnings"

# .cargo/config.toml sets the target to wasm32-unknown-unknown.
#
cargo clippy --tests --examples --benches --all-features -- -D warnings
cargo clippy --tests --examples --benches --no-default-features -- -D warnings
