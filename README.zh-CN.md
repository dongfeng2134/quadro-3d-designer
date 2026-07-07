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
```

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
    Toolbar.tsx      # 左侧工具栏（颜色、长度、编辑、文件）
    PartsList.tsx    # 实时零件清单（点击可高亮）
    FileSync.tsx     # 基于文件系统访问 API 的自动保存
  store/designStore.tsx   # 状态管理（Context + useReducer）
  utils/
    types.ts         # 类型与几何辅助函数
    qdfParser.ts     # .qdf 导入 / 导出
  i18n.tsx           # 中英翻译 + 语言 Provider
```

## 关于 QDF 格式

`.qdf` 是 QUADRO 的纯文本设计格式（`tube2{…}`、`connector3{…}`、`material3{…}`）。
示例见 [`A0128.qdf`](A0128.qdf)（一个攀爬金字塔）。QDF 导出仅支持标准件，
弯管、面板、滑梯、吊桥会被丢弃 —— 想完整保留请用 **导出 JSON**。

## 许可证

[MIT](LICENSE)。QUADRO 为其各自所有者的商标；本项目为非官方、社区构建的工具，与 QUADRO 品牌无关联。
