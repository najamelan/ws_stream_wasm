#!/usr/bin/bash

# Only works on nightly, because of doc_cfg.

# fail fast
#
set -e

# print each command before it's executed
#
set -x

export RUSTDOCFLAGS="-D warnings"

cargo doc --all-features --no-deps

# Doc tests aren't run: they weren't working on wasm (not checked again since).
