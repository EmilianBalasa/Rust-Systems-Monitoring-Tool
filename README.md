# Rust Systems Monitoring Tool

[![CI](https://github.com/EmilianBalasa/Rust-Systems-Monitoring-Tool/actions/workflows/ci.yml/badge.svg)](https://github.com/EmilianBalasa/Rust-Systems-Monitoring-Tool/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/Rust-2024%20Edition-DEA584?logo=rust&logoColor=white)
![Axum](https://img.shields.io/badge/Axum-0.8-2E8B57)
![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)

An asynchronous backend system monitoring API built in **Rust** with **Axum**, **Tokio**, and **`sysinfo`**. It exposes real-time host telemetry—CPU utilization (global and per-core), RAM usage, active processes, disk storage, and OS metadata—over both **REST JSON endpoints** and a **Server-Sent Events (SSE)** live stream.

---

## Architecture

- **Async HTTP & Routing (`axum` + `tokio`)**: Modular route groups under `src/routes/` (`/healthcheck`, `/metrics`, `/realtime`).
- **Telemetry Engine (`sysinfo`)**: Collects OS, CPU, memory, process, and disk metrics via `src/metrics.rs`, sampling across `MINIMUM_CPU_UPDATE_INTERVAL` for accurate CPU readings.
- **Live SSE Streaming (`tokio-stream`)**: `GET /realtime` refreshes system state every second and pushes JSON-serialized snapshots over a persistent SSE connection with keep-alive heartbeats.
- **Containerized & Tested**: Includes integration tests (`tests/api_tests.rs`), a multi-stage `Dockerfile`, and GitHub Actions CI (`rustfmt`, `clippy`, `cargo test`).

---

## Quick Start

### Run Locally with Cargo

```bash
# Default port is 8080 (override with PORT)
PORT=8080 cargo run --release
```

### Run with Docker

```bash
docker build -t rust-systems-monitor .
docker run --rm -p 8080:8080 rust-systems-monitor
```

### Run Tests & Lints

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

---

## API Endpoints

Base URL: `http://localhost:8080`

### 1. Health Check
```bash
curl http://localhost:8080/healthcheck
# -> OK
```

### 2. Real-Time Metrics Stream (Server-Sent Events)
Streams a refreshed JSON snapshot of all metrics every 1 second:
```bash
curl -N http://localhost:8080/realtime
```
```json
data: {"system":{...},"process":[...],"memory":{...},"cpu":{...},"disk":[...]}
```

### 3. On-Demand JSON Snapshots
- **Full summary:**
  ```bash
  curl http://localhost:8080/metrics
  ```
- **Filtered by category (`cpu`, `memory`, `process`, `disk`, `system`):**
  ```bash
  curl http://localhost:8080/metrics/cpu
  curl http://localhost:8080/metrics/memory
  curl http://localhost:8080/metrics/process
  curl http://localhost:8080/metrics/disk
  curl http://localhost:8080/metrics/system
  ```

---

## Tech Stack

- **[Rust](https://www.rust-lang.org/)** (2024 Edition)
- **[Axum](https://github.com/tokio-rs/axum)** & **[Tokio](https://tokio.rs/)**
- **[sysinfo](https://crates.io/crates/sysinfo)** & **[Serde](https://serde.rs/)**
- **[tokio-stream](https://crates.io/crates/tokio-stream)**

---

## License

Licensed under the [MIT License](LICENSE).
