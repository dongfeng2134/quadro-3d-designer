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
cargo run --manifest-path rust/xtask/Cargo.toml -- test
```

The command builds the package, starts a self-contained Rust HTTP server and
runs every browser suite through `ferridriver`.

## Current Evidence

- 3,779 core recorded cases pass in Rust (numeric results allow at most 8 ULP
  for cross-platform libm versus browser Math; strings, objects, ordering and
  control flow remain exact).
- 258 domain recorded cases pass in Rust.
- Pure-Rust real-browser regressions cover visible controls, operations,
  keyboard, persistence, exports, accessibility, native CDP touch, WebGL2
  fallback and Chromium/Firefox/WebKit.
- Six fixed visual scenarios remain guarded by the reviewed mismatch budgets
  in `tests/ui/manifest.json`.

## Remaining External Validation

- iOS Safari and physical Android GPU behavior still require hardware QA.
- The deferred 45° corner flip specification remains in `KNOWN_ISSUES.md`.
