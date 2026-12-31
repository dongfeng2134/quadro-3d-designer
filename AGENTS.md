# Development Guide for Coding Agents

This file describes the current QUADRO 3D Designer implementation. Read it
before changing code or tests.

## 1. Project contract

QUADRO 3D Designer is a browser-only Rust/WASM application with a separate
native Rust file CLI.

- The delivered browser application is a static package.
- It must not require a product backend, account service, database, native
  window, or local product server.
- The browser UI, layout, and 3D viewport are implemented in Rust.
- The CLI operates on files and does not start the browser or a preview service.
- The repository uses Rust and system tooling. Do not add Node.js, pnpm, npm,
  JavaScript test runners, or Python scripts to the development or release
  toolchain.

Write documentation and commits in terms of the current implementation. Do not
carry historical implementation notes into product documentation.

## 2. Architecture boundaries

All Rust crates belong to the workspace in `rust/Cargo.toml`. Dependencies must
continue to point downward:

```text
quadro-web -> quadro-engine -> quadro-domain -> quadro-core
quadro-cli --------------------------------> quadro-core
quadro-ui-tests ----------> built browser package
xtask --------------------> build and verification tooling
```

Keep these responsibilities separate:

- `quadro-core`: geometry, selection closure, snapping, QDF and Design JSON
  primitives. Do not add UI, browser events, rendering, or file-system UI code.
- `quadro-domain`: actions, reducer, undo/redo history, object creation and
  deletion, validation, and lifecycle rules. Do not add UI or platform I/O.
- `quadro-engine`: the small facade consumed by the browser. Do not move
  domain logic here.
- `quadro-web`: egui controls and layout, browser file and storage APIs, scene
  generation, and the custom `wgpu`/WGSL viewport.
- `quadro-cli`: deterministic command-line file operations built on core
  primitives. It must not depend on the browser runtime.
- `quadro-ui-tests`: real-browser behavior and visual regression against the
  packaged `dist/` output. It must not replace browser behavior coverage with
  direct calls to page internals.
- `xtask`: the only full build and verification entry.

Do not create circular dependencies or duplicate geometry/state rules in the
web or CLI crates. Move shared behavior into the lowest appropriate layer and
test it there.

## 3. Version and dependency ownership

- `rust/Cargo.toml` is the only source for the application version, edition,
  and minimum Rust version under `[workspace.package]`.
- Member crates inherit those values with `*.workspace = true`. Never add a
  literal `version`, `edition`, or `rust-version` back to a member manifest.
- `rust/Cargo.lock` is the only lockfile. Do not add per-crate lockfiles.
- The supported compiler version is Rust 1.98 or newer.
- CI and release jobs pin the same toolchain version as the workspace MSRV.

When changing dependencies, update the workspace lockfile with:

```sh
cargo generate-lockfile --manifest-path rust/Cargo.toml
```

Then run the complete verification and audit:

```sh
cargo audit --file rust/Cargo.lock
```

## 4. Source map

### Core geometry and file formats

- `rust/quadro-core/src/port.rs`: QDF/Design JSON conversion, placement,
  translation, snapping, and core file behavior.
- `rust/quadro-core/src/selection.rs`: selection closure and movement.
- `rust/quadro-core/tests/recorded_cases.rs`: fixed core behavior cases.

### Editing state

- `rust/quadro-domain/src/port.rs`: reducer actions, object lifecycle, and
  history.
- `rust/quadro-domain/src/port/pinned.rs`: pinned domain behavior.
- `rust/quadro-domain/tests/recorded_cases.rs`: fixed state-transition cases.

### Browser product

- `rust/quadro-web/src/app.rs`: editor controls, selection, layout, dialogs, and
  state integration.
- `rust/quadro-web/src/browser_io.rs`: browser file selection, download, and
  storage boundaries.
- `rust/quadro-web/src/model.rs`, `parts.rs`, and `scene.rs`: derived view and
  render data.
- `rust/quadro-web/src/viewport.rs` and `viewport.wgsl`: camera projection,
  picking, custom rendering, and shaders.
- `rust/quadro-web/src/acceptance.rs`: state exposed only for acceptance
  automation.

### CLI and browser automation

- `rust/quadro-cli/src/main.rs`: command definitions and file operations.
- `rust/quadro-cli/tests/cli.rs`: CLI command tests.
- `rust/quadro-ui-tests/src/`: browser suites for visible controls, reducer
  integration, interaction, touch, visual comparison, WebGL2 fallback, and
  Chromium/Firefox/WebKit.
- `tests/ui/`: fixed states, fixtures, screenshots, and visual budgets.

Read the owning implementation and tests before editing. Keep changes inside
the layer that owns the behavior.

## 5. Browser and UI rules

- A visible-control fix must be exercised through real pointer, keyboard, or
  touch input at the rendered canvas coordinates.
- Reading reducer state or invoking hidden test hooks is useful for state
  assertions, but it does not prove that a visible control is clickable.
- Screenshots supplement behavioral assertions; they do not replace them.
- Preserve selection closure, connected-assembly movement, 10 cm snapping,
  undo/redo history boundaries, and object-reference safety.
- Preserve desktop and mobile layouts, bilingual labels, keyboard access, and
  the accessibility mirror.
- Connector selection must anchor arrows to the selected connector. Hover and
  selected-arrow animation, scale, and hit area are part of the tested behavior.
- Both WebGPU and WebGL2 paths must keep working.
- Do not weaken visual budgets, delete reference screenshots, or replace a
  required scenario with a smaller test to obtain a pass.

Update or add tests in the relevant `quadro-ui-tests` module for every UI
behavior change. Keep static fixtures readable and deterministic.

## 6. Editing design files as an Agent

For user-requested design-file changes, follow
`.agents/skills/quadro-designer/SKILL.md`:

1. Inspect the file and use IDs returned by the CLI. Never guess IDs.
2. Work on a `--out` JSON copy unless the user explicitly requests in-place
   changes.
3. Use CLI commands instead of manually rewriting design JSON.
4. Treat the mutation result as verification; inspect again only when needed.
5. Never write a mutated design to `.qdf`, because QDF cannot preserve all
   object families.

The file-editing skill is not a live browser-control interface. Browser work
belongs in the Rust browser acceptance suites.

## 7. Build and verification

Install the required target and tools:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cargo install ferridriver-cli --version 0.9.0 --locked
ferridriver install chromium firefox webkit
```

Build the static browser package:

```sh
cargo run --locked --manifest-path rust/xtask/Cargo.toml -- build
```

Serve the package for manual work:

```sh
cargo run --locked --manifest-path rust/quadro-ui-tests/Cargo.toml -- serve
```

The authoritative verification command is:

```sh
cargo run --locked --manifest-path rust/xtask/Cargo.toml -- test
```

It runs formatting, native and WASM Clippy with warnings denied, Rust unit and
integration tests, the core/domain case suites, a fresh browser build, and all
real-browser suites.

Use targeted commands during development, then run the complete entry before
finishing:

```sh
cargo test --locked --manifest-path rust/Cargo.toml -p quadro-core
cargo test --locked --manifest-path rust/Cargo.toml -p quadro-domain
cargo test --locked --manifest-path rust/Cargo.toml -p quadro-web --lib
cargo test --locked --manifest-path rust/Cargo.toml -p quadro-cli
cargo run --locked --manifest-path rust/quadro-ui-tests/Cargo.toml -- visible
cargo run --locked --manifest-path rust/quadro-ui-tests/Cargo.toml -- interactions
```

Do not suppress a warning merely to pass the gate. Fix the code, or use a
target-specific lint allowance only when the target genuinely cannot use the
item and the reason is documented.

## 8. CI and releases

Branch pushes and pull requests run:

- formatting, native Clippy, WASM Clippy, and `cargo audit`;
- native unit/integration tests on Linux, Windows, and macOS;
- complete functional Chromium/Firefox/WebKit regression on Windows.

Hosted runners use software rendering and do not match the fixed
hardware-rendered reference screenshots. CI therefore uses `test-functional`.
The full `test` entry, including the screenshot comparison, remains required
locally or on a GPU-backed runner.

The release tag must match `workspace.package.version`. A tag such as `v1.0.0`
runs the same verification and publishes:

- one platform-independent `quadro-web-v1.0.0.tar.gz`;
- native CLI archives for Linux x86_64, Linux ARM64, Windows x86_64, macOS
  x86_64, and macOS ARM64;
- `SHA256SUMS.txt`.

Do not create separate browser packages per platform. The browser package is
WASM and platform-independent; native CLI executables are necessarily
target-specific.

## 9. Completion checklist

Before reporting completion:

- keep the change within the owning layer;
- keep the workspace version and lockfile model intact;
- add or update behavior tests, not only compilation tests;
- run the complete verification when code, dependencies, packaging, or UI
  changed;
- run Actionlint when a workflow changes;
- remove generated build directories and scratch files;
- report exactly what passed and any checks that could not run locally.

Known automated boundary: desktop Chromium, Firefox, and WebKit are covered;
iOS Safari and physical Android devices still require real-device verification.
