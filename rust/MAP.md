# QUADRO Rust Migration Map

## Goal

Replace the React/Three.js browser frontend with a browser-only Rust/WASM
frontend while preserving the current user-visible behavior and design-file
formats. The TypeScript implementation remains the behavior oracle until the
Rust/WASM application passes the recorded core/CLI gates and the browser UI
regression suite.

Baseline commit: `7b7c6cc` on `master`.

## Scope

- Deliver the existing browser environments only.
- Do not deliver a native desktop application, installer, Tauri shell, or
  user-facing local server.
- Keep CLI and Agent tooling as automation interfaces.
- Rust owns UI, state, commands, validation, file formats, and 3D rendering.
- Browser HTML and generated/thin JavaScript remain limited to loading WASM and
  unavoidable browser APIs.

## Decisions

See `DECISIONS.md`.

## Units

| Unit | State | Owner/claim | Cases to close | Paths |
| --- | --- | --- | --- | --- |
| `src/utils/` | done (core port, gate passed 3779/3779; temporary bindings intentionally not enabled) | Codex 2026-12-29 | Core geometry, QDF formatting/parsing, connected-assembly movement, selection centers, snapping | `rust/quadro-core/` |
| `src/store/` | done (domain gate 258/258, including held-out inputs) | Codex 2026-12-30 | Editor command semantics, deletion rules, creation/editing commands, save/load normalization | `rust/quadro-domain/`, `rust/quadro-engine/` |
| `scripts/` | done for headless file operations; dev preview remains legacy tooling | Codex 2026-12-30 | File CLI behavior after separating preview/Vite concerns | `rust/quadro-cli/` |
| `src/components/` | done in browser Rust/WASM; region visual budgets and browser operations pass | Codex 2026-12-30 | Rust browser UI and wgpu viewport parity | `rust/quadro-web/` |
| `src/i18n.tsx` | done for the shipped labels, dialogs, errors and controls | Codex 2026-12-30 | Exact English/Chinese copy and fallback behavior | `rust/quadro-web/` |
| `src/App.tsx`, `src/main.tsx` | done | Codex 2026-12-30 | Browser bootstrap and layout | `rust/quadro-web/` |

## Open Questions

- The 45-degree corner flip remains behavior in `docs/unresolved.md`. Preserve
  the baseline behavior first, record it, and treat any correction as a
  separate approved change after the migration gate passes.
- The Rust renderer has automated desktop smoke coverage in Chromium,
  Firefox and WebKit, plus Chromium WebGL2 fallback and touch input. Safari/iOS
  and a physical Android GPU still require hardware QA before cutover.
- A literal rust-anything whole-app `app lift` is not used: its repository-wide
  obligations registry has 109 items for retained oracle/UI/preview code and
  cannot model the egui/WASM UI (ADR-011). No obligation decision was waived.

## Checkpoint 1

- `rust/quadro-core` is ported with temporary scaffold bindings.
- Gate passed on 2026-12-29 with 3779/3779 recorded cases matching.
- Five exports remain for UI/core follow-up because their baseline APIs depend
  on `Iterable` or Three.js `Camera`.
- Do not enable the TypeScript shadow: this crate is verification scaffolding
  and will be consumed by the standalone Rust/WASM application, not shipped as
  a JS binding.

## Checkpoint 2

- `quadro-domain` migrated the complete editor reducer and history behavior:
  258/258 recorded cases, fresh/boundary/perturbed held-out inputs, and 16
  TypeScript tests.
- `quadro-engine` exposes the verified reducer through a pure-Rust API used by
  the browser frontend.
- `quadro-cli` reproduces the file operations and was compared against the
  TypeScript CLI on A0128 and working-copy designs.
- `quadro-web` uses `eframe`/`egui` + custom `wgpu`/WGSL rendering, browser
  file APIs, localStorage, undo/redo, connected multi-selection, marquee,
  world-axis transform gizmo, parts list, i18n and responsive layouts.
- Browser operation regression passes against the static WASM package.
- Pointer, touch, marquee, world-axis gizmo, snapping, camera, 45-degree
  arrows, clear confirmation, preview read-only, autosave debounce and
  full-fidelity JSON behavior have dedicated browser regressions.
- A functional hidden DOM accessibility mirror exposes named controls and
  dispatches the same reducer/command paths used by the canvas UI.
- Chromium, Firefox and WebKit desktop smoke tests pass; forced WebGL2 fallback
  passes in Chromium.
- Static screenshot comparison uses reviewed region budgets because DOM/WebGL
  and egui/wgpu cannot be pixel-identical. State, counts, control rectangles
  and operation results remain exact assertions.
- Remaining validation risk: Safari/iOS and physical Android GPUs have not
  been exercised. Desktop WebKit is not a substitute for iOS Safari.

## Checkpoint 3

- All visible canvas controls are covered by real pointer clicks in
  `scripts/ui/rust-ui-clicks.mjs`, including root settings, file
  import/open/save/export, every contextual object editor, parts rows,
  multi-selection deletion, mobile and high-DPR Chrome.
- The visible-click suite caught and fixed a WASM panic in the generated
  clock fallback, a missing repaint after asynchronous file selection, and a
  canvas-backing/DPR mismatch that separated drawn controls from hit areas.
- Hidden accessibility controls remain accessibility coverage; direct action
  injection is labelled reducer integration and is not accepted as proof that
  a visible control works.
- Connector hover highlighting and clicked direction arrows use the online
  reference's light-blue connector/cap state and 3D cylinder-and-cone geometry;
  the arrow hover scale/emissive state is matched, and switching from a bottom
  to a top connector keeps arrows anchored at the newly selected connector.
  Short pointer jitter that starts on an object is treated as a click instead
  of silently retaining the old selection.
  Object IDs now use a time-based seed, and legacy designs with duplicate IDs
  are repaired on load so selection and connector arrows remain unambiguous.
  All three connector states have fixed 180×180 screenshot regressions.

## Checkpoint 4

- The static browser package was reduced from 12.78 MB to 8.04 MB without
  changing the six visual scenes or the visible-click matrix. WASM debug
  names, unused egui fonts, duplicated loader snippets and repeated full
  state publication were removed; the licensed zoom-only glyph subset keeps
  the previous pixels exact.
- A0128 was reduced from about 22.0 MB to about 14.0 MB of WASM linear memory
  and remains at that level across repeated hover changes because scene
  vertices are preallocated. Reducer and model reads no longer clone the full
  state and undo history.
- `opt-level = "z"` and `wasm-opt -Oz` were not adopted: they regressed hover
  response or compressed transfer size. The selected release profile keeps
  `opt-level = "s"` with abort panics and one codegen unit.

## Out of Scope

- Native desktop packaging.
- Hosted multi-user service features.
- Fixing unrelated baseline bugs during faithful porting.

