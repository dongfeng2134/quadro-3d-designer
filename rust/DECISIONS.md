# Rust Migration Decisions

## ADR-001: Use the pushed TypeScript application as the behavior oracle

Status: superseded by ADR-015 (2026-12-31)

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

Status: superseded by ADR-015 (2026-12-31)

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

## ADR-008: Keep live preview as development tooling

Status: superseded by ADR-015 (2026-12-31)

Context: The product delivery must remain a static browser frontend with no
local desktop client or product-local service.

Decision: The Rust CLI owns file inspection and mutation. The legacy Vite
preview remains a development-only tool and is not part of the browser
package.

Consequences: The shipped static Rust/WASM package has no file-watcher
process. Agent file edits still use the CLI; visual development preview can
use the retained tooling.

## ADR-009: Use region budgets for cross-runtime screenshot regression

Status: accepted (2026-12-30)

Context: DOM/WebGL and egui/wgpu use different font engines and rasterizers.
Exact pixel identity cannot be achieved even when layout and behavior match.

Decision: Compare desktop screenshots by left-controls, viewport and
parts-list regions, and mobile screenshots by viewport and controls regions.
Use conservative regression budgets, while separately asserting exact object
counts, control rectangles, action outcomes and persisted state.

Consequences: A passing screenshot budget is evidence of bounded visual
change only. It is never reported as pixel proof. Missing controls, changed
counts or operation failures remain hard failures.

## ADR-010: Mirror the canvas controls into a functional accessibility DOM

Status: accepted (2026-12-30)

Context: The egui/WASM canvas has no native browser DOM buttons even though
the baseline UI exposes a substantial accessible control tree. Removing that
tree would be a user-visible regression for keyboard and screen-reader users.

Decision: Publish a visually hidden DOM accessibility mirror from Rust/WASM.
It mirrors labels, disabled/checked state, selection/parts rows and contextual
editor controls. Activating a mirrored control sends the same reducer action
or editor command used by the canvas UI; it is not a label-only mock.

Consequences: Browser acceptance must keep button/accessibility counts and at
least one real activation path green. The mirror must stay synchronized when
editor controls are added; egui itself remains the visual and pointer layout
source of truth.

## ADR-011: Use rust-anything as a unit oracle, not a whole-app lift gate

Status: superseded by ADR-015 (2026-12-31)

Context: The repository intentionally keeps the published React/Three/Vite
oracle and development-preview code. rust-anything's repository-wide
`obligations` registry inventories that retained oracle and cannot lift an
egui/WASM UI. Run unscoped, it reports 109 unresolved inventory items even
though the shipped browser package has no React runtime, the two pure port
units pass exact gates, and the browser acceptance suite passes.

Decision: Follow ADR-004. Use rust-anything `record`/`diff`/`gate` for the
pure geometry, QDF and reducer units, use real CLI output comparisons and
tests for file commands, and use the browser suite for the egui/wgpu product.
Do not waive, attest or bind repository-wide obligations automatically.

Consequences: Core and domain gates plus the browser suite are the cutover
evidence for the delivered product. A strict whole-app `app lift` is not
claimed. If that process is required later, the user must decide each
remainder item in `rust-anything obligations . --check`.

## ADR-012: Verify visible UI through real canvas pointer events

Status: accepted (2026-12-30)

Context: Hidden accessibility controls and injected reducer actions can prove
that an operation handler exists, but they do not prove that the control a
user sees is clickable. They previously allowed a WASM clock panic, a
DPR-dependent coordinate mismatch and an import flow that never repainted to
pass browser regression.

Decision: Treat `scripts/ui/rust-ui-clicks.mjs` as the visible UI click gate.
Convert egui control rectangles to on-screen CSS coordinates through
`pixelsPerPoint` and the actual canvas backing size, click the canvas, assert
the resulting user-visible state, and fail immediately on WASM/page errors.
Run the matrix at desktop/mobile sizes and high DPR. Keep the hidden
accessibility tree for accessibility semantics and direct actions for reducer
integration; neither may satisfy a visible-control requirement.

Consequences: Every visible control and contextual editor family needs a real
canvas click case. A passing screenshot, accessibility activation or reducer
case is not evidence that the visible control works.

## ADR-013: Use time-based IDs and repair duplicate legacy IDs

Status: accepted (2026-12-30)

Context: The reference frontend starts its ID sequence from `Date.now()`, but
the Rust browser app restarted from a fixed `1_000_000` seed on every reload.
Saving and reloading between edits could therefore create duplicate connector
and tube IDs. A duplicated connector ID highlighted two connectors at once and
made connector-relative direction arrows resolve to the first connector in the
list instead of the clicked one.

Decision: Seed the browser ID sequence from the current time and advance it
past every existing numeric ID component. On load and import, detect duplicate
or missing object IDs, assign unique replacements, remap tube references held
by slides and bridges, and persist the repaired cached design.

Consequences: Existing broken local designs are repaired without user action.
The reference reducer and its migration cases remain unchanged because repair
happens at the browser storage/import boundary.

## ADR-014: Keep size and runtime optimizations at verified boundaries

Status: accepted (2026-12-30)

Context: The browser package contained 3.57 MB of unused WASM debug names,
unused egui fallback fonts, an unminified wasm-bindgen loader, per-frame test
state and accessibility serialization, copied reducer state, and a scene
vertex buffer that repeatedly grew while inspecting a large design.

Decision: Strip debug sections at wasm-bindgen, disable egui's default font
pack, retain only a licensed 10 KB subset for the two zoom glyphs, minify the
generated JS loader with esbuild, use `opt-level = "s"` with abort panics and
one codegen unit, split full/incremental state publication, borrow state in
the reducer and UI model, cache unchanged axis textures, and preallocate the
scene vertex buffer from visible geometry.

Consequences: `opt-level = "z"` and `wasm-opt -Oz` were measured and rejected
because they regressed hover latency or HTTP-compressed size. These changes
must keep the existing browser, visual, Rust unit and rust-anything gates
green; no visual budget or behavior oracle is weakened.

## ADR-015: Keep only Rust product and self-contained regression code

Status: superseded by ADR-016 (2026-12-31)

Context: The `Rust` branch is the standalone product branch. Keeping the
React/TypeScript/Three.js application, Vite tooling, rust-anything N-API/wire
scaffolding or executable JS oracle there would leave two parallel product
architectures and hidden runtime dependencies.

Decision: Remove the legacy application and oracle implementation from this
branch. Keep frozen `cases.jsonl`, visual baselines and design fixtures as
test data, but execute recorded cases through direct Rust integration tests.
Keep Node only for Playwright tests and esbuild packaging; keep no React,
Three.js, Vite, TypeScript, N-API or generated WASM binding surface.

Consequences: `master` remains the historical source/reference branch.
This branch builds and tests without it. Rust tests cover unit, recorded-case
and real-browser behavior; fixed baselines are regression data rather than
runtime code.

## ADR-016: Remove Node, JavaScript and Python from the toolchain

Status: accepted (2026-12-31)

Context: ADR-015 still required pnpm, esbuild, Playwright and Python/Pillow for
packaging and browser regression. That left non-Rust development dependencies
even though the delivered product itself was Rust/WASM.

Decision: Deliver the wasm-bindgen loader without JS minification. Run browser
automation from the pure-Rust `quadro-ui-tests` crate using `ferridriver` for
Chromium/Firefox/WebKit, `chromiumoxide` for native CDP touch sequences, and
the Rust `image` crate for screenshot comparison. Use Rust `xtask test` as the
only full verification entry.

Consequences: The repository has no `package.json`, lockfile, Node modules,
JavaScript test files or Python scripts. The raw JS loader is about 80 KB
larger than the minified copy, which does not affect the Rust product runtime.
Browser binaries are external test prerequisites and can be managed through
the Rust ferridriver tooling.

