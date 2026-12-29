# Port map: quadro-3d-designer

2 of 9 units have a Rust port; no original changed since it was recorded.

| Stage | Done | Progress |
| --- | ---: | --- |
| Ported | 2 of 9 units | `████░░░░░░░░░░░░░░░░` 22% |
| Recorded | 2 of 2 ports | `████████████████████` 100% |
| Matching the original | 1 of 2 ports | `██████████░░░░░░░░░░` 50% |
| Gate passed | 1 of 2 ports | `██████████░░░░░░░░░░` 50% |
| Switched on | 0 of 2 ports | `░░░░░░░░░░░░░░░░░░░░` 0% |

**Next:** `migration/domainAdapter.ts` (recorded): diff it with `rust-anything diff rust/quadro-domain`. 1 more port has a next step in the table below.

## Ports

| Unit | Crate | Status | Cases | Last diff | Last gate | Next step |
| --- | --- | --- | ---: | ---: | --- | --- |
| [`migration/domainAdapter.ts`](../migration/domainAdapter.ts) | [`rust/quadro-domain`](../rust/quadro-domain) | recorded | 258 | 258/258 (previous port) | passed (not current) | diff it with `rust-anything diff rust/quadro-domain` |
| [`src/utils/`](../src/utils/) | [`rust/quadro-core`](../rust/quadro-core) | gate passed | 3779 | 3779/3779 | passed | switch it on with `rust-anything enable rust/quadro-core` |

## Not ported yet

In the order `analyze` suggests.

| Unit | Status | Lines | Exports | Readiness |
| --- | --- | ---: | ---: | ---: |
| [`src/App.tsx`](../src/App.tsx) | keep | 71 | 1 | 100 |
| [`src/i18n.tsx`](../src/i18n.tsx) | keep | 234 | 2 | 89 |
| [`src/main.tsx`](../src/main.tsx) | keep | 9 | 0 | 100 |
| [`src/store/`](../src/store/) | keep | 834 | 6 | 41 |
| [`scripts/ui/`](../scripts/ui/) | caution | 1189 | 0 | 9 |
| [`scripts/`](../scripts/) | blocked | 1095 | 9 | 9 |
| [`src/components/`](../src/components/) | keep | 2497 | 19 | 0 |

6 of these units have no port on purpose (1 blocked, 5 kept in the original), so 1 unit is left to port:

- `src/App.tsx`: keep, UI code: keep in the original language
- `src/i18n.tsx`: keep, UI code: keep in the original language
- `src/main.tsx`: keep, UI code: keep in the original language
- `src/store/`: keep, UI code: keep in the original language
- `scripts/`: blocked, `vite` has no Rust equivalent; Uses dynamic code (eval, code built at runtime or computed imports)
- `src/components/`: keep, UI code: keep in the original language

## Port details

### `migration/domainAdapter.ts` in `rust/quadro-domain`

- **Status:** recorded
- **Next step:** diff it with `rust-anything diff rust/quadro-domain`
- **Source:** [`migration/domainAdapter.ts`](../migration/domainAdapter.ts)
- **Crate:** [`rust/quadro-domain`](../rust/quadro-domain), TypeScript/JavaScript (`napi`): [`src/port.rs`](../rust/quadro-domain/src/port.rs), [`cases.jsonl`](../rust/quadro-domain/cases.jsonl), [`rust-anything.json`](../rust/quadro-domain/rust-anything.json)
- **Recording:** 258 cases, 144.1 KB
- **Original:** unchanged
- **Last diff:** 258/258 cases match, 2026-12-29 (previous port)
- **Last gate:** passed, 258/258 cases match, 2026-12-29 (not current)
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `initialState`, `reduceDesignStateJson`
- **Kept in the original:** -
- **Switched on:** no
- **Last change:** none

### `src/utils/` in `rust/quadro-core`

- **Status:** gate passed
- **Next step:** switch it on with `rust-anything enable rust/quadro-core`
- **Source:** [`src/utils/designOperations.ts`](../src/utils/designOperations.ts), [`src/utils/marqueeSelection.ts`](../src/utils/marqueeSelection.ts), [`src/utils/qdfParser.ts`](../src/utils/qdfParser.ts), [`src/utils/types.ts`](../src/utils/types.ts)
- **Crate:** [`rust/quadro-core`](../rust/quadro-core), TypeScript/JavaScript (`wasm`): [`src/port.rs`](../rust/quadro-core/src/port.rs), [`cases.jsonl`](../rust/quadro-core/cases.jsonl), [`rust-anything.json`](../rust/quadro-core/rust-anything.json)
- **Recording:** 3779 cases, 4.0 MB
- **Original:** unchanged
- **Last diff:** 3779/3779 cases match, 2026-12-29
- **Last gate:** passed, 3779/3779 cases match, 2026-12-29
- **Speed:** not measured (`rust-anything report` measures it)
- **In Rust:** `hasObject`, `getSelectionCandidates`, `snapTranslationDelta`, `rectsIntersect`, `parseQDF`, `designToQDFResult`, `designToQDF`, `computeTubeEndpoint`, `computeCurvedEndpoint`, `tubeFarConnector`
- **Kept in the original:** `getMoveClosureIds`, `translateSelection`, `getSelectionCenter`, `projectSelectionPoints`, `selectCandidatesInRect`
- **Switched on:** no
- **Last change:** none

Regenerate with `rust-anything map --write`. Commit this file: when the original changes upstream, the next map marks every port whose recording it outdated.
