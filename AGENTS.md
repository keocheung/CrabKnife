# AGENTS.md

## Project

This is a native desktop developer toolbox written in Rust using `gpui-kit` (`gpui` + `gpui-component`).

## Commands

- Format: `cargo fmt`
- Check: `cargo check`
- Test: `cargo test`
- Run locally: `cargo run`

## Guidelines

- Keep the UI English-only.
- Prefer `gpui-component` native widgets and theme tokens with a clean, minimalist borderless split-pane layout.
- Keep pure tool logic in `src/core/` and UI views in `src/views/`.
- Run `cargo fmt --check`, `cargo check`, and `cargo test` before finishing.
