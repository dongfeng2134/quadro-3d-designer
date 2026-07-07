<div align="center">

<img src="public/favicon.svg" width="76" height="76" alt="QUADRO 3D Designer logo" />

# QUADRO 3D Designer

A browser-based 3D designer for [QUADRO](https://www.quadro.com/) climbing-frame builds — snap tubes and connectors onto a grid, add panels, slides, bridges and 45° corners, then read off a live parts list.

**English** · [简体中文 →](./README.zh-CN.md)

**[🌐 Live Demo → quodra.voka.cc](https://quodra.voka.cc)**

![QUADRO 3D Designer screenshot](public/screenshot.webp)

</div>

> 🇨🇳 **中文用户** → 点击 **[简体中文文档](./README.zh-CN.md)** 查看中文说明。

---

## Features

- **Grid-snapped 3D building** — click a connector to add a tube in any of 6 directions; connectors are placed automatically at every joint.
- **Tube lengths & colors** — 15 / 25 / 35 cm tubes in red, green, blue, yellow (or auto least-used color).
- **Rich parts** — flat/glass/net/climb/mirror/rainbow/trampoline **panels**, **slides**, sagging **bridges**, **curved (half-circle) tubes**, and **45° corners**.
- **Live parts list** — tubes grouped by length & color with subtotals, connectors grouped by way-count (6→1), 45° corners and panels. **Click any row to highlight** those parts in the 3D scene.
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
```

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
    Toolbar.tsx      # left toolbar (color, length, edit, file)
    PartsList.tsx    # live parts list (click to highlight)
    FileSync.tsx     # File System Access auto-save
  store/designStore.tsx   # state (Context + useReducer)
  utils/
    types.ts         # types, geometry helpers
    qdfParser.ts     # .qdf import / export
  i18n.tsx           # zh/en translations + language provider
```

## About the QDF format

`.qdf` is QUADRO's plain-text design format (`tube2{…}`, `connector3{…}`, `material3{…}`).
See [`A0128.qdf`](A0128.qdf) for a sample (a Climbing Pyramid). QDF export is standard-only,
so curved tubes, panels, slides and bridges are dropped — use **Export JSON** to keep everything.

## License

[MIT](LICENSE). QUADRO is a trademark of its respective owner; this is an unofficial,
community-built tool, not affiliated with the QUADRO brand.
