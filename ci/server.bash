#!/usr/bin/bash

# Start the servers the tests connect to:
# - echo    on 127.0.0.1:3212, from the default branch of ws_stream_tungstenite
# - echo_tt on 127.0.0.1:3312, idem
# - ci/greeter.py on 127.0.0.1:3313, which sends a message right after the handshake

# fail fast
#
set -e

# print each command before it's executed
#
set -x

export RUSTFLAGS="-D warnings"

python3 -I ci/greeter.py 3313 &

# Clone outside of this crate, so .cargo/config.toml of this crate, which sets the wasm target, doesn't apply.
#
dir=$(mktemp -d)

git clone --depth 1 https://github.com/najamelan/ws_stream_tungstenite "$dir/ws_stream_tungstenite"
cd "$dir/ws_stream_tungstenite"

cargo build --release --features tokio_io --example echo --example echo_tt

cargo run --release --features tokio_io --example echo                       &
cargo run --release --features tokio_io --example echo_tt -- "127.0.0.1:3312" &

# Wait until all accept connections.
#
for port in 3212 3312 3313
do
	for _ in $(seq 1 60)
	do
		(echo > /dev/tcp/127.0.0.1/$port) 2> /dev/null && break
		sleep 1
	done

	(echo > /dev/tcp/127.0.0.1/$port) 2> /dev/null || { echo "server on port $port didn't start"; exit 1; }
done
