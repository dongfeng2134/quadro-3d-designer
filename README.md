<div align="center">

# QUADRO 3D Designer · QUADRO 攀爬架 3D 设计器

A browser-based 3D designer for [QUADRO](https://www.quadro.com/) climbing-frame builds — snap tubes and connectors onto a grid, add panels, slides, bridges and 45° corners, then read off a live parts list.

一个在浏览器里运行的 QUADRO 攀爬架 3D 设计器 —— 在网格上拼接管子与连接件，添加面板、滑梯、吊桥和 45° 拐角，并实时得到零件清单。

**[🌐 Live Demo · 在线体验 → quodra.voka.cc](https://quodra.voka.cc)**

![QUADRO 3D Designer screenshot](public/screenshot.webp)

English | [中文](#中文)

</div>

---

## English

### Features

- **Grid-snapped 3D building** — click a connector to add a tube in any of 6 directions; connectors are placed automatically at every joint.
- **Tube lengths & colors** — 15 / 25 / 35 cm tubes in red, green, blue, yellow (or auto least-used color).
- **Rich parts** — flat/glass/net/climb/mirror/rainbow/trampoline **panels**, **slides**, sagging **bridges**, **curved (half-circle) tubes**, and **45° corners**.
- **Live parts list** — tubes grouped by length & color with subtotals, connectors grouped by way-count (6→1), 45° corners and panels. **Click any row to highlight** those parts in the 3D scene.
- **Import / Export** — read & write the QUADRO `.qdf` format, plus full-fidelity JSON export/import. Optional auto-save to a local file (Chromium browsers).
- **Bilingual UI** — English / 中文, auto-detected from the browser, switchable in one click.
- **Works on touch devices** — responsive layout for tablets and phones.

### Tech stack

- [React 19](https://react.dev/) + [TypeScript](https://www.typescriptlang.org/)
- [Three.js](https://threejs.org/) via [@react-three/fiber](https://github.com/pmndrs/react-three-fiber) + [@react-three/drei](https://github.com/pmndrs/drei)
- [Vite 7](https://vite.dev/) + [Tailwind CSS v4](https://tailwindcss.com/)

### Getting started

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

### Project structure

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

### About the QDF format

`.qdf` is QUADRO's plain-text design format (`tube2{…}`, `connector3{…}`, `material3{…}`).
See [`A0128.qdf`](A0128.qdf) for a sample (a Climbing Pyramid). QDF export is standard-only,
so curved tubes, panels, slides and bridges are dropped — use **Export JSON** to keep everything.

### License

[MIT](LICENSE). QUADRO is a trademark of its respective owner; this is an unofficial,
community-built tool, not affiliated with the QUADRO brand.

---

## 中文

### 功能特性

- **网格吸附的 3D 搭建** —— 点击连接件即可在 6 个方向上添加管子，每个接头处自动生成连接件。
- **管子长度与颜色** —— 15 / 25 / 35 cm，红、绿、蓝、黄（也可自动选用最少使用的颜色）。
- **丰富的零件** —— 实心 / 玻璃 / 网 / 攀爬 / 镜面 / 彩虹 / 蹦床 **面板**、**滑梯**、下垂的 **吊桥**、**弯管（半圆）** 以及 **45° 拐角**。
- **实时零件清单** —— 管子按长度与颜色分组并给出小计，连接件按通数分组（6→1），还有 45° 拐角与面板。**点击任意一行即可在 3D 场景中高亮**对应零件。
- **导入 / 导出** —— 读写 QUADRO 的 `.qdf` 格式，另有完整保真的 JSON 导入 / 导出。可选自动保存到本地文件（Chromium 浏览器）。
- **中英双语界面** —— 根据浏览器语言自动检测，一键切换。
- **支持触屏设备** —— 平板与手机自适应布局。

### 技术栈

- [React 19](https://react.dev/) + [TypeScript](https://www.typescriptlang.org/)
- [Three.js](https://threejs.org/)（[@react-three/fiber](https://github.com/pmndrs/react-three-fiber) + [@react-three/drei](https://github.com/pmndrs/drei)）
- [Vite 7](https://vite.dev/) + [Tailwind CSS v4](https://tailwindcss.com/)

### 本地开发

```bash
# 安装依赖（推荐 pnpm）
pnpm install        # 或：npm install

# 启动开发服务器
pnpm dev            # → http://localhost:5173

# 类型检查 + 生产构建
pnpm build          # 输出到 dist/

# 预览生产构建
pnpm preview
```

### 关于 QDF 格式

`.qdf` 是 QUADRO 的纯文本设计格式（`tube2{…}`、`connector3{…}`、`material3{…}`）。
示例见 [`A0128.qdf`](A0128.qdf)（一个攀爬金字塔）。QDF 导出仅支持标准件，
弯管、面板、滑梯、吊桥会被丢弃 —— 想完整保留请用 **导出 JSON**。

### 许可证

[MIT](LICENSE)。QUADRO 为其各自所有者的商标；本项目为非官方、社区构建的工具，与 QUADRO 品牌无关联。
