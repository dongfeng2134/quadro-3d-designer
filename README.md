<div align="center">

<img src="public/favicon.svg" width="76" height="76" alt="QUADRO 3D Designer logo" />

# QUADRO 3D Designer

A browser-based 3D designer for [QUADRO](https://www.quadro.com/) climbing-frame builds — snap tubes and connectors onto a grid, add panels, slides, bridges and 45° corners, then read off a live parts list.

**English** · [简体中文 →](./README.zh-CN.md)

**[🌐 Live Demo → quadro.voka.cc](https://quadro.voka.cc)**

![QUADRO 3D Designer screenshot](public/screenshot.webp)

</div>

> 🇨🇳 **中文用户** → 点击 **[简体中文文档](./README.zh-CN.md)** 查看中文说明。

---

## Features

- **Grid-snapped 3D building** — click a connector to add a tube in any of 6 directions; connectors are placed automatically at every joint.
- **Tube lengths & colors** — 15 / 25 / 35 cm tubes in red, green, blue, yellow (or auto least-used color).
- **Rich parts** — flat/glass/net/climb/mirror/rainbow/trampoline **panels**, **slides**, sagging **bridges**, **curved (half-circle) tubes**, and **45° corners**.
- **Live parts list** — tubes grouped by length & color with subtotals, connectors grouped by way-count (6→1), 45° corners and panels. **Click any row to highlight** those parts in the 3D scene.
- **Multi-selection & group movement** — Shift/Ctrl-click or left-drag a selection box, then use the 3D transform arrows to move connected assemblies together. Touch devices get an explicit box-select mode. Movement snaps to a 10 cm grid; hold Alt for free 1 mm movement.
- **Undo / redo** — transform drags commit once on pointer release, and the editor keeps the last 50 design changes.
- **Import / Export** — read & write the QUADRO `.qdf` format, plus full-fidelity JSON export/import. Optional auto-save to a local file (Chromium browsers).
- **Bilingual UI** — English / 中文, auto-detected from the browser, switchable in one click.
- **Works on touch devices** — responsive layout for tablets and phones.

## Tech stack

The delivery target is a browser-only Rust/WASM application with no native desktop client:

- Rust with `eframe`/`egui`
- `wgpu 30` and a custom WGSL viewport
- `wasm-bindgen` and browser file APIs
- shared Rust domain code and a Rust file CLI

The original React 19 / TypeScript / Three.js implementation remains under `src/` and `scripts/` as the behavior and browser-UI migration oracle.

### Build the Rust browser package

```sh
cargo run --manifest-path rust/xtask/Cargo.toml -- build
python -m http.server 8000 --directory rust/quadro-web/dist --bind 127.0.0.1
```

Open `http://127.0.0.1:8000`. The package contains no Tauri shell, native window, installer, or product-local server.

### Rust CLI and migration checks

```sh
cargo run --manifest-path rust/quadro-cli/Cargo.toml -- inspect A0128.qdf --brief
rust-anything gate rust/quadro-core
export NODE_OPTIONS="--import=file:///<absolute-repo>/node_modules/tsx/dist/loader.mjs"
rust-anything gate rust/quadro-domain
pnpm test
cargo clippy --manifest-path rust/quadro-web/Cargo.toml --target wasm32-unknown-unknown --all-targets -- -D warnings
cargo test --manifest-path rust/quadro-web/Cargo.toml --lib
node scripts/ui/rust-operations.mjs http://127.0.0.1:8000
node scripts/ui/rust-interactions.mjs http://127.0.0.1:8000
node scripts/ui/rust-touch.mjs http://127.0.0.1:8000
node scripts/ui/rust-webgl.mjs http://127.0.0.1:8000
node scripts/ui/rust-browsers.mjs http://127.0.0.1:8000
node scripts/ui/ui-parity.mjs compare --url http://127.0.0.1:8000 --baseline tests/ui/baseline --out tests/ui/actual-rust
```

Install the Playwright engines once with
`pnpm exec playwright install chromium firefox webkit`.

The legacy Vite/Node toolchain remains for baseline capture and development preview.

## Getting started

Legacy reference frontend:

```bash
# install dependencies (pnpm recommended)
pnpm install        # or: npm install

# start the dev server
pnpm dev            # → http://localhost:5173

# type-check + production build
pnpm build          # outputs to dist/

# preview the production build
pnpm preview

# unit and browser interaction tests
pnpm test
pnpm exec playwright install chromium   # once per machine
pnpm test:e2e
```

## CLI and agent operations

In normal use, the user only describes the desired change in text and invokes `$quadro-designer`; the Agent runs the Rust CLI, creates the working copy, and verifies the resulting design. The user does not need to open a terminal or import files manually.

The Agent uses the repository Rust CLI:

```bash
cargo run --quiet --locked --manifest-path rust/quadro-cli/Cargo.toml -- --help
```

The CLI can inspect full-fidelity JSON or QDF input and move one or more connected assemblies:

```bash
cargo run --quiet --locked --manifest-path rust/quadro-cli/Cargo.toml -- inspect A0128.qdf --brief
cargo run --quiet --locked --manifest-path rust/quadro-cli/Cargo.toml -- move design.json \
  --ids "t_1,c_2" --by "10,0,0" --out work.json
```

`--by` is an `x,y,z` delta in centimeters. `move` always emits JSON so panels, slides, corners, and bridges are preserved. The file mutation commands are `inspect`, `move`, `add-tube`, `delete`, `delete-connectors`, and `apply`. The repository Skill is [`.agents/skills/quadro-designer/SKILL.md`](.agents/skills/quadro-designer/SKILL.md).

For later edits, write the same working file in place. Multiple move groups can be combined into one atomic write:

```bash
cargo run --quiet --locked --manifest-path rust/quadro-cli/Cargo.toml -- move work.json \
  --ids "t_1,c_2" --by "0,0,10" --in-place
cargo run --quiet --locked --manifest-path rust/quadro-cli/Cargo.toml -- apply work.json \
  --operations '[{"ids":["t_1","c_2"],"by":[0,0,10]},{"ids":["t_3"],"by":[10,0,0]}]' \
  --in-place
```

The static Rust browser package has no local preview service or detached process. The legacy Vite live-preview implementation remains available only as development/oracle tooling; it is not part of the delivered Rust product. The Rust CLI rejects `--preview`, and `preview --status` reports that no preview is running.

## Project structure

```
src/
  components/
    Scene.tsx        # 3D canvas, camera, grid, zoom
    Tube.tsx         # straight & curved tubes
    Connector.tsx    # joints + direction arrows to add tubes
    Corner.tsx       # 45° corner piece
    Panel.tsx        # panels (solid/glass/net/climb/mirror/rainbow/trampoline)
    Slide.tsx        # slide
    Bridge.tsx       # sagging plank bridge
    MoveControls.tsx # multi-selection transform controls
    MarqueeSelectionController.tsx # mouse/touch box selection
    TransformPreview.tsx # non-destructive drag previews
    LivePreviewBridge.tsx # read-only file preview client
    Toolbar.tsx      # left toolbar (color, length, edit, file)
    PartsList.tsx    # live parts list (click to highlight)
    FileSync.tsx     # File System Access auto-save
  store/designStore.tsx   # state (Context + useReducer)
  utils/
    types.ts         # types, geometry helpers
    qdfParser.ts     # .qdf import / export
    designOperations.ts # selection movement closure + translation
  i18n.tsx           # zh/en translations + language provider
scripts/
  quadro.ts          # legacy Oracle file CLI
  quadro-runner.mjs  # legacy cached Node entry
  previewPlugin.ts   # legacy Vite dev preview endpoint
  previewProcess.ts  # legacy dev preview lifecycle
rust/
  quadro-core/       # verified geometry, QDF and movement primitives
  quadro-domain/     # verified editor reducer and history
  quadro-engine/     # pure-Rust reducer shared by the browser
  quadro-web/        # egui + wgpu browser/WASM frontend
  quadro-cli/        # Rust CLI and Agent file interface
e2e/
  designer.spec.ts   # Playwright pointer, touch, camera, snap, and history tests
playwright.config.ts
```

## About the QDF format

`.qdf` is QUADRO's plain-text design format (`tube2{…}`, `connector3{…}`, `material3{…}`).
See [`A0128.qdf`](A0128.qdf) for a sample (a Climbing Pyramid). QDF export is standard-only,
so curved tubes, panels, slides and bridges are dropped — use **Export JSON** to keep everything.

## License

[MIT](LICENSE). QUADRO is a trademark of its respective owner; this is an unofficial,
community-built tool, not affiliated with the QUADRO brand.
