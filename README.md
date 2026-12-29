<div align="center">

<img src="public/favicon.svg" width="76" height="76" alt="QUADRO 3D Designer logo" />

# QUADRO 3D Designer

A browser-based 3D designer for [QUADRO](https://www.quadro.com/) climbing-frame builds — snap tubes and connectors onto a grid, add panels, slides, bridges and 45° corners, then read off a live parts list.

**English** · [简体中文 →](./README.zh-CN.md)

**[🌐 Live Demo → quadro.voka.cc](https://quadro.voka.cc)**

![QUADRO 3D Designer screenshot](public/screenshot.webp)

</div>

> 🇨🇳 **中文用户** → 点击 **[简体中文文档](./README.zh-CN.md)** 查看中文说明。

---

## Features

- **Grid-snapped 3D building** — click a connector to add a tube in any of 6 directions; connectors are placed automatically at every joint.
- **Tube lengths & colors** — 15 / 25 / 35 cm tubes in red, green, blue, yellow (or auto least-used color).
- **Rich parts** — flat/glass/net/climb/mirror/rainbow/trampoline **panels**, **slides**, sagging **bridges**, **curved (half-circle) tubes**, and **45° corners**.
- **Live parts list** — tubes grouped by length & color with subtotals, connectors grouped by way-count (6→1), 45° corners and panels. **Click any row to highlight** those parts in the 3D scene.
- **Multi-selection & group movement** — Shift/Ctrl-click or left-drag a selection box, then use the 3D transform arrows to move connected assemblies together. Touch devices get an explicit box-select mode. Movement snaps to a 10 cm grid; hold Alt for free 1 mm movement.
- **Undo / redo** — transform drags commit once on pointer release, and the editor keeps the last 50 design changes.
- **Live local-file preview** — watch a JSON design and automatically refresh the scene when the CLI updates that file, while keeping the current camera view.
- **Import / Export** — read & write the QUADRO `.qdf` format, plus full-fidelity JSON export/import. Optional auto-save to a local file (Chromium browsers).
- **Bilingual UI** — English / 中文, auto-detected from the browser, switchable in one click.
- **Works on touch devices** — responsive layout for tablets and phones.

## Tech stack

- [React 19](https://react.dev/) + [TypeScript](https://www.typescriptlang.org/)
- [Three.js](https://threejs.org/) via [@react-three/fiber](https://github.com/pmndrs/react-three-fiber) + [@react-three/drei](https://github.com/pmndrs/drei)
- [Vite 7](https://vite.dev/) + [Tailwind CSS v4](https://tailwindcss.com/)

## Getting started

```bash
# install dependencies (pnpm recommended)
pnpm install        # or: npm install

# start the dev server
pnpm dev            # → http://localhost:5173

# type-check + production build
pnpm build          # outputs to dist/

# preview the production build
pnpm preview

# unit and browser interaction tests
pnpm test
pnpm exec playwright install chromium   # once per machine
pnpm test:e2e
```

## CLI and agent operations

In normal use, the user only describes the desired change in text and invokes `$quadro-designer`; the Agent runs the CLI, creates the working copy, maintains the detached preview, and verifies each update. The user does not need to open a terminal or import files manually.

The Agent uses `node scripts/quadro-runner.mjs`, which lazily builds and caches a plain-JavaScript CLI bundle under `node_modules/.cache`. Subsequent commands bypass `pnpm` and `tsx` startup and run directly with Node. The `pnpm --silent quadro` examples below are equivalent manual/debug entry points.

The underlying CLI can inspect full-fidelity JSON or QDF input and move one or more connected assemblies:

```bash
pnpm --silent quadro inspect A0128.qdf --brief
pnpm --silent quadro move design.json --ids "t_1,c_2" --by "10,0,0" --out work.json --preview
```

`--by` is an `x,y,z` delta in centimeters. `move` always emits JSON so panels, slides, corners, and bridges are preserved. The repository Skill is [`.agents/skills/quadro-designer/SKILL.md`](.agents/skills/quadro-designer/SKILL.md).

`--preview` combines preview startup/reuse, the file write, and revision verification into the same command. The returned JSON includes the observed preview revision, URL, `movedIds`, and post-write part counts, so the Agent does not need separate preview-status or post-edit inspection commands.

For later edits, write the same working file in place. Multiple move groups can be combined into one atomic write:

```bash
pnpm --silent quadro move work.json --ids "t_1,c_2" --by "0,0,10" --in-place --preview
pnpm --silent quadro apply work.json \
  --operations '[{"ids":["t_1","c_2"],"by":[0,0,10]},{"ids":["t_3"],"by":[10,0,0]}]' \
  --in-place --preview
```

The detached process survives the shell that launched it, automatically opens the browser, and keeps serving the same file. `preview --background`, `preview --status`, and `preview --stop` remain available for view-only requests, recovery, and cleanup:

```bash
pnpm --silent quadro preview work.json --background
pnpm --silent quadro preview --status
pnpm --silent quadro preview --stop
```

The preview is read-only and bound to `127.0.0.1`: the browser never writes back, and the CLI remains the only writer. It preserves the camera and still-valid selection when the file changes. Reusing a preview avoids another Vite startup.

## Project structure

```
src/
  components/
    Scene.tsx        # 3D canvas, camera, grid, zoom
    Tube.tsx         # straight & curved tubes
    Connector.tsx    # joints + direction arrows to add tubes
    Corner.tsx       # 45° corner piece
    Panel.tsx        # panels (solid/glass/net/climb/mirror/rainbow/trampoline)
    Slide.tsx        # slide
    Bridge.tsx       # sagging plank bridge
    MoveControls.tsx # multi-selection transform controls
    MarqueeSelectionController.tsx # mouse/touch box selection
    TransformPreview.tsx # non-destructive drag previews
    LivePreviewBridge.tsx # read-only file preview client
    Toolbar.tsx      # left toolbar (color, length, edit, file)
    PartsList.tsx    # live parts list (click to highlight)
    FileSync.tsx     # File System Access auto-save
  store/designStore.tsx   # state (Context + useReducer)
  utils/
    types.ts         # types, geometry helpers
    qdfParser.ts     # .qdf import / export
    designOperations.ts # selection movement closure + translation
  i18n.tsx           # zh/en translations + language provider
scripts/
  quadro.ts          # file-based CLI
  quadro-runner.mjs  # fast cached Node entry used by the Agent
  previewPlugin.ts   # Vite file watcher + read-only preview endpoints
  previewProcess.ts  # detached preview lifecycle, status, and stop controls
e2e/
  designer.spec.ts   # Playwright pointer, touch, camera, snap, and history tests
playwright.config.ts
```

## About the QDF format

`.qdf` is QUADRO's plain-text design format (`tube2{…}`, `connector3{…}`, `material3{…}`).
See [`A0128.qdf`](A0128.qdf) for a sample (a Climbing Pyramid). QDF export is standard-only,
so curved tubes, panels, slides and bridges are dropped — use **Export JSON** to keep everything.

## License

[MIT](LICENSE). QUADRO is a trademark of its respective owner; this is an unofficial,
community-built tool, not affiliated with the QUADRO brand.
