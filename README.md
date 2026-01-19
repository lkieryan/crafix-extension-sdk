# Crafix Extension SDK

This repository contains the **public contract** for building Crafix extensions:

- **WIT interfaces** (Component Model) that define the guest ↔ host boundary
- **Manifest schema** (`extension.toml`) and related specification docs
- **Language SDKs** (Rust first), generated/built from the same WIT source of truth

This repo intentionally does **not** include the player/runtime implementation, nor any real
third-party provider logic. It is meant to be safe to open-source.

## Layout

- `wit/` — Source of truth. Versioned WIT snapshots (e.g. `wit/v0.1.0/`).
- `schema/` — `extension.toml` schema + examples.
- `crates/` — Rust crates (`spec` and `sdk-rs`).
- `packages/` — Reserved entrypoints for JS/Python/C++ SDKs (placeholders for now).
- `examples/` — Minimal examples/templates (no official providers).

## License

Apache-2.0. See `LICENSE`.
