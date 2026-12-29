# Port map: quadro-3d-designer

1 of 7 units have a Rust port; no original changed since it was recorded.

| Stage | Done | Progress |
| --- | ---: | --- |
| Ported | 1 of 7 units | `███░░░░░░░░░░░░░░░░░` 14% |
| Recorded | 1 of 1 port | `████████████████████` 100% |
| Matching the original | 1 of 1 port | `████████████████████` 100% |
| Gate passed | 1 of 1 port | `████████████████████` 100% |
| Switched on | 0 of 1 port | `░░░░░░░░░░░░░░░░░░░░` 0% |

**Next:** `src/utils/` (gate passed): switch it on with `rust-anything enable rust/quadro-core`.

## Ports

| Unit | Crate | Status | Cases | Last diff | Last gate | Next step |
| --- | --- | --- | ---: | ---: | --- | --- |
| [`src/utils/`](../src/utils/) | [`rust/quadro-core`](../rust/quadro-core) | gate passed | 3779 | 3779/3779 | passed | switch it on with `rust-anything enable rust/quadro-core` |

## Not ported yet

In the order `analyze` suggests.

| Unit | Status | Lines | Exports | Readiness |
| --- | --- | ---: | ---: | ---: |
| [`src/App.tsx`](../src/App.tsx) | keep | 71 | 1 | 100 |
| [`src/i18n.tsx`](../src/i18n.tsx) | keep | 234 | 2 | 89 |
| [`src/main.tsx`](../src/main.tsx) | keep | 9 | 0 | 100 |
| [`src/store/`](../src/store/) | keep | 819 | 3 | 45 |
| [`scripts/`](../scripts/) | blocked | 1095 | 9 | 9 |
| [`src/components/`](../src/components/) | keep | 2497 | 19 | 0 |

6 of these units have no port on purpose (1 blocked, 5 kept in the original), so 0 units are left to port:

- `src/App.tsx`: keep, UI code: keep in the original language
- `src/i18n.tsx`: keep, UI code: keep in the original language
- `src/main.tsx`: keep, UI code: keep in the original language
- `src/store/`: keep, UI code: keep in the original language
- `scripts/`: blocked, `vite` has no Rust equivalent; Uses dynamic code (eval, code built at runtime or computed imports)
- `src/components/`: keep, UI code: keep in the original language

## Port details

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
