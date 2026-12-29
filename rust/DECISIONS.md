# Rust Migration Decisions

## ADR-001: Use the pushed TypeScript application as the behavior oracle

Status: accepted (2026-12-29)

Context: The current TypeScript application is the only complete implementation
of QUADRO's browser behavior, QDF handling, and UI.

Decision: Treat commit `7b7c6cc` as the migration baseline. Keep it runnable
until Rust/WASM passes both behavior and UI gates.

Consequences: Recorded cases and screenshots come from the baseline source.
The baseline must not be edited to make a Rust port pass.

## ADR-002: Deliver only the browser frontend

Status: accepted (2026-12-29)

Context: The requested delivery scope is the environments supported by the
current repository.

Decision: Build a static Rust/WASM browser package. Do not ship a native
desktop client, Tauri application, installer, or product-local Axum service.

Consequences: Browser file access uses browser APIs. CLI/Agent tools remain
separate automation interfaces.

## ADR-003: Use egui plus a custom wgpu viewport for the Rust UI

Status: accepted (2026-12-29)

Context: TAD Map Editor demonstrates a browser-only Rust/WASM editor using
eframe/egui, wgpu, WGSL, glam, and wasm-bindgen. QUADRO requires the same
browser environments as today, including touch layouts.

Decision: Use egui for editor chrome and a custom wgpu viewport for 3D. Borrow
the architecture and implementation patterns from TAD, not its OpenDRIVE
domain code or desktop packaging.

Consequences: Browser startup must support both WebGPU and WebGL2 where
available; it must not copy TAD's hard `navigator.gpu` requirement without a
compatibility test. Mobile responsiveness and touch selection require explicit
implementation and testing.

## ADR-004: Verify core behavior with rust-anything and UI behavior with browser regression

Status: accepted (2026-12-29)

Context: rust-anything compares functions, state transitions, and CLI behavior,
but it does not compare a React DOM/Three.js UI against egui/wgpu rendering.

Decision: Use rust-anything record/diff/gate for pure units and CLI replay.
Use a separate browser acceptance suite with deterministic fixtures, state
assertions, operation traces, fixed viewports, and screenshot comparisons for
the Rust UI.

Consequences: Passing `gate` alone is never reported as UI parity. A unit is
complete only when its applicable core/CLI gate and UI scenarios pass.

## ADR-005: Preserve baseline bugs during faithful migration

Status: accepted (2026-12-29)

Context: `docs/unresolved.md` documents uncertain 45-degree corner behavior.

Decision: Port the baseline behavior first. Fix or redefine behavior only in a
separate change after the Rust port and gate are green.

Consequences: Any intentional behavioral difference requires an explicit
recorded known difference and user approval.

## ADR-006: Use scaffold bindings for port verification

Status: accepted (2026-12-29)

Context: The Rust browser application is not wired until the pure core and
renderer exist.

Decision: Use temporary bindings for differential recording and gate checks.
Remove these bindings when the Rust/WASM application cuts over.

Consequences: Temporary bindings are verification scaffolding, not a public
compatibility promise or a runtime dependency of the final browser package.

## ADR-007: Keep syntax and UI copy exact until the UI gate passes

Status: accepted (2026-12-29)

Context: The user requires operation flow and interface details to remain
consistent after the UI rewrite.

Decision: Match click targets, shortcuts, selection semantics, counts,
ordering, labels, tooltips, dialogs, toasts, colors, layout breakpoints, and
empty/error states. Allow only reviewed font/GPU rasterization differences in
screenshot comparisons.

Consequences: UI changes require both a state assertion and a visual regression
case. Layout or interaction differences are failures, not accepted raster
noise.

