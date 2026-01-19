# `extension-sdk`

Developer-facing SDK for writing extensions.

## Status

Currently supported by the Crafix player/runtime:
- Storage provider (store-like sources)
- Audio provider (music sources)

Planned (reserved in WIT/spec, but not yet wired end-to-end in the runtime):
- Lyrics provider
- Playback hook
- AI service

Intended responsibilities:
- Provide ergonomic Rust traits/types around `extension-core` (spec + DTOs).
- Provide stable entrypoints for:
  - Component extensions: `register_audio_provider_extension!`, `register_storage_provider_extension!`
  - Core/legacy WASM ABI: `register_extension!`, `register_extension_json!` (under `extension_sdk::abi`)
- Provide helper APIs for common extension workflows under `extension_sdk::runtime`:
  - logging
  - settings + secrets
  - HTTP client wrappers (respecting host policy)
  - process execution (where allowed)

Non-responsibilities:
- No installation/update logic.
- No sandbox enforcement.

Note:
- This crate is intended to be open-sourced separately from the closed-source host.
