# AGENTS.md

Shared Svelte UI and Tauri runtime for Winox Tree (the mftree desktop app) and Winox Cleaner (the uninst desktop app).

## Development

- Use Windows x64 with WebView2, stable Rust with the MSVC toolchain, the Windows SDK, and Node.js 22.12+ on the 22.x line or Node.js 24+.
- Install JavaScript dependencies from the repository root with `npm ci`.
- Start Cleaner with `npm run dev:uninst` (port 1420) and Tree with `npm run dev:mftree` (port 1421).
- Use `npm run ui:build` for both frontends and `cargo check --manifest-path src-tauri/Cargo.toml` for the Tauri workspace.
- Build portable executables with `npm run build:uninst` or `npm run build:mftree`. For offline testing, place the matching CLI executable beside the app executable.

## Code layout

- `src-tauri/apps/` contains the separate desktop entry points and window configuration.
- `src-tauri/src/` handles Tauri commands and Windows integration. `src/` contains the shared Rust runtime and CLI integration.
- `ui/` is the shared Svelte package. Keep screen state and actions in `ui/viewmodels/`, rendering in `ui/views/`, and reusable widgets in `ui/shared/`.
- Add or update both English and Russian strings in `ui/i18n.svelte.js` when changing user-facing text.

## Releases and commits

- The reusable portable release workflow is `.github/workflows/portable-release.yml`. Releases are published in the corresponding utility repository.
- Write commit subjects in English using Conventional Commits. Use a single subject line.
