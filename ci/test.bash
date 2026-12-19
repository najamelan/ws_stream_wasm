#!/usr/bin/bash

# Needs the echo servers from ci/server.bash.

# fail fast
#
set -e

# print each command before it's executed
#
set -x

export RUSTFLAGS="-D warnings"

# --no-default-features turns off not_ci, which has a test that needs a TLS server with a certificate the browser
# accepts.
#
wasm-pack test --firefox --headless -- --no-default-features
wasm-pack test --firefox --headless -- --no-default-features --features tokio_io
wasm-pack test --chrome  --headless -- --no-default-features --features tokio_io
wasm-pack test --firefox --headless -- --no-default-features --features tokio_io --release
wasm-pack test --chrome  --headless -- --no-default-features --features tokio_io --release
