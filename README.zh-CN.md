<div align="center">

<img src="public/favicon.svg" width="76" height="76" alt="QUADRO 3D 设计器 logo" />

# QUADRO 攀爬架 3D 设计器

一个在浏览器里运行的 [QUADRO](https://www.quadro.com/) 攀爬架 3D 设计器 —— 在网格上拼接管子与连接件，添加面板、滑梯、吊桥和 45° 拐角，并实时得到零件清单。

[← English](./README.md) · **简体中文**

**[🌐 在线体验 → quodra.voka.cc](https://quodra.voka.cc)**

![QUADRO 3D 设计器截图](public/screenshot.webp)

</div>

---

## 功能特性

- **网格吸附的 3D 搭建** —— 点击连接件即可在 6 个方向上添加管子，每个接头处自动生成连接件。
- **管子长度与颜色** —— 15 / 25 / 35 cm，红、绿、蓝、黄（也可自动选用最少使用的颜色）。
- **丰富的零件** —— 实心 / 玻璃 / 网 / 攀爬 / 镜面 / 彩虹 / 蹦床 **面板**、**滑梯**、下垂的 **吊桥**、**弯管（半圆）** 以及 **45° 拐角**。
- **实时零件清单** —— 管子按长度与颜色分组并给出小计，连接件按通数分组（6→1），还有 45° 拐角与面板。**点击任意一行即可在 3D 场景中高亮**对应零件。
- **多选与整体移动** —— 支持 Shift/Ctrl 点击或按住左键框选多个零件，再拖动 3D 变换箭头整体移动相关连接组件；触屏设备提供明确的框选模式。移动默认吸附到 10 cm 网格，按住 Alt 可自由移动。
- **撤销 / 重做** —— 每次三轴拖动在松开时只提交一次，并保留最近 50 步设计历史。
- **导入 / 导出** —— 读写 QUADRO 的 `.qdf` 格式，另有完整保真的 JSON 导入 / 导出。可选自动保存到本地文件（Chromium 浏览器）。
- **中英双语界面** —— 根据浏览器语言自动检测，一键切换。
- **支持触屏设备** —— 平板与手机自适应布局。

## 技术栈

交付目标是不需要本地客户端或原生桌面的浏览器版 Rust/WASM 应用：

- Rust + `eframe`/`egui`
- `wgpu 30` + WGSL 自定义视口
- `wasm-bindgen` + 浏览器文件 API
- Rust 领域核心、文件 CLI 和 CLI/Agent skill

旧 React 19 / TypeScript / Three.js 实现保留在 `src/` 与 `scripts/` 中，作为迁移行为对照和浏览器 UI 基线，不再作为新的交付目标。

### 构建 Rust 浏览器版

```sh
cargo run --manifest-path rust/xtask/Cargo.toml -- build
python -m http.server 8000 --directory rust/quadro-web/dist --bind 127.0.0.1
```

打开 `http://127.0.0.1:8000`。这个包不包含 Tauri、原生窗口、安装器或产品本地服务。

### Rust CLI 与迁移验证

```sh
cargo run --manifest-path rust/quadro-cli/Cargo.toml -- inspect A0128.qdf --brief
rust-anything gate rust/quadro-core
export NODE_OPTIONS="--import=file:///<absolute-repo>/node_modules/tsx/dist/loader.mjs"
rust-anything gate rust/quadro-domain
pnpm test
cargo clippy --manifest-path rust/quadro-web/Cargo.toml --target wasm32-unknown-unknown --all-targets -- -D warnings
cargo test --manifest-path rust/quadro-web/Cargo.toml --lib
node scripts/ui/rust-operations.mjs http://127.0.0.1:8000
node scripts/ui/rust-interactions.mjs http://127.0.0.1:8000
node scripts/ui/rust-touch.mjs http://127.0.0.1:8000
node scripts/ui/rust-webgl.mjs http://127.0.0.1:8000
node scripts/ui/rust-browsers.mjs http://127.0.0.1:8000
node scripts/ui/ui-parity.mjs compare --url http://127.0.0.1:8000 --baseline tests/ui/baseline --out tests/ui/actual-rust
```

首次运行前可用 `pnpm exec playwright install chromium firefox webkit` 安装三个浏览器引擎。

旧 Vite/Node 工具链继续用于基准页面录制和开发预览。

## 本地开发

Legacy reference frontend:

```bash
# 安装依赖（推荐 pnpm）
pnpm install        # 或：npm install

# 启动开发服务器
pnpm dev            # → http://localhost:5173

# 类型检查 + 生产构建
pnpm build          # 输出到 dist/

# 预览生产构建
pnpm preview

# 单元测试与浏览器交互测试
pnpm test
pnpm exec playwright install chromium   # 每台机器安装一次
pnpm test:e2e
```

## CLI 与 Agent 操作

正常使用时，你只需要用文字说明想改什么，并通过 `$quadro-designer` 调用 Skill。Agent 会自行运行 Rust CLI、建立工作副本并验证结果；你不需要打开终端或手动导入文件。

Agent 使用仓库内的 Rust CLI：

```bash
cargo run --quiet --locked --manifest-path rust/quadro-cli/Cargo.toml -- --help
```

该 CLI 可以检查完整 JSON 或 QDF 文件，并移动一个或多个相连组件：

```bash
cargo run --quiet --locked --manifest-path rust/quadro-cli/Cargo.toml -- inspect A0128.qdf --brief
cargo run --quiet --locked --manifest-path rust/quadro-cli/Cargo.toml -- move design.json \
  --ids "t_1,c_2" --by "10,0,0" --out work.json
```

`--by` 是以厘米为单位的 `x,y,z` 位移。`move` 始终输出 JSON，避免丢失面板、滑梯、拐角和吊桥。文件修改命令包括 `inspect`、`move`、`add-tube`、`delete`、`delete-connectors` 和 `apply`。仓库内 Skill 位于 [`.agents/skills/quadro-designer/SKILL.md`](.agents/skills/quadro-designer/SKILL.md)。

后续修改直接写回同一个工作文件；一次请求包含多组移动时，可以合并为一次原子写入：

```bash
cargo run --quiet --locked --manifest-path rust/quadro-cli/Cargo.toml -- move work.json \
  --ids "t_1,c_2" --by "0,0,10" --in-place
cargo run --quiet --locked --manifest-path rust/quadro-cli/Cargo.toml -- apply work.json \
  --operations '[{"ids":["t_1","c_2"],"by":[0,0,10]},{"ids":["t_3"],"by":[10,0,0]}]' \
  --in-place
```

静态 Rust 浏览器包不包含本地预览服务或后台进程。旧版 Vite 实时预览仅作为开发和行为对照工具保留，不属于 Rust 产品交付。Rust CLI 会拒绝 `--preview`，`preview --status` 会明确报告当前没有预览运行。

## 项目结构

```
src/
  components/
    Scene.tsx        # 3D 画布、相机、网格、缩放
    Tube.tsx         # 直管与弯管
    Connector.tsx    # 接头 + 添加管子的方向箭头
    Corner.tsx       # 45° 拐角件
    Panel.tsx        # 面板（实心/玻璃/网/攀爬/镜面/彩虹/蹦床）
    Slide.tsx        # 滑梯
    Bridge.tsx       # 下垂的木板吊桥
    MoveControls.tsx # 多选整体移动控件
    MarqueeSelectionController.tsx # 鼠标 / 触摸框选控制器
    TransformPreview.tsx # 非破坏式拖动预览
    LivePreviewBridge.tsx # 本地文件只读预览客户端
    Toolbar.tsx      # 左侧工具栏（颜色、长度、编辑、文件）
    PartsList.tsx    # 实时零件清单（点击可高亮）
    FileSync.tsx     # 基于文件系统访问 API 的自动保存
  store/designStore.tsx   # 状态管理（Context + useReducer）
  utils/
    types.ts         # 类型与几何辅助函数
    qdfParser.ts     # .qdf 导入 / 导出
    designOperations.ts # 选择移动闭包与坐标平移
  i18n.tsx           # 中英翻译 + 语言 Provider
scripts/
  quadro.ts          # 旧版 Oracle 文件 CLI
  quadro-runner.mjs  # 旧版 Node 缓存入口
  previewPlugin.ts   # 旧版 Vite 开发预览端点
  previewProcess.ts  # 旧版开发预览生命周期
rust/
  quadro-core/       # 已验证的几何、QDF 与整体移动原语
  quadro-domain/     # 已验证的编辑器 reducer 与历史
  quadro-engine/     # 浏览器共享的纯 Rust reducer
  quadro-web/        # egui + wgpu 浏览器/WASM 前端
  quadro-cli/        # Rust CLI 与 Agent 文件接口
e2e/
  designer.spec.ts   # Playwright 指针、触摸、相机、吸附与历史测试
playwright.config.ts
```

## 关于 QDF 格式

`.qdf` 是 QUADRO 的纯文本设计格式（`tube2{…}`、`connector3{…}`、`material3{…}`）。
示例见 [`A0128.qdf`](A0128.qdf)（一个攀爬金字塔）。QDF 导出仅支持标准件，
弯管、面板、滑梯、吊桥会被丢弃 —— 想完整保留请用 **导出 JSON**。

## 许可证

[MIT](LICENSE)。QUADRO 为其各自所有者的商标；本项目为非官方、社区构建的工具，与 QUADRO 品牌无关联。
