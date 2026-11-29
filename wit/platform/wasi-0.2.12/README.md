# WASI reactor platform

The six dependency files are copied unchanged from `wasmtime-wasi 51.0.0`, `src/p2/wit/deps`, which declares WASI 0.2.12. Upstream source is https://github.com/bytecodealliance/wasmtime/tree/v51.0.0/crates/wasi/src/p2/wit/deps.

These interfaces define the platform imports validated alongside each Crafyx business world. They grant no filesystem, network, environment or terminal access. The host supplies resources according to the entry capability policy. The validator accepts the standard WASI 0.2.12 interface versions in this snapshot and checks their types against this platform contract.
