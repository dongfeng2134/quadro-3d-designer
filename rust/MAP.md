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
| `src/utils/` | done (core port, gate passed 3779/3779; temporary bindings intentionally not enabled) | Core geometry, QDF formatting/parsing, connected-assembly movement, selection centers, snapping | `rust/quadro-core/`, later `rust/app/src/units/utils.rs` |
| `src/store/` | open | Editor command semantics, deletion rules, creation/editing commands, save/load normalization | `rust/quadro-core/`, `rust/quadro-web/` |
| `scripts/` | open | File CLI behavior after separating preview/Vite concerns | `rust/quadro-cli/`, `rust/app/` |
| `src/components/` | open | Rust browser UI and wgpu viewport parity | `rust/quadro-web/`, UI fixtures |
| `src/i18n.tsx` | open | Exact English/Chinese copy and fallback behavior | `rust/quadro-web/` |
| `src/App.tsx`, `src/main.tsx` | open | Browser bootstrap and layout | `rust/quadro-web/` |

## Open Questions

- The 45-degree corner flip remains behavior in `docs/unresolved.md`. Preserve
  the baseline behavior first, record it, and treat any correction as a
  separate approved change after the migration gate passes.
- The browser compatibility matrix must be measured with the Rust renderer on
  Chrome/Edge, Firefox, Safari/iOS, and Android Chrome before cutover.

## Checkpoint 1

- `rust/quadro-core` is ported with temporary scaffold bindings.
- Gate passed on 2026-12-29 with 3779/3779 recorded cases matching.
- Five exports remain for UI/core follow-up because their baseline APIs depend
  on `Iterable` or Three.js `Camera`.
- Do not enable the TypeScript shadow: this crate is verification scaffolding
  and will be consumed by the standalone Rust/WASM application, not shipped as
  a JS binding.

## Out of Scope

- Native desktop packaging.
- Hosted multi-user service features.
- Fixing unrelated baseline bugs during faithful porting.

