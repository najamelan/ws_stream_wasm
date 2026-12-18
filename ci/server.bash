#!/usr/bin/bash

# Start the echo servers the tests connect to, from the default branch of ws_stream_tungstenite:
# - echo    on 127.0.0.1:3212
# - echo_tt on 127.0.0.1:3312

# fail fast
#
set -e

# print each command before it's executed
#
set -x

export RUSTFLAGS="-D warnings"

# Clone outside of this crate, so .cargo/config.toml of this crate, which sets the wasm target, doesn't apply.
#
dir=$(mktemp -d)

git clone --depth 1 https://github.com/najamelan/ws_stream_tungstenite "$dir/ws_stream_tungstenite"
cd "$dir/ws_stream_tungstenite"

cargo build --release --example echo --example echo_tt

cargo run --release --example echo                       &
cargo run --release --example echo_tt -- "127.0.0.1:3312" &

# Wait until both accept connections.
#
for port in 3212 3312
do
	for _ in $(seq 1 60)
	do
		(echo > /dev/tcp/127.0.0.1/$port) 2> /dev/null && break
		sleep 1
	done

	(echo > /dev/tcp/127.0.0.1/$port) 2> /dev/null || { echo "echo server on port $port didn't start"; exit 1; }
done
