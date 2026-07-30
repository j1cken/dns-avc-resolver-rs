# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What this is

A minimal Axum HTTP service that resolves DNS AVC records (IANA type 258) for a domain and returns them as JSON, mimicking `dig +short -t AVC <domain>`. The container image is published to `quay.io/j1cken/dns-avc-resolver-rs`.

## Commands

```bash
# Build (debug)
cargo build

# Build (release / matches the Docker image)
cargo build --release

# Run locally (listens on :3000 by default)
cargo run

# Run with a custom port
PORT=8080 cargo run

# Run all tests
cargo test

# Run a single test by name
cargo test decode_single_string

# Lint
cargo clippy

# Check formatting
cargo fmt --check
```

Test the running service:

```bash
curl http://127.0.0.1:3000/resolve/mx1.vs-nfd.net
```

## Architecture

The service is four files:

| File | Role |
|------|------|
| `src/main.rs` | Wires up tracing, reads `PORT` env var, builds the Axum router, and starts the TCP listener. |
| `src/routes.rs` | Single handler `resolve_handler` for `GET /resolve/:domain`. Calls `resolve_avc` and serialises the result as `AvcResponse` JSON. |
| `src/dns.rs` | All DNS logic. `resolve_avc` validates the domain, builds a `TokioAsyncResolver` from the system's `/etc/resolv.conf`, queries type 258 (`Unknown(258)`), and decodes the TXT-style wire format via `decode_txt_rdata`. Unit tests live here. |
| `src/error.rs` | `AppError` enum (`InvalidDomain` → 400, `NotFound` → 404, `DnsError` → 502) with `IntoResponse` wired to JSON `{ "error": "..." }` bodies. |

### Key design details

- **AVC wire format**: AVC records share the TXT RDATA format (RFC 1035 §3.3.14) — one-byte length prefix followed by that many bytes, possibly repeated. `decode_txt_rdata` concatenates all segments, matching `dig +short` output.
- **hickory-resolver**: The library returns `ResolveError` for both NXDOMAIN and network failures. `resolve_avc` inspects the error string to distinguish `NotFound` from `DnsError`.
- **No connection pool**: A fresh `TokioAsyncResolver` is created per request (reads `/etc/resolv.conf` each time). This is fine for the current load profile but is the first thing to change if throughput matters.
- **Logging**: `RUST_LOG` controls log level (default `info`). Request and result counts are logged at `info`; no `debug`/`trace` spans are currently instrumented.

## Docker

The Dockerfile uses a two-stage build: `rust:alpine` + `musl-dev` to produce a statically linked binary, then copies it into `alpine:latest` running as a non-root `app` user. The CI workflow (`.github/workflows/docker-image.yml`) is `workflow_dispatch` only and pushes to `quay.io/j1cken/dns-avc-resolver-rs:latest`.
