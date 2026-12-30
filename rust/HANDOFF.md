# Rust Migration Handoff

## Current state

- Branch: `rust-migration`
- Baseline: `master` at `7b7c6cc`
- Current state: Rust core, reducer/domain, headless CLI and browser/WASM
  frontend are implemented. Core and domain `rust-anything` gates pass, CLI
  integration tests pass, and the browser acceptance suite passes in
  Chromium, Firefox and WebKit. The visible-click matrix exercises every
  registered root/contextual control, file flows, parts rows, mobile and
  DPR 1.25/1.5/2 without hidden DOM activation or injected actions. Connector
  hover, clicked 3D direction arrows and arrow hover growth/emissive are also
  compared with reference crops, including micro-jitter clicks and legacy
  duplicate-ID repair on connectors.
- The static package is 8.04 MB (WASM 7.95 MB) after removing 3.57 MB of
  debug names, unused fallback fonts and duplicated loader output. A0128 WASM
  linear memory is about 14.0 MB and remains stable across hover changes;
  the original baseline was about 22.0 MB. The six visual mismatch values are
  unchanged.
- Fallback rate: the deliverable browser package no longer uses the
  React/Three runtime; the TypeScript tree remains as the recorded migration
  oracle and development-preview tooling.
- Next step: hardware QA in Safari/iOS and on a physical Android GPU before
  production cutover. Desktop Chromium/Firefox/WebKit and Chromium WebGL2
  fallback are already exercised.

## Read next

1. `rust/MAP.md`
2. `rust/DECISIONS.md`
3. `rust/RULES.md`
4. `rust/PORT_MAP.md`
5. `rust-anything brief rust/quadro-core`

## Known blockers

- UI parity remains a separate browser regression suite because
  rust-anything does not compare React DOM/Three.js and egui/wgpu rendering.
  On the fixed Chromium baseline the six Rust/WASM scenarios currently measure
  0.71%, 2.33%, 1.75%, 4.22%, 1.29% and 2.74% total mismatch. Screenshot
  region budgets are regression guards, not pixel identity.
- The Rust CLI keeps file operations; the live Vite preview remains legacy
  development tooling because the requested product has no local client or
  product-local server.
- The five `src/utils/` exports kept by the first binding are implemented as
  Rust-native selection/rendering behavior in `quadro-web` and `quadro-cli`.
- Safari/iOS WebGL/WebGPU behavior and physical Android GPUs still require
  hardware QA. Playwright WebKit is a desktop engine check, not iOS Safari.
- Repository-wide `rust-anything obligations . --check` remains at 109
  informational blockers because it inventories the intentionally retained
  React/Three/Vite oracle and development preview. No waivers or attestations
  were written; ADR-011 records why the browser suite, not `app lift`, is the
  delivery gate.

