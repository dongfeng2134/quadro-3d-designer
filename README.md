# QUADRO 3D Designer

[简体中文](./README.zh-CN.md)

# 1. Overview

QUADRO 3D Designer is a browser-based editor for QUADRO climbing-frame
designs. It supports building and editing frame geometry, managing connected
assemblies, producing a parts list, and importing or exporting design files.

The editor is implemented in Rust. The browser application is compiled to
WebAssembly and delivered as a platform-independent static package. A separate
Rust CLI provides deterministic file operations for scripts and agents. The
browser application does not require an application server, database, account,
or native desktop wrapper.

# 2. Features

## 2.1 Frame design

- Create straight tubes and connectors on a three-dimensional grid.
- Add curved tubes, 45-degree corners, panels, slides, and hanging bridges.
- Choose tube colors, tube lengths, and panel material styles.
- Snap placement and group movement to a 10 cm grid.
- Edit or remove objects while preserving the connected assembly and its
  references.

## 2.2 Selection and movement

- Select one object, select several objects with keyboard modifiers, or drag a
  marquee over a region.
- Select and drag on touch layouts, including additive box selection.
- Highlight the current selection in the viewport and the parts list.
- Move selected assemblies with the X, Y, and Z gizmo handles.
- Use free movement when snapping is disabled.
- Undo and redo edits through keyboard shortcuts and toolbar controls.

## 2.3 View and interface

- Orbit, pan, and zoom the 3D camera.
- Display tube, panel, slide, corner, bridge, grid, and connector geometry in
  the viewport.
- Show connector direction arrows with hover and selection feedback.
- Provide matching desktop and mobile layouts, including touch-sized controls.
- Switch between Chinese and English.
- Expose keyboard access and an accessibility mirror for canvas-rendered
  controls.

## 2.4 Parts list

- Summarize tubes by length, color, quantity, and object IDs.
- Group connectors by connector type and available directions.
- List panels by size, material, and quantity.
- Keep the list synchronized with selection and edits.

## 2.5 Files and persistence

- Import and export Design JSON without dropping supported object fields.
- Import and export QUADRO QDF data, with explicit handling for object families
  that QDF cannot represent.
- Open files through the browser file picker and download files through normal
  browser downloads.
- Restore the current design through browser local storage.
- Open a read-only preview without overwriting stored design data.

## 2.6 Automation

- Inspect, move, add, delete, and batch-edit designs with the `quadro` CLI.
- Read Design JSON and QUADRO QDF input; write validated Design JSON.
- Use the bundled Agent skill in
  [`.agents/skills/quadro-designer/SKILL.md`](./.agents/skills/quadro-designer/SKILL.md).

# 3. Overall Architecture

## 3.1 Layered design

```mermaid
flowchart TD
    Browser["Browser UI: DOM, pointers, touch, keyboard"] --> Web["quadro-web<br/>egui UI + browser APIs"]
    Web --> Engine["quadro-engine<br/>domain facade"]
    Engine --> Domain["quadro-domain<br/>actions, reducer, history"]
    Domain --> Core["quadro-core<br/>geometry, selection, snapping, QDF"]
    Web --> Core
    Web --> Viewport["wgpu + WGSL 3D viewport"]
    CLI["quadro-cli<br/>file operations"] --> Core
    UITests["quadro-ui-tests<br/>browser regression"] --> Dist["Static WASM package"]
    Xtask["xtask<br/>package builder"] --> Dist
```

The dependency direction is intentional:

- `quadro-core` contains pure geometry, selection, snapping, and file-format
  logic. It has no renderer or UI dependency, compiles for native Rust and
  WebAssembly, and is shared by the browser and CLI.
- `quadro-domain` owns editor state transitions, object lifecycle rules, and
  undo/redo history. It consumes `quadro-core` and contains no UI or platform
  I/O.
- `quadro-engine` provides the compact domain facade used by the browser
  frontend.
- `quadro-web` owns the browser boundary: egui controls, browser files and
  storage, responsive layout, and the custom GPU viewport.
- `quadro-cli` is independent of the browser runtime. It applies geometry and
  selection operations directly to Design JSON files.

This separation keeps geometry and state behavior reusable and testable in
native Rust, while confining WebAssembly, browser APIs, and GPU integration to
the frontend crate.

## 3.2 Browser runtime

The HTML shell loads the Rust WebAssembly module and provides a canvas. The
editor chrome and responsive layout use `eframe`/`egui`. The central 3D view is
implemented with a custom `wgpu` render pipeline and WGSL shader; it uses
WebGPU when available and falls back to WebGL2.

User input is converted into editor actions. The domain reducer validates and
applies each action, records history, and produces the next design state.
Geometry and scene builders derive renderable meshes from that state. The
browser layer handles import, export, downloads, the file picker, and
local-storage autosave.

The delivered application is a static directory with no product backend.
Tests start a temporary static HTTP server only to load the WebAssembly module.

## 3.3 CLI and Agent interface

The CLI is a native Rust executable that shares the core geometry and file
logic but does not start the UI or a server. Commands accept a file, resolve
stable object IDs, apply an operation, and write Design JSON to stdout or to
the selected output path.

The Agent skill describes the safe edit workflow: inspect stable IDs first,
write a working copy by default, validate commands, and preserve object fields
supported by Design JSON.

## 3.4 Build and verification

All Rust crates belong to the workspace in `rust/Cargo.toml`. The workspace
package table is the only source for the application version, edition, and
minimum supported Rust version. The workspace also owns the single
`rust/Cargo.lock`.

`quadro-xtask` builds the WASM target with the matching `wasm-bindgen-cli` and
assembles `rust/quadro-web/dist/`. `quadro-ui-tests` drives that packaged
application in real browsers and does not depend on frontend internals.

# 4. Getting Started

## 4.1 Directory structure

```text
.
├── .agents/
│   └── skills/quadro-designer/  Agent workflow and CLI usage rules
├── .github/workflows/           CI and release pipelines
├── rust/
│   ├── Cargo.toml               Single workspace version and build profiles
│   ├── Cargo.lock               Single locked dependency graph
│   ├── quadro-core/             Geometry, selection, snapping and QDF
│   ├── quadro-domain/           Reducer, history and object lifecycle
│   ├── quadro-engine/           Browser-facing domain facade
│   ├── quadro-web/              egui UI, wgpu viewport and WASM entry
│   ├── quadro-cli/              Headless file-operation CLI
│   ├── quadro-ui-tests/         Browser automation and visual comparison
│   └── xtask/                   Static package builder and test entry
├── tests/ui/
│   ├── baseline/                Fixed visual and state references
│   └── fixtures/                Design JSON and QDF test data
├── AGENTS.md                    Development guide for coding agents
├── README.md
├── README.zh-CN.md
└── LICENSE
```

## 4.2 Prerequisites

- Git.
- Rust 1.98 or newer.
- The `wasm32-unknown-unknown` Rust target.
- `wasm-bindgen-cli` 0.2.130.
- Chromium, Firefox, and WebKit binaries for browser regression. The Rust
  `ferridriver-cli` can install them.

The development and test toolchain does not require Node.js, pnpm, a JavaScript
test runner, or Python.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cargo install ferridriver-cli --version 0.9.0 --locked
ferridriver install chromium firefox webkit
```

## 4.3 Build the Browser Package

Run from the repository root:

```sh
cargo run --locked --manifest-path rust/xtask/Cargo.toml -- build
```

The build writes the self-contained static package to:

```text
rust/quadro-web/dist/
```

The package contains the HTML entry point, the generated JavaScript loader, the
WebAssembly module, its loader snippets, and the favicon.

## 4.4 Run Locally

Serve the built package over loopback HTTP with the Rust test/serve binary:

```sh
cargo run --locked --manifest-path rust/quadro-ui-tests/Cargo.toml -- serve
```

Open the printed URL in a browser. The static package should be served over
HTTP rather than opened directly with `file://`, because browsers restrict
WebAssembly module loading from local files.

## 4.5 Use the CLI

Inspect a design:

```sh
cargo run --locked --manifest-path rust/quadro-cli/Cargo.toml -- \
  inspect tests/ui/fixtures/a0128.qdf --brief
```

Move a selected set to a new working file:

```sh
cargo run --locked --manifest-path rust/quadro-cli/Cargo.toml -- \
  move design.json --ids "t_1,c_2" --by "10,0,0" --out work.json
```

The CLI supports `inspect`, `move`, `add-tube`, `delete`,
`delete-connectors`, and `apply`. Mutation commands can emit JSON on stdout,
write to `--out`, or update Design JSON with `--in-place`.

## 4.6 Release Artifacts

Pushing a tag in the form `v<workspace-version>` runs the complete verification
pipeline and publishes a GitHub Release:

- one platform-independent browser package:
  `quadro-web-v<version>.tar.gz`;
- native CLI packages for Linux x86_64, Linux ARM64, Windows x86_64, macOS
  x86_64, and macOS Apple Silicon;
- `SHA256SUMS.txt`.

The tag must match `workspace.package.version` in `rust/Cargo.toml`.

# 5. Testing and CI

## 5.1 Local verification

The complete verification entry is:

```sh
cargo run --locked --manifest-path rust/xtask/Cargo.toml -- test
```

It performs:

- formatting checks for every Rust crate;
- native and WASM Clippy with warnings denied;
- Rust unit and integration tests;
- 3,779 core cases and 258 domain cases;
- a fresh browser package build;
- Chromium, Firefox, and WebKit browser suites;
- selection, group movement, keyboard, touch, file operations, persistence,
  exports, accessibility, responsive layout, and visual comparisons;
- WebGL2 fallback verification.

## 5.2 Continuous integration

Every branch push and pull request runs:

- formatting, native and WASM Clippy, and `cargo audit` against the workspace
  lockfile;
- native unit and integration tests on Linux, Windows, and macOS;
- the complete functional browser matrix on Windows.

Hosted runners use software rendering, so their pixels do not match the fixed
hardware-rendered reference screenshots. The full `test` entry therefore keeps
the visual comparison as a local or GPU-backed gate. CI runs
`test-functional`, which still covers visible controls, pointer and touch
input, reducer integration, persistence, exports, WebGL2 fallback, connector
visual state, and all three browser engines.

The release workflow reuses the same verification before building and publishing
platform artifacts.

# 6. Known Verification Boundary

Desktop Chromium, Firefox, and WebKit are automated. iOS Safari and behavior on
physical Android devices require real-device verification. GPU drivers and
browser versions can also produce small rasterization differences in visual
comparison.

# 7. Contributing

Changes should keep the dependency direction described above, use the single
workspace version, and add tests at the layer that owns the behavior. UI changes
should add or update browser assertions and visual coverage rather than relying
on screenshots alone.

Run the complete local verification before opening a pull request.

# 8. License

MIT. See [LICENSE](./LICENSE).
