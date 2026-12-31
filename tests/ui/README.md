# QUADRO Rust browser UI regression

This directory contains the fixed visual and interaction acceptance baseline
for the Rust/WASM frontend. The old React/Three.js product implementation is
not present in this branch; the committed screenshots and state files remain
as immutable regression fixtures.

## Fixed baseline

The reference screenshots were captured from commit `7b7c6cc`:

| Scenario | Viewport | Fixture | Baseline |
| --- | --- | --- | --- |
| `desktop-empty` | 1440×900 | empty design | `baseline/desktop-empty.png` |
| `mobile-empty` | 390×844 | empty design | `baseline/mobile-empty.png` |
| `desktop-a0128` | 1440×900 | `baseline/desktop-a0128.state.json` | `baseline/desktop-a0128.png` |
| `mobile-a0128` | 390×844 | `baseline/desktop-a0128.state.json` | `baseline/mobile-a0128.png` |
| `desktop-rich` | 1440×900 | `fixtures/rich.json` | `baseline/desktop-rich.png` |
| `mobile-rich` | 390×844 | `fixtures/rich.json` | `baseline/mobile-rich.png` |

The `a0128` fixture has 63 tubes and 38 connectors, giving 101 parts in the
parts list. The `rich` fixture contains a panel, slide, 45° corner and bridge
so those object families are present in the visual regression set.

The connector interaction regression also keeps three 180×180 reference crops:
`connector-hover.png`, `connector-arrows.png` and
`connector-arrow-hover.png`. They verify the connector hover highlight, the
Three.js-style 3D cylinder-and-cone direction arrows, and the 1.4× arrow hover
scale/emissive state. The connector-hover crop uses a 0.5% ceiling; the arrow
crops use 2.5%.

## Parity bar

The following must match:

- click and pointer targets;
- keyboard shortcuts and modifier behavior;
- geometry, selection closure, grid snapping and undo/redo semantics;
- counts, grouping and list ordering;
- English and Chinese labels, tooltips, dialogs and toast behavior;
- accessible names, button counts and a functional DOM accessibility mirror
  for the canvas-rendered controls;
- desktop and mobile layout breakpoints;
- colors, spacing, typography hierarchy, states and overflow behavior;
- camera framing, selection/highlight styling and visible object geometry.

Font antialiasing and GPU rasterization can differ between native browser
canvas APIs and wgpu. Those differences are accepted only through the
per-scenario screenshot mismatch budget in `manifest.json`. Dimension,
layout, text-truncation, missing-content and interaction differences are
failures, not rasterization noise.

Desktop scenarios are gated per region: left controls, central 3D viewport,
and right parts list. The budgets are regression guards for different
rasterizers and font engines; they are not evidence of pixel identity. Exact
state counts, accessible interactive counts and action results are checked
separately, and the Rust UI tests also assert the presence and bounds of key
controls.

Current Rust/WASM measurements at the fixed Chromium baseline:

| Scenario | Total mismatch |
| --- | ---: |
| `desktop-empty` | 0.71% |
| `mobile-empty` | 2.33% |
| `desktop-a0128` | 1.75% |
| `mobile-a0128` | 4.22% |
| `desktop-rich` | 1.29% |
| `mobile-rich` | 2.74% |

The remaining differences are concentrated in browser DirectWrite subpixel
text versus Canvas/egui grayscale glyph coverage and WebGL-versus-wgpu
geometric edge coverage. The Gizmo labels and zoom-control rasterization also
retain small antialiasing differences. Geometry, material values, UV layout,
responsive dimensions, control rectangles, scrollbar geometry and role/state
checks are aligned directly; these measurements are not a claim of pixel
identity.

## Capture and compare

Serve `rust/quadro-web/dist/` with the Rust runner, or use the all-in-one
command which builds, serves and tests it:

```sh
cargo run --manifest-path rust/xtask/Cargo.toml -- test
```

Run only the Rust browser parity suite (the binary starts its own Rust static
server):

```sh
cargo run --manifest-path rust/quadro-ui-tests/Cargo.toml -- parity
```

The Rust runner launches Chromium through `ferridriver` in the new headless
mode so it uses the same WebGPU path as the committed captures. Its image
comparison and region accounting are also implemented in Rust.

Use `--scenario desktop-a0128` to restrict a run. The harness writes:

- `<id>.png`;
- `<id>.aria.txt`;
- `<id>.state.json`;
- `<id>.diff.png` in compare mode;
- `report.json` with per-scenario results.

The fixture is stored as a complete design under the existing
`quadro-autosave` local-storage key. The Rust frontend must keep that key and
the same saved state shape so the same fixture can be reused. It may expose
`window.__QUADRO_TEST_STATE__` for extra debug state, but the harness does not
require it.

## Required operation scenarios

Capture or automate the following flows on a fixed fixture. Run every flow in
English and Chinese, and repeat the responsive/layout checks at both fixed
viewports.

1. Initial state: origin connector, camera, grid, empty parts list.
2. Tube creation: click origin, pick +X, add 35 cm; create another tube from
   the new connector; verify connector reconciliation, color rules, undo/redo.
3. Curved tube: add half-circle, rotate both directions, verify endpoint and
   rendered curve.
4. 45° corner: add from a one-tube endpoint, place diagonal tube, flip, undo
   and redo. Preserve baseline behavior until a separate approved fix.
5. Panel: add between two perpendicular tube directions, verify four corners,
   duplicate prevention, all seven materials, flip and rainbow direction.
6. Slide: select a horizontal top tube and suitable vertical handle tube,
   verify creation, flip, color and deletion cleanup.
7. Bridge: add between parallel tubes, reject non-parallel selection, verify
   color and deletion cleanup.
8. Selection: click, Shift/Ctrl additive, toggle-off, box select, clear on
   canvas click, and parts-list highlight.
9. Group movement: select connected and disconnected assemblies, drag each
   world-axis handle, use Alt free movement, verify 10 cm snapping and
   connected closure.
10. Delete safety: deleting a panel boundary tube keeps the tube and shows the
    protected-boundary toast; deleting a panel first permits tube deletion.
11. File behavior: JSON round-trip preserves every object; QDF round-trip
    preserves straight tubes/connectors and reports curved, panel, slide,
    corner and bridge loss rules.
12. Persistence: reload restores the design, color and tube length. The static
    package honors the `?preview=1` read-only guard and does not overwrite
    storage.
13. Error states: malformed JSON, invalid file selection, unsupported shape,
    empty selection and bridge validation.
14. Responsive layout: toolbar, canvas and parts list remain reachable
    without clipping at 1440×900 and 390×844; touch sizes and scrollbars match.

For the Rust UI, operation assertions should read the resulting design and
explicit UI state. Screenshots supplement those assertions; a screenshot
alone does not prove an operation.

The Rust/WASM shell exposes:

- `window.__QUADRO_TEST_STATE__`: design, selection, history counts, language,
  DPR, and exact egui control rectangles under `controls`;
- `window.__QUADRO_PUSH_ACTION__`: queues the same reducer action that the
  corresponding toolbar control dispatches.

Run the authoritative visible-click matrix:

```sh
cargo run --manifest-path rust/quadro-ui-tests/Cargo.toml -- visible
```

This suite converts egui control rectangles to on-screen CSS coordinates,
clicks the visible canvas, and asserts the resulting UI state. It covers every
root toolbar control, file import/open/save/export/download flows, every
contextual edit control for tubes, corners, slides, bridges and panels,
multi-selection deletion, parts-list rows, mobile layout and DPR 1.25/1.5/2.
It also compares the connector hover and clicked-arrow crops against the
reference images, cycles arrows closed/reopened, verifies selecting a top
connector after a bottom connector keeps arrows at the top—including a short
pointer jitter that exceeds the marquee threshold but starts on the connector—
and loads a legacy design with duplicate connector IDs to verify the IDs are
repaired, cached, and arrows anchor at the clicked connector. It fails
immediately on WASM panic or page errors. It does not activate hidden
accessibility controls or inject reducer actions.

The all-in-one regression entry builds the package, starts an ephemeral static
server and runs every suite below sequentially:

```sh
cargo run --manifest-path rust/xtask/Cargo.toml -- test
```

Run the reducer integration regression:

```sh
cargo run --manifest-path rust/quadro-ui-tests/Cargo.toml -- operations
```

It starts from visible canvas clicks, then uses direct actions for several
multi-step reducer/domain flows such as protected-boundary deletion. This is
state-transition coverage, not proof that a visible control is clickable;
`rust-ui-clicks.mjs` is the UI click gate.

Run the additional regression gaps:

```sh
cargo run --manifest-path rust/quadro-ui-tests/Cargo.toml -- regressions
```

It covers Delete/Backspace/Undo/Redo/Escape, malformed import errors and state
preservation, real QDF import, reload persistence, full-fidelity JSON and QDF
exports, language switching, and the functional accessibility mirror.

Run connector hover/arrow behavior and diagnostic crops:

```sh
cargo run --manifest-path rust/quadro-ui-tests/Cargo.toml -- connector-visual
```

It checks top-connector hover highlighting, all direction arrows, arrow hover
scaling, closing/reopening, and the bottom-to-top selection-anchor switch with
a five-pixel pointer jitter.

Run the marquee/gizmo/camera interaction regression:

```sh
cargo run --manifest-path rust/quadro-ui-tests/Cargo.toml -- interactions
```

It performs a real left-drag marquee, verifies that a zero-displacement gizmo
click creates no history, drags the world Y handle, asserts 10 cm snapping and
one-step Undo/Redo, checks Alt free movement, rotates the camera with
right-drag, and verifies hover, Shift-click selection, panel-plane picking,
contextual material edits, parts-list highlighting, autosave debounce and
full-fidelity unknown-field persistence.

Run the native-CDP touch regression:

```sh
cargo run --manifest-path rust/quadro-ui-tests/Cargo.toml -- touch
```

This uses a touch-enabled Chromium context at DPR 3. It enters the explicit
touch box mode, performs two additive marquee selections, verifies the
six-object selection and drags the gizmo with touch input.

Run the rendering and cross-engine smoke checks:

```sh
cargo run --manifest-path rust/quadro-ui-tests/Cargo.toml -- webgl
cargo run --manifest-path rust/quadro-ui-tests/Cargo.toml -- browsers
```

The WebGL check launches Chromium with WebGPU disabled. The browser smoke
starts the static package in Chromium, Firefox and WebKit, waits
for the Rust test state and performs a real visible-canvas click. Desktop
WebKit is not an iOS Safari hardware result.
