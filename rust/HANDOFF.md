# Rust Branch Handoff

## Current State

- Branch: `Rust`
- Product runtime: browser-only `eframe`/`egui` + custom `wgpu`/WGSL
- Rust CLI: `rust/quadro-cli/`
- Final static package: `rust/quadro-web/dist/`
- Legacy React/TypeScript/Three.js/Vite product code is removed
- Rust-anything generated bindings, binary wire, oracle scripts and audit logs
  are removed; frozen `cases.jsonl` files are replayed by Rust integration tests

## Verification

```sh
pnpm test:rust
pnpm test:rust-ui
```

`pnpm test:rust-ui` builds the package, starts a self-contained static server
and runs every Playwright UI suite sequentially.

## Current Evidence

- 3,779 core recorded cases pass in Rust (numeric results allow at most 8 ULP
  for cross-platform libm versus browser Math; strings, objects, ordering and
  control flow remain exact).
- 258 domain recorded cases pass in Rust.
- Real-browser regressions cover visible controls, operations, keyboard,
  persistence, exports, accessibility, touch, WebGL2 fallback and
  Chromium/Firefox/WebKit.
- Six fixed visual scenarios remain guarded by the reviewed mismatch budgets
  in `tests/ui/manifest.json`.

## Remaining External Validation

- iOS Safari and physical Android GPU behavior still require hardware QA.
- The deferred 45° corner flip specification remains in `KNOWN_ISSUES.md`.
