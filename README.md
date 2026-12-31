# QUADRO 3D Designer

[简体中文](./README.zh-CN.md)

A browser-only QUADRO climbing-frame designer implemented in Rust/WASM.
The UI and the 3D viewport are Rust code; the static package has no React,
Three.js, Vite, Tauri, native window, installer or product-local server.

## Features

- Grid-based tube and connector editing with undo/redo and 10 cm snapping
- Multi-selection, marquee selection, touch selection and world-axis group movement
- Curved tubes, 45° corners, panels, slides, sagging bridges and part summaries
- Full-fidelity JSON import/export and QUADRO QDF import/export
- Browser file APIs, local persistence, bilingual UI and responsive layouts
- Pure-Rust headless CLI and Agent skill for design-file operations

## Architecture

```text
rust/
  quadro-core/     geometry, QDF, selection and snapping
  quadro-domain/   reducer, history and object/lifecycle semantics
  quadro-engine/   shared domain facade for browser and tools
  quadro-web/      egui UI, custom wgpu/WGSL viewport and WASM entry
  quadro-cli/      inspect, move, add, delete and atomic apply commands
  xtask/           deterministic static browser package builder
  quadro-ui-tests/ pure-Rust browser automation, assertions and image diff
tests/ui/
  baseline/        fixed reference screenshots and expected state
  fixtures/        QDF and rich-design test fixtures
```

`quadro-core` and `quadro-domain` keep their recorded behavior in
`cases.jsonl`; `cargo test` executes those cases directly in Rust. The old
React/TypeScript/Three.js implementation is not present in this branch.
All Rust packages belong to the `rust/Cargo.toml` workspace, whose
`workspace.package.version` is the only application-version source.

## Build

Prerequisites: Rust 1.98 or newer with `wasm32-unknown-unknown`,
`wasm-bindgen-cli` 0.2.130, and browser binaries for the UI regression. No
Node.js, pnpm, JavaScript test runner or Python installation is used.

```sh
cargo run --manifest-path rust/xtask/Cargo.toml -- build
cargo run --manifest-path rust/quadro-ui-tests/Cargo.toml -- serve
```

Open the URL printed by the Rust static server. The final static package is
`rust/quadro-web/dist/`.

## Tests

```sh
cargo run --manifest-path rust/xtask/Cargo.toml -- test
```

The `test` command runs formatting, native and WASM clippy, every Rust
unit/integration test (including all 3,779 core and 258 domain recorded
cases), builds the static package, starts a Rust HTTP server and runs every
browser suite:

- visible canvas controls, files, creation/editing, parts list, mobile and DPR
- reducer integration and persisted/read-only behavior
- marquee, gizmo, snapping, camera and autosave
- touch, keyboard shortcuts, malformed imports, reload persistence and exports
- WebGL2 fallback, Chromium/Firefox/WebKit and six screenshot comparisons

The browser regression uses `ferridriver` directly from Rust. If browser
binaries are not already present, install them with the Rust ferridriver CLI:

```sh
cargo install ferridriver-cli
ferridriver install chromium firefox webkit
```

## CI and releases

Every branch push and pull request runs formatting, native and WASM Clippy,
locked-dependency auditing, unit/integration tests on Linux, Windows and
macOS, and the complete Chromium/Firefox/WebKit regression on Linux.

Pushing a tag in the form `v<package-version>` first runs the same full gate,
then builds the platform-independent browser package and CLI binaries for:

- Linux x86_64 and ARM64;
- Windows x86_64;
- macOS x86_64 and Apple Silicon.

The workflow publishes one platform-independent
`quadro-web-v<version>.tar.gz`, the platform-specific CLI archives and
`SHA256SUMS.txt` as GitHub Release assets. The release tag must match the
single workspace version in `rust/Cargo.toml`.

## CLI

```sh
cargo run --manifest-path rust/quadro-cli/Cargo.toml -- inspect \
  tests/ui/fixtures/a0128.qdf --brief
cargo run --manifest-path rust/quadro-cli/Cargo.toml -- move design.json \
  --ids "t_1,c_2" --by "10,0,0" --out work.json
```

The file CLI supports `inspect`, `move`, `add-tube`, `delete`,
`delete-connectors` and atomic `apply`. See
[`.agents/skills/quadro-designer/SKILL.md`](.agents/skills/quadro-designer/SKILL.md).

## Known verification boundary

Desktop Chromium, Firefox and WebKit are automated. iOS Safari and physical
Android GPU behavior still require real-device QA. See
[`rust/KNOWN_ISSUES.md`](rust/KNOWN_ISSUES.md).
