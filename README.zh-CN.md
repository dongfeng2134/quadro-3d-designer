# QUADRO 3D 设计器

[English](./README.md)

# 1. 概述

QUADRO 3D 设计器是用于设计 QUADRO 攀爬架的浏览器应用。用户可以创建和编辑
攀爬架结构、管理相连的组件、查看零件清单，并导入或导出设计文件。

编辑器使用 Rust 实现。浏览器应用编译为 WebAssembly，以平台无关的静态包交付。
独立的 Rust CLI 为脚本和 Agent 提供确定性的文件操作。浏览器应用不需要应用
服务器、数据库、账号系统或原生桌面外壳。

# 2. 功能

## 2.1 结构设计

- 在三维网格上创建直管和连接件。
- 添加弯管、45° 拐角、面板、滑梯和下挂桥。
- 选择管子颜色、管子长度和面板材质样式。
- 将放置位置和整体移动吸附到 10 cm 网格。
- 在保留连接关系和对象引用的前提下编辑或删除对象。

## 2.2 选择与移动

- 单击选择一个对象，使用键盘修饰键选择多个对象，或拖动框选一个区域。
- 在触屏布局中选择对象并执行累加框选和拖动。
- 在视口和零件清单中同步高亮当前选择。
- 使用 X、Y、Z 三轴操作柄整体移动选中的组件。
- 关闭吸附后使用自由移动。
- 通过快捷键和工具栏撤销或重做编辑。

## 2.3 视图与界面

- 围绕目标旋转、平移和缩放三维相机。
- 在视口中显示管子、面板、滑梯、拐角、桥、网格和连接件。
- 显示连接件方向箭头，并反馈悬停与选择状态。
- 提供一致的桌面和移动端布局，包括适合触控的控件尺寸。
- 支持中英文切换。
- 支持键盘操作，并为画布绘制控件提供无障碍镜像。

## 2.4 零件清单

- 按长度、颜色、数量和对象 ID 汇总管子。
- 按连接件类型和可用方向汇总连接件。
- 按尺寸、材质和数量汇总面板。
- 让清单与选择和编辑状态保持同步。

## 2.5 文件与持久化

- 导入和导出 Design JSON，并保留受支持的对象字段。
- 导入和导出 QUADRO QDF，并明确处理 QDF 无法表达的对象类型。
- 通过浏览器文件选择器打开文件，通过浏览器下载功能保存文件。
- 使用浏览器本地存储恢复当前设计。
- 以只读预览方式打开设计，不覆盖已保存的数据。

## 2.6 自动化

- 使用 `quadro` CLI 检查、移动、添加、删除和批量编辑设计。
- 读取 Design JSON 和 QUADRO QDF，输出经过校验的 Design JSON。
- 使用仓库内置的 Agent 技能：
  [`.agents/skills/quadro-designer/SKILL.md`](./.agents/skills/quadro-designer/SKILL.md)。

# 3. 整体架构

## 3.1 分层设计

```mermaid
flowchart TD
    Browser["浏览器界面：DOM、指针、触控、键盘"] --> Web["quadro-web<br/>egui 界面 + 浏览器 API"]
    Web --> Engine["quadro-engine<br/>领域门面"]
    Engine --> Domain["quadro-domain<br/>action、reducer、历史记录"]
    Domain --> Core["quadro-core<br/>几何、选择、吸附、QDF"]
    Web --> Core
    Web --> Viewport["wgpu + WGSL 三维视口"]
    CLI["quadro-cli<br/>文件操作"] --> Core
    UITests["quadro-ui-tests<br/>浏览器回归"] --> Dist["WASM 静态包"]
    Xtask["xtask<br/>静态包构建器"] --> Dist
```

各层之间的依赖方向是固定的：

- `quadro-core` 提供纯 Rust 的几何、选择、吸附和文件格式能力。它不依赖渲染器
  或界面，可编译到原生 Rust 和 WebAssembly，同时被浏览器和 CLI 使用。
- `quadro-domain` 管理编辑状态转换、对象生命周期和撤销重做历史。它依赖
  `quadro-core`，不包含界面或平台 I/O。
- `quadro-engine` 为浏览器前端提供精简的领域层入口。
- `quadro-web` 负责浏览器边界，包括 egui 控件、浏览器文件和存储 API、响应式
  布局以及自定义 GPU 视口。
- `quadro-cli` 不依赖浏览器运行时，直接在 Design JSON 文件上执行几何和选择
  操作。

这种分层保证几何和状态逻辑可以在原生 Rust 中复用和测试，同时将
WebAssembly、浏览器 API 和 GPU 集成集中在浏览器 crate 内。

## 3.2 浏览器运行时

HTML 页面加载 Rust WebAssembly 模块，并提供画布。编辑器界面和响应式布局使用
`eframe`/`egui`；中央三维视图使用自定义 `wgpu` 渲染管线和 WGSL 着色器。运行
时优先使用 WebGPU，不可用时回退到 WebGL2。

用户输入会转换为编辑器 action。领域层 reducer 校验并执行 action、记录历史，
然后生成新的设计状态。几何和场景构建器从新状态生成网格。浏览器层负责导入、
导出、下载、文件选择和本地存储自动保存。

最终应用是不包含产品后端的静态目录。测试只会在运行期间启动临时静态 HTTP
服务器来加载 WebAssembly 模块。

## 3.3 CLI 与 Agent 接口

CLI 是原生 Rust 可执行程序。它复用核心几何和文件逻辑，但不启动界面或服务器。
命令读取文件、解析稳定对象 ID、执行操作，并将 Design JSON 输出到终端或写入
指定路径。

Agent 技能规定了安全的编辑流程：先读取稳定的对象 ID，默认写入工作副本，校验
每条命令，并保留 Design JSON 支持的对象字段。

## 3.4 构建与验证

所有 Rust crate 属于 `rust/Cargo.toml` 定义的 workspace。workspace 的 package
配置是应用版本、edition 和最低 Rust 版本的唯一来源；workspace 也使用唯一的
`rust/Cargo.lock`。

`quadro-xtask` 使用匹配版本的 `wasm-bindgen-cli` 构建 WASM，并生成
`rust/quadro-web/dist/`。`quadro-ui-tests` 在真实浏览器中驱动打包后的应用，
不依赖前端内部实现。

# 4. 入门指南

## 4.1 目录结构

```text
.
├── .agents/
│   └── skills/quadro-designer/  Agent 工作流和 CLI 使用规则
├── .github/workflows/           CI 与发布流水线
├── rust/
│   ├── Cargo.toml               workspace 的唯一版本和构建配置
│   ├── Cargo.lock               唯一的依赖锁文件
│   ├── quadro-core/             几何、选择、吸附和 QDF
│   ├── quadro-domain/           reducer、历史和对象生命周期
│   ├── quadro-engine/           浏览器使用的领域门面
│   ├── quadro-web/              egui 界面、wgpu 视口和 WASM 入口
│   ├── quadro-cli/              无界面文件操作 CLI
│   ├── quadro-ui-tests/         浏览器自动化和图片比较
│   └── xtask/                   静态包构建和统一测试入口
├── tests/ui/
│   ├── baseline/                固定的视觉与状态参考
│   └── fixtures/                Design JSON 和 QDF 测试数据
├── AGENTS.md                    Coding Agent 开发指南
├── README.md
├── README.zh-CN.md
└── LICENSE
```

## 4.2 环境准备

- Git。
- Rust 1.98 或更新版本。
- `wasm32-unknown-unknown` Rust 目标。
- 0.2.130 版 `wasm-bindgen-cli`。
- 浏览器回归所需的 Chromium、Firefox 和 WebKit。可以使用 Rust 的
  `ferridriver-cli` 安装。

开发和测试工具链不需要 Node.js、pnpm、JavaScript 测试运行器或 Python。

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cargo install ferridriver-cli --version 0.9.0 --locked
ferridriver install chromium firefox webkit
```

## 4.3 构建浏览器包

在仓库根目录执行：

```sh
cargo run --locked --manifest-path rust/xtask/Cargo.toml -- build
```

构建会生成自包含的静态包：

```text
rust/quadro-web/dist/
```

该目录包含 HTML 入口、生成的 JavaScript 加载器、WebAssembly 模块、加载器片段
和站点图标。

## 4.4 本地运行

使用 Rust 测试/服务程序，通过本机 HTTP 提供构建后的静态包：

```sh
cargo run --locked --manifest-path rust/quadro-ui-tests/Cargo.toml -- serve
```

在浏览器中打开命令输出的地址。静态包应通过 HTTP 提供，不要直接使用 `file://`
打开，因为浏览器会限制本地文件加载 WebAssembly 模块。

## 4.5 使用 CLI

检查设计文件：

```sh
cargo run --locked --manifest-path rust/quadro-cli/Cargo.toml -- \
  inspect tests/ui/fixtures/a0128.qdf --brief
```

将选中对象移动到新的工作文件：

```sh
cargo run --locked --manifest-path rust/quadro-cli/Cargo.toml -- \
  move design.json --ids "t_1,c_2" --by "10,0,0" --out work.json
```

CLI 支持 `inspect`、`move`、`add-tube`、`delete`、`delete-connectors` 和
`apply`。修改命令可以通过标准输出返回 JSON、写入 `--out`，或使用
`--in-place` 更新 Design JSON。

## 4.6 发布产物

推送 `v<workspace-version>` 格式的 tag 时，CI 会执行完整验证并创建 GitHub
Release：

- 一份平台无关的浏览器包：
  `quadro-web-v<version>.tar.gz`；
- Linux x86_64、Linux ARM64、Windows x86_64、macOS x86_64 和 macOS Apple
  Silicon 的原生 CLI 包；
- `SHA256SUMS.txt`。

tag 必须与 `rust/Cargo.toml` 中的 `workspace.package.version` 一致。

# 5. 测试与 CI

## 5.1 本地验证

完整验证入口：

```sh
cargo run --locked --manifest-path rust/xtask/Cargo.toml -- test
```

它会执行：

- 所有 Rust crate 的格式检查；
- 本机目标和 WASM 目标的 Clippy，并将警告视为错误；
- Rust 单元测试和集成测试；
- 3,779 条 core 用例和 258 条 domain 用例；
- 重新构建浏览器静态包；
- Chromium、Firefox 和 WebKit 浏览器套件；
- 选择、整体移动、键盘、触控、文件操作、持久化、导出、无障碍、响应式布局和
  视觉比较；
- WebGL2 回退验证。

## 5.2 持续集成

每次分支 push 和 pull request 都会执行：

- 格式检查、本机与 WASM Clippy，以及针对 workspace 锁文件的 `cargo audit`；
- Linux、Windows 和 macOS 上的原生单元与集成测试；
- Windows 上的完整浏览器功能矩阵。

托管 runner 使用软件渲染，像素不会与固定的硬件渲染参考截图完全一致。因此完整的
`test` 入口仍包含视觉比较，供本机或具备 GPU 的环境执行；CI 执行
`test-functional`，仍覆盖可见控件、指针和触控输入、reducer 集成、持久化、导出、
WebGL2 回退、连接件视觉状态以及 Chromium/Firefox/WebKit 三个浏览器引擎。

发布流水线会复用同一套验证，通过后再构建和发布各平台产物。

# 6. 已知验证边界

桌面 Chromium、Firefox 和 WebKit 已自动化。iOS Safari 和实体 Android 设备上的
行为仍需真机验证。GPU 驱动和浏览器版本也可能让图片比较出现少量光栅化差异。

# 7. 贡献

修改应保持架构中定义的依赖方向，使用唯一的 workspace 版本，并在行为所属的层
补充测试。界面修改除截图外还应增加或更新浏览器行为断言和视觉覆盖。

提交 pull request 前，请运行完整的本地验证。

# 8. 许可证

MIT，详见 [LICENSE](./LICENSE)。
