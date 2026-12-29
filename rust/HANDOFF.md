# Rust Migration Handoff

## Current state

- Branch: `rust-migration`
- Baseline: `master` at `7b7c6cc`
- Fallback rate: not measured; no Rust front door has been created.
- Current wave: complete checkpoint 1 (`src/utils/` core port).
- Next unit: extract the baseline reducer/domain commands into a headless
  TypeScript adapter, record it, then port command semantics into
  `quadro-core`.

## Read next

1. `rust/MAP.md`
2. `rust/DECISIONS.md`
3. `rust/RULES.md`
4. `rust/PORT_MAP.md`
5. `rust-anything brief rust/quadro-core`

## Known blockers

- UI parity requires a separate browser regression suite; rust-anything unit
  gates do not cover visual parity.
- The final Rust browser frontend has not been scaffolded.
- WebGPU/WebGL2 and mobile browser compatibility must be proven on real targets.
- The five `src/utils/` exports that depend on `Iterable` or Three.js `Camera`
  still need Rust-native equivalents; the Three.js projection code belongs to
  the new Rust renderer, not to `quadro-core`.

