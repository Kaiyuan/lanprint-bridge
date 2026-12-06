# lanPrint Bridge

Standalone cloud relay server for [lanPrint](https://github.com/Kaiyuan/lanPrint),
a cross-platform printer-sharing app. The bridge lets a lanPrint host behind NAT
and a client on another network find each other and exchange traffic without an
inbound port on the host.

Every relayed request and response is sealed end-to-end by the two lanPrint
desktop peers with ChaCha20-Poly1305 using a key derived from the host access
code. The bridge only routes opaque frames: it cannot read print jobs, scans,
printer access codes or session tokens. It still sees connection metadata, so
run it behind HTTPS.

- Desktop app, user guide and documentation site: [Kaiyuan/lanPrint](https://github.com/Kaiyuan/lanPrint)
- Server guide: [kaiyuan.github.io/lanPrint/bridge.html](https://kaiyuan.github.io/lanPrint/bridge.html)

## Quick start

### Docker

```bash
docker run -d --name lanprint-bridge \
  --restart unless-stopped \
  -p 52334:52334 \
  -e LANPRINT_BRIDGE_AUTH_CODE='replace-with-a-long-random-code' \
  -e LANPRINT_BRIDGE_PUBLIC_URL='https://bridge.example.com' \
  -v lanprint-data:/data \
  kaiyuan/lanprint-bridge:latest
```

The image is published for `linux/amd64` and `linux/arm64` on Docker Hub as
[kaiyuan/lanprint-bridge](https://hub.docker.com/r/kaiyuan/lanprint-bridge).
The `/data` volume stores share-code mappings so hosts keep the same code after
a restart.

### Docker Compose

```bash
git clone https://github.com/Kaiyuan/lanprint-bridge.git
cd lanprint-bridge/deploy

# .env (generate the code with: openssl rand -base64 24)
cat > .env <<'EOF'
LANPRINT_BRIDGE_AUTH_CODE=replace-with-a-long-random-code
LANPRINT_BRIDGE_PUBLIC_URL=https://bridge.example.com
EOF

docker compose up -d
docker compose logs -f
```

`deploy/docker-compose.caddy.yml` starts the bridge together with Caddy, which
obtains and renews the HTTPS certificate automatically.

Both Compose examples pin `network_mode: bridge`: some Docker hosts (NAS, LXC,
restricted firewalls) do not give user-defined networks outbound connectivity,
while Docker's built-in bridge network does. In the Caddy example both
containers share the bridge service's network namespace, so Caddy proxies to
`127.0.0.1:52334` and ports 80/443 are published from the bridge service.

### One-line install (Linux and macOS)

```bash
curl -fsSL https://raw.githubusercontent.com/Kaiyuan/lanprint-bridge/main/scripts/install-bridge.sh | sudo bash
```

The script downloads the latest release, generates a server access code,
installs a systemd unit (Linux) or launchd daemon (macOS) and starts the
service. The code is printed at the end and stored in
`/etc/lanprint-bridge/bridge.env` on Linux.

On Windows, download `lanprint-bridge_*_Windows_x86_64.zip` from the releases
page and run it via a scheduled task or NSSM. A Linux host behind Docker/Caddy
is recommended for production.

### Build from source

Requires Rust 1.95 or newer.

```bash
cargo build --release
./target/release/lanprint-bridge --help
```

## Configuration

The binary accepts `--addr`, `--auth-code`, `--data` and `--public-url`, and
reads the same values from the environment:

| Variable | Default | Description |
| --- | --- | --- |
| `LANPRINT_BRIDGE_ADDR` | `0.0.0.0:52334` | Listen address |
| `LANPRINT_BRIDGE_AUTH_CODE` | required | Server access code used by hosts |
| `LANPRINT_BRIDGE_DATA` | `data/hosts.json` | Persistent share-code database |
| `LANPRINT_BRIDGE_PUBLIC_URL` | empty | Public HTTPS URL returned to clients |
| `RUST_LOG` | `info` | Log level |

## HTTPS

The bridge speaks plain HTTP and is designed to run behind Caddy, Nginx or
Traefik. WebSocket upgrades must be forwarded. Then point hosts at the public
HTTPS URL.

```caddyfile
bridge.example.com {
    reverse_proxy 127.0.0.1:52334
}
```

Do not publish port 52334 directly on a public host.

## API

| Method | Path | Description |
| --- | --- | --- |
| GET | `/health` | Health and version |
| POST | `/api/v1/hosts/register` | Register a host (bearer server code) |
| POST | `/api/v1/hosts/heartbeat` | Update host presence (bearer host token) |
| POST | `/api/v1/clients/connect` | Exchange a share code for a session token |
| GET | `/ws/host` | Host relay WebSocket |
| GET | `/ws/client` | Client relay WebSocket |
| GET | `/api/v1/stats` | Host counts (bearer server code) |

Signalling and relay frames are JSON. Request and response bodies are chunked
into 256 KiB frames, sealed by the peers and base64 encoded inside the
WebSocket. The bridge keeps a bounded in-memory queue and drops stale sessions.

## Releases

The bridge is versioned independently from the desktop app. Its version lives in
`Cargo.toml` and is reported by `--version`, `/health` and the cloud handshake.

- Pushing to `main` only runs CI: formatting, tests, Clippy, a release build and
  a Docker smoke test. No image is pushed.
- Pushing a `v*` tag builds Linux, macOS and Windows binaries, publishes them as
  release assets and pushes the multi-arch `kaiyuan/lanprint-bridge` image to
  Docker Hub tagged with the `Cargo.toml` version and `latest`.

Repository secrets needed for publishing: `DOCKERHUB_USERNAME` and
`DOCKERHUB_TOKEN`.

## Security

- Use a long random `LANPRINT_BRIDGE_AUTH_CODE`; it is a bearer secret for host
  registration.
- Always serve the bridge over HTTPS/WSS. End-to-end encryption protects the
  payload; TLS protects connection metadata.
- Printer access codes are verified by the desktop host, never by the bridge.
- The bridge stores only device identity, share code and timestamps. Relayed
  jobs are not written to disk.

## License

[MIT](LICENSE)
