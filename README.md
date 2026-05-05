# choir-hub

Standalone Rust WS hub binary + library for [choir](https://github.com/mercurai/choir) swarms.

> **Status:** scaffold — implementation in progress per [choir#937](https://github.com/mercurai/choir/issues/937) and [choir#918 Track B](https://github.com/mercurai/choir/issues/918).

## Why Rust

The hub is a self-contained WS message router — exactly the workload Rust + tokio + axum + tungstenite is designed for. Choir's TS hub (`src/hub/server.ts` upstream) is performant but limited to choir's runtime; the Rust port lets:

- **oxaide** (Rust/Tauri desktop app) embed the hub via `use choir_hub::Hub`
- **CC sessions** spawn it as a binary: `choir-hub serve --port 4022`
- **Both** speak the same wire protocol — locked as v1 in [choir#918 Track A](https://github.com/mercurai/choir/issues/918)

## Wire protocol

The hub speaks the documented v1 wire spec from choir. Authoritative source: [`docs/wire-spec/`](https://github.com/mercurai/choir/tree/main/docs/wire-spec) in choir's repo (forthcoming).

## Roadmap

- [ ] Cargo workspace setup
- [ ] WS server skeleton (axum + tungstenite)
- [ ] Envelope routing + auth (port from `src/hub/server.ts`)
- [ ] Origin-header check, ?token= query-param support (#424, #426)
- [ ] Permit-graph cycle detection (#427)
- [ ] Large-output spool for inbox messages (#428)
- [ ] hub.pid + hub.port + hub.token discovery files (#430, #629)
- [ ] CI (cargo test + clippy + cargo build --release)
- [ ] Publish binary to GitHub Releases per `cargo-dist` or similar
- [ ] Publish library crate to GitHub Packages (cargo registry)

## Design

See [choir #918 Track B](https://github.com/mercurai/choir/issues/918) for the full design rationale.

## Audit-finding bonus

The 5 hub-side audit findings filed against oxaide (#424, #426, #427, #428, #430) collapse if implemented correctly in this Rust port from day 1.
