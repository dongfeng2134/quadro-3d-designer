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
- **本地文件实时预览** —— 监听 JSON 设计文件；CLI 更新后页面自动刷新，同时保留当前相机视角。
- **导入 / 导出** —— 读写 QUADRO 的 `.qdf` 格式，另有完整保真的 JSON 导入 / 导出。可选自动保存到本地文件（Chromium 浏览器）。
- **中英双语界面** —— 根据浏览器语言自动检测，一键切换。
- **支持触屏设备** —— 平板与手机自适应布局。

## 技术栈

- [React 19](https://react.dev/) + [TypeScript](https://www.typescriptlang.org/)
- [Three.js](https://threejs.org/)（[@react-three/fiber](https://github.com/pmndrs/react-three-fiber) + [@react-three/drei](https://github.com/pmndrs/drei)）
- [Vite 7](https://vite.dev/) + [Tailwind CSS v4](https://tailwindcss.com/)

## 本地开发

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

正常使用时，你只需要用文字说明想改什么，并通过 `$quadro-designer` 调用 Skill。Agent 会自行运行 CLI、建立工作副本、维护后台预览并验证每次更新；你不需要打开终端或手动导入文件。

Agent 内部使用 `node scripts/quadro-runner.mjs`：首次运行会在 `node_modules/.cache` 中构建并缓存普通 JavaScript CLI，后续直接由 Node 执行，绕过 `pnpm` 和 `tsx` 的启动开销。下面的 `pnpm --silent quadro` 是等价的手动排查入口。

底层命令行工具可以检查完整 JSON 或 QDF 文件，并移动一个或多个相连组件：

```bash
pnpm --silent quadro inspect A0128.qdf --brief
pnpm --silent quadro move design.json --ids "t_1,c_2" --by "10,0,0" --out work.json --preview
```

`--by` 是以厘米为单位的 `x,y,z` 位移。`move` 始终输出 JSON，避免丢失面板、滑梯、拐角和吊桥。仓库内 Skill 位于 [`.agents/skills/quadro-designer/SKILL.md`](.agents/skills/quadro-designer/SKILL.md)。

`--preview` 会把启动或复用预览、写入文件和确认版本更新合并到同一条命令。返回结果直接包含页面观察到的 revision、URL、`movedIds` 和写入后的零件数量，因此 Agent 不必再单独执行状态查询和修改后的检查命令。

后续修改直接写回同一个工作文件；一次请求包含多组移动时，可以合并为一次原子写入：

```bash
pnpm --silent quadro move work.json --ids "t_1,c_2" --by "0,0,10" --in-place --preview
pnpm --silent quadro apply work.json \
  --operations '[{"ids":["t_1","c_2"],"by":[0,0,10]},{"ids":["t_3"],"by":[10,0,0]}]' \
  --in-place --preview
```

后台进程不会随着启动命令的终端退出，会自动打开浏览器并持续监听同一个文件。`preview --background`、`preview --status` 和 `preview --stop` 仍用于纯查看、故障恢复和清理：

```bash
pnpm --silent quadro preview work.json --background
pnpm --silent quadro preview --status
pnpm --silent quadro preview --stop
```

预览是绑定在 `127.0.0.1` 的只读视图：浏览器不会回写，CLI 始终是唯一写入方。文件更新后，页面会保留相机位置和仍然有效的选择状态。复用已有预览可以避免再次启动 Vite。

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
  quadro.ts          # 离线文件 CLI
  quadro-runner.mjs  # Agent 使用的 Node 缓存快入口
  previewPlugin.ts   # Vite 文件监听与只读预览端点
  previewProcess.ts  # 后台预览生命周期、状态检查与停止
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
