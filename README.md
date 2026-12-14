# gateway-rs

[简体中文](README.zh-CN.md)

Rust version of the [OpenIoTHub](https://github.com/OpenIoTHub) gateway. It is a complete rewrite of [gateway-go](https://github.com/OpenIoTHub/gateway-go) and stays wire-compatible with the Go version.

[![crates.io](https://img.shields.io/crates/v/gateway-rs.svg)](https://crates.io/crates/gateway-rs)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

---

## Features

- Log in to the OpenIoTHub server with a JWT token
- On first run, obtain a token automatically and show a QR code so a phone can scan it to bind
- Multi-protocol port forwarding: TCP / TLS / UDP / WebSocket / WSS / SSH / serial
- TUN/TAP virtual network interfaces (cross-platform)
- mDNS service discovery and gateway registration
- TCP port scanning
- Multicast UDP listen and forward
- System status collection (CPU, memory, disk, network)
- IPv6 P2P direct connection
- HTTP admin UI and QR code display
- gRPC admin service (login-status query / token login / reflection)
- Docker container discovery
- yamux multiplexing (wire-compatible with the Go version)

---

## Requirements

- **Rust** >= 1.75（2021 edition）
- **protoc** (Protocol Buffers compiler, required at build time)
- TUN/TAP requires administrator/root privileges

---

## Quick start

### Install from crates.io

```bash
cargo install gateway-rs
gateway-rs
```

### Build from source

```bash
cd gateway_rs
cargo build --release
```

The build output is at `target/release/gateway-rs`.

### Run

```bash
# default start (use the config file; the first run creates it and logs in automatically)
./target/release/gateway-rs

# log in with a token
./target/release/gateway-rs -t <your-gateway-token>

# set the config file path
./target/release/gateway-rs -c /path/to/gateway-go.yaml

# initialize the config file (do not start the service)
./target/release/gateway-rs init

# initialize at a given path
./target/release/gateway-rs init -c /etc/gateway-go/gateway-go.yaml

# check that the command runs
./target/release/gateway-rs test
```

After startup the gateway prints the OpenIoTHub logo and version in the terminal. If no token is saved, it requests one from the cloud and shows a QR code. Scan it with the [OpenIoTHub app](https://www.iothub.cloud) to bind.

---

## Command-line arguments

```
Usage: gateway-rs [OPTIONS] [COMMAND]

OpenIoTHub Gateway - Rust implementation

Commands:
  init  Initialize config file
  test  Test command

Options:
  -c, --config <CONFIG>  Config file path [env: GatewayConfigFilePath]
  -t, --token <TOKEN>    Login server by gateway token [env: GatewayLoginToken]
  -h, --help             Print help
  -V, --version          Print version
```

---

## Config file

The default config file is named `gateway-go.yaml` (the same format as the Go version) and is created on first run.

```yaml
gatewayuuid: "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx"
logconfig:
  enablestdout: true
  logfilepath: ""
http_service_port: 34323
loginwithtokenmap: {}
```

### Config fields

| Field | Type | Default | Description |
|------|------|--------|------|
| `gatewayuuid` | string | auto-generated | gateway UUID; regenerated when shorter than 35 characters |
| `logconfig.enablestdout` | bool | `true` | whether to write logs to the terminal |
| `logconfig.logfilepath` | string | `""` | log file path; empty means do not write a file |
| `http_service_port` | number | `34323` | HTTP admin UI port |
| `loginwithtokenmap` | map | `{}` | token map of servers already logged in (RunId -> JWT token) |

### Config file path lookup order

1. `-c` / `--config` command-line arguments
2. `GatewayConfigFilePath` environment variable
3. `$SNAP_USER_DATA/gateway-go.yaml` (Snap environment)
4. `./gateway-go.yaml` (current directory)

---

## Environment variables

| Name | Description |
|--------|------|
| `GatewayLoginToken` | set the login token directly (takes priority over the config file) |
| `GatewayConfigFilePath` | config file path |
| `SNAP_USER_DATA` | Snap application data directory (the config file path is appended) |
| `RUST_LOG` | log level, for example `info`, `debug`, `gateway_rs=debug` |

Example:

```bash
# start via an environment variable
GatewayLoginToken=eyJhbGci... ./target/release/gateway-rs

# set the config file
GatewayConfigFilePath=/etc/gateway-go/gateway-go.yaml ./target/release/gateway-rs

# turn on debug logs
RUST_LOG=debug ./target/release/gateway-rs
```

---

## Docker

### Build the image

```bash
docker build -t gateway-rs .
```

### Run a container

```bash
# basic run (automatic login)
docker run -d \
  --name gateway-rs \
  -p 34323:34323 \
  -p 55443:55443 \
  gateway-rs

# log in with a token
docker run -d \
  --name gateway-rs \
  -e GatewayLoginToken=eyJhbGci... \
  -p 34323:34323 \
  -p 55443:55443 \
  gateway-rs

# mount the config file so it persists
docker run -d \
  --name gateway-rs \
  -p 34323:34323 \
  -p 55443:55443 \
  -v /path/to/gateway-go.yaml:/root/gateway-go.yaml \
  gateway-rs -c /root/gateway-go.yaml

# enable Docker container discovery (docker.sock must be mounted)
docker run -d \
  --name gateway-rs \
  -p 34323:34323 \
  -p 55443:55443 \
  -v /var/run/docker.sock:/var/run/docker.sock \
  gateway-rs
```

### Ports

| Port | Protocol | Description |
|------|------|------|
| `34323` | HTTP | admin UI and QR code display |
| `55443` | gRPC | gateway admin service (login-status query / token login) |

---

## systemd

Copy the binary onto the system path and install the service file:

```bash
# install the binary
sudo cp target/release/gateway-rs /usr/local/bin/

# create the config directory and initialize
sudo mkdir -p /etc/gateway-go
sudo gateway-rs init -c /etc/gateway-go/gateway-go.yaml

# install the systemd service
sudo cp systemd/gateway-rs.service /etc/systemd/system/

# start and enable at boot
sudo systemctl daemon-reload
sudo systemctl enable --now gateway-rs

# check the running status
sudo systemctl status gateway-rs

# view logs
sudo journalctl -u gateway-rs -f
```

To log in with a token, add the environment variable to the service file:

```ini
[Service]
Environment="GatewayLoginToken=eyJhbGci..."
```

---

## Feature flags

| Feature | Default | Description | Crate |
|---------|------|------|-----------|
| `docker` | yes | Docker container discovery | `bollard` |
| `ssh` | yes | SSH PTY forwarding | `russh` |
| `tuntap` | yes | TUN/TAP virtual network interface | `tun-rs` |
| `serial` | no | serial forwarding | `tokio-serial` |

```bash
# build every feature
cargo build --release --all-features

# core only (no Docker / SSH / TUN)
cargo build --release --no-default-features

# enable a subset
cargo build --release --no-default-features --features "docker,ssh"

# enable serial support
cargo build --release --features serial
```

---

## Service APIs

### HTTP

| Path | Method | Description |
|------|------|------|
| `/` | GET | admin home (shows login status and the QR code link) |
| `/DisplayQrHandler` | GET | returns a QR code image (PNG) for binding the gateway from a phone |

Open `http://<gateway-ip>:34323/` in a browser to see gateway status.

### gRPC

The service is defined in `proto/gateway.proto`:

| Method | Description |
|------|------|
| `CheckGatewayLoginStatus` | query gateway login status |
| `LoginServerByToken` | log in to the server with a token |

gRPC reflection is supported, so tools such as grpcurl can explore the API directly:

```bash
# list available services
grpcurl -plaintext localhost:55443 list

# query login status
grpcurl -plaintext localhost:55443 pb.GatewayLoginManager/CheckGatewayLoginStatus

# log in with a token
grpcurl -plaintext -d '{"value":"eyJhbGci..."}' \
  localhost:55443 pb.GatewayLoginManager/LoginServerByToken
```

---

## Protocol compatibility

The Rust version and the Go version use the same on-the-wire protocol and can replace each other in deployment:

| Layer | Description |
|--------|------|
| **yamux** | stream multiplexing, wire-compatible with `libp2p/go-yamux` |
| **msgio** | message frame format: 4-byte big-endian length prefix + payload |
| **Message format** | two frames: `[len][type_string]` + `[len][json_body]` |
| **Type id** | Go reflection type string, for example `models.ConnectTCP` |
| **Config file** | uses the same `gateway-go.yaml` format, so you can switch without changes |

---

## Use as a library

gateway-rs can be embedded in other Rust projects as a library:

```toml
# Cargo.toml
[dependencies]
gateway-rs = "0.1"
tokio = { version = "1", features = ["full"] }
```

```rust
use gateway_rs::services::gateway_manager::get_gateway_manager;

#[tokio::main]
async fn main() {
    // add a server
    get_gateway_manager()
        .add_server("your-jwt-token")
        .await
        .unwrap();

    // start background services (HTTP, gRPC, IPv6 tasks)
    gateway_rs::run().await;
}
```

---

## Project layout

```
gateway_rs/
├── Cargo.toml                  # package manifest and dependencies
├── build.rs                    # proto compile + git info injection
├── Dockerfile                  # multi-stage Docker build
├── README.md
├── proto/                      # gRPC proto files
│   ├── gateway.proto
│   └── public_api.proto
├── systemd/                    # systemd service file
│   └── gateway-rs.service
├── docs/                       # detailed docs
│   ├── unimplemented-features.md   # unimplemented features
│   ├── optimization-suggestions.md # optimization suggestions
│   └── go-rs-comparison.md         # Go/Rust feature comparison
└── src/
    ├── main.rs                 # CLI entry
    ├── lib.rs                  # library entry
    ├── config.rs               # config (read/write + global state)
    ├── models.rs               # protocol messages
    ├── protocol.rs             # message frame codec
    ├── io_util.rs              # bidirectional stream copy
    ├── chans.rs                # async channels (IPv6 tasks)
    ├── info.rs                 # version and build info
    ├── register.rs             # local service registration
    ├── tasks.rs                # background tasks (IPv6 P2P)
    ├── services/               # business layer
    │   ├── gateway_manager.rs  # multi-session management
    │   ├── server_session.rs   # single session (heartbeat and reconnect)
    │   ├── startup.rs          # startup
    │   ├── autosetup.rs        # automatic login
    │   └── http_handler.rs     # HTTP page and QR code
    ├── netservice/             # network service layer
    │   ├── handle.rs           # message dispatch
    │   ├── login.rs            # server login
    │   ├── conn.rs             # connection forwarding (TCP/UDP/WS/SSH/serial)
    │   └── service.rs          # service handling (mDNS/scan/system status/TUN)
    ├── client/                 # client services
    │   ├── http_server.rs      # HTTP server (Axum)
    │   ├── grpc_server.rs      # gRPC server (Tonic + Reflection)
    │   └── mdns_register.rs    # mDNS gateway registration
    └── utils/                  # utilities
        ├── qr.rs               # QR code generation
        └── docker.rs           # Docker container discovery
```

Feature comparison and optimization notes are in the [docs/](docs/) directory.

---

## Migrate from the Go version

If you are using `gateway-go`, moving to the Rust version is straightforward:

1. Build or install `gateway-rs`
2. Keep using the existing `gateway-go.yaml` config file
3. Start with the same arguments: `gateway-rs -c /path/to/gateway-go.yaml`

The two versions use the same config format and wire protocol, so you can switch between them.

---

## License

MIT
