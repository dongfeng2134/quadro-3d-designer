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
scripts/
  ui/              real-browser functional and visual regression suites
tests/ui/
  baseline/        fixed reference screenshots and expected state
  fixtures/        QDF and rich-design test fixtures
```

`quadro-core` and `quadro-domain` keep their recorded behavior in
`cases.jsonl`; `cargo test` executes those cases directly in Rust. The old
React/TypeScript/Three.js implementation is not present in this branch.

## Build

Prerequisites: Rust with `wasm32-unknown-unknown`, Node/pnpm, Python with
Pillow, and `wasm-bindgen-cli` 0.2.130.

```sh
pnpm install
cargo run --manifest-path rust/xtask/Cargo.toml -- build
python -m http.server 8000 --directory rust/quadro-web/dist --bind 127.0.0.1
```

Open `http://127.0.0.1:8000`. The final static package is
`rust/quadro-web/dist/`.

## Tests

```sh
pnpm test:rust
pnpm test:rust-ui
```

`pnpm test:rust` runs formatting, WASM clippy and every Rust unit/integration
test, including all 3,779 core and 258 domain recorded cases.

`pnpm test:rust-ui` builds the package, serves it locally and runs every
Playwright suite sequentially:

- visible canvas controls, files, creation/editing, parts list, mobile and DPR
- reducer integration and persisted/read-only behavior
- marquee, gizmo, snapping, camera and autosave
- touch, keyboard shortcuts, malformed imports, reload persistence and exports
- WebGL2 fallback, Chromium/Firefox/WebKit and six screenshot comparisons

Install browser engines once with:

```sh
pnpm exec playwright install chromium firefox webkit
```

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
