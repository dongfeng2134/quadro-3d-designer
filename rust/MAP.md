# QUADRO Rust Branch Map

## Goal

Maintain the browser-only QUADRO product as a pure-Rust codebase. The branch
contains no runnable React/TypeScript/Three.js/Vite implementation.

## Product Modules

| Area | State | Paths |
| --- | --- | --- |
| Geometry, QDF, selection, snapping | complete | `rust/quadro-core/` |
| Editor reducer, history and object lifecycle | complete | `rust/quadro-domain/` |
| Shared browser/CLI domain facade | complete | `rust/quadro-engine/` |
| egui UI, browser APIs, wgpu/WGSL viewport | complete | `rust/quadro-web/` |
| File-operation CLI and Agent interface | complete | `rust/quadro-cli/` |
| Static package builder and test entry | complete | `rust/xtask/` |
| Pure-Rust browser regression | complete | `rust/quadro-ui-tests/`, `tests/ui/` |

## Test Evidence

- `quadro-core`: 3,779 recorded cases replayed directly by Rust integration
  tests, plus geometry/QDF unit tests.
- `quadro-domain`: 258 recorded reducer/history cases replayed directly by Rust
  integration tests, plus reducer unit tests.
- `quadro-web`: camera, model, parts, scene and ID-repair unit tests.
- Real-browser suites cover visible canvas controls, files, creation/editing,
  selection/movement, touch, keyboard, persistence, exports, accessibility,
  WebGL2 fallback, Chromium/Firefox/WebKit and fixed visual baselines.

## Verification Entry

```sh
cargo run --manifest-path rust/xtask/Cargo.toml -- test
```

The command runs every Rust check, rebuilds `rust/quadro-web/dist/`, starts an
ephemeral Rust HTTP server and runs every browser suite. No Node, pnpm,
Python, Vite or reference application is required.

## Boundaries

See `DECISIONS.md`, `RULES.md`, `KNOWN_ISSUES.md` and `HANDOFF.md`.
