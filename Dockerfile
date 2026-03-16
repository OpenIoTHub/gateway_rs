FROM rust:1.85-bookworm AS builder

WORKDIR /usr/src/gateway-rs
COPY . .

RUN apt-get update && apt-get install -y protobuf-compiler && rm -rf /var/lib/apt/lists/*
RUN cargo build --release --no-default-features --features docker

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

COPY --from=builder /usr/src/gateway-rs/target/release/gateway-rs /usr/local/bin/gateway-rs

EXPOSE 34323 55443

ENTRYPOINT ["gateway-rs"]
