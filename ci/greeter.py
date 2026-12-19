# Websocket server for tests/early_message.rs: it sends one binary frame [0x51] right after the handshake,
# before the client writes anything, then keeps the connection open until the client goes away.
#
# Usage: python3 ci/greeter.py [port]  (default 3313)
import asyncio, base64, hashlib, sys

MAGIC = b"258EAFA5-E914-47DA-95CA-C5AB0DC85B11"

async def handle(reader, writer):
    # ci/server.bash connects without a handshake to see whether the server is up.
    try:
        request = await reader.readuntil(b"\r\n\r\n")
    except (asyncio.IncompleteReadError, ConnectionError):
        writer.close()
        return
    key = None
    for line in request.split(b"\r\n"):
        if line.lower().startswith(b"sec-websocket-key:"):
            key = line.split(b":", 1)[1].strip()
    if key is None:
        writer.close()
        return
    accept = base64.b64encode(hashlib.sha1(key + MAGIC).digest())
    response = (b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n"
                b"Sec-WebSocket-Accept: " + accept + b"\r\n\r\n")
    # The handshake response and the first frame in one write, so they arrive together.
    writer.write(response + bytes([0x82, 0x01, 0x51]))
    await writer.drain()
    try:
        while await reader.read(4096):
            pass
    except ConnectionError:
        pass
    writer.close()

async def main(port):
    server = await asyncio.start_server(handle, "127.0.0.1", port)
    print(f"greeter on 127.0.0.1:{port}", flush=True)
    async with server:
        await server.serve_forever()

asyncio.run(main(int(sys.argv[1]) if len(sys.argv) > 1 else 3313))
