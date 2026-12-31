# QUADRO 3D 设计器

[English](./README.md)

浏览器专用、Rust/WASM 实现的 QUADRO 攀爬架设计器。界面与 3D 视口全部由
Rust 实现；静态产品包不包含 React、Three.js、Vite、Tauri、原生窗口、安装器
或产品本地服务。

## 功能

- 网格化管子/连接件编辑、撤销重做和 10 cm 吸附
- 多选、框选、触屏选择和各世界轴整体移动
- 弯管、45° 拐角、面板、滑梯、下垂吊桥和零件清单
- 完整保真 JSON 与 QUADRO QDF 导入导出
- 浏览器文件 API、本地持久化、中英文界面和响应式布局
- 纯 Rust 文件 CLI 与 Agent skill

## 架构

```text
rust/
  quadro-core/     几何、QDF、选择与吸附
  quadro-domain/   reducer、历史记录和对象生命周期
  quadro-engine/   浏览器与工具共享的纯 Rust domain 门面
  quadro-web/      egui UI、wgpu/WGSL 视口和 WASM 入口
  quadro-cli/      检查、移动、新增、删除和原子 apply 命令
  xtask/           静态浏览器包构建器
  quadro-ui-tests/ 纯 Rust 真实浏览器自动化、断言和图片比较
tests/ui/          固定参考截图、状态和 QDF/rich 测试数据
```

旧 React/TypeScript/Three.js 实现不在当前分支中。core/domain 的行为记录保存在
各自的 `cases.jsonl`，由 `cargo test` 直接通过 Rust API 回放。
所有 Rust 包都属于 `rust/Cargo.toml` workspace，应用版本只在其中的
`workspace.package.version` 维护。

## 构建

依赖：Rust 1.98 或更新版本、`wasm32-unknown-unknown` 目标、0.2.130 版
`wasm-bindgen-cli`，以及 UI 回归需要的浏览器二进制。不需要 Node.js、pnpm、
JavaScript 测试运行器或 Python。

```sh
cargo run --manifest-path rust/xtask/Cargo.toml -- build
cargo run --manifest-path rust/quadro-ui-tests/Cargo.toml -- serve
```

打开 Rust 静态服务打印的地址。最终静态交付物位于 `rust/quadro-web/dist/`。

## 测试

```sh
cargo run --manifest-path rust/xtask/Cargo.toml -- test
```

`test` 命令执行格式检查、本机与 WASM clippy、全部 Rust 单元/集成测试（含 core 的
3,779 条及 domain 的 258 条记录用例），随后构建静态包、启动 Rust HTTP 服务并
依次执行全部浏览器回归：

- 可见画布控件、文件流、创建/编辑、零件清单、移动端和 DPR
- reducer 集成、持久化和只读预览
- 框选、gizmo、吸附、相机和自动保存
- 触控、键盘快捷键、错误导入、刷新恢复和导出内容
- WebGL2 回退、Chromium/Firefox/WebKit 和六个视觉场景

浏览器回归完全通过 Rust 的 `ferridriver` 执行。若机器尚无浏览器二进制，可用
Rust CLI 安装：

```sh
cargo install ferridriver-cli
ferridriver install chromium firefox webkit
```

## CI 与发布

每次分支 push 和 pull request 都会执行格式检查、本机与 WASM Clippy、锁定依赖
安全审计、Linux/Windows/macOS 原生单元与集成测试，以及 Linux 上的
Chromium/Firefox/WebKit 完整浏览器回归。

推送 `v<包版本>` 格式的 tag 时，会先执行同一套完整门禁，再构建平台无关的浏览器
静态包和以下 CLI 二进制：

- Linux x86_64 与 ARM64；
- Windows x86_64；
- macOS x86_64 与 Apple Silicon。

工作流会发布一份平台无关的 `quadro-web-v<version>.tar.gz`、按平台拆分的 CLI
归档和 `SHA256SUMS.txt` 到 GitHub Release。tag 版本必须与 `rust/Cargo.toml`
中唯一的 workspace 版本一致。

## CLI

```sh
cargo run --manifest-path rust/quadro-cli/Cargo.toml -- inspect \
  tests/ui/fixtures/a0128.qdf --brief
cargo run --manifest-path rust/quadro-cli/Cargo.toml -- move design.json \
  --ids "t_1,c_2" --by "10,0,0" --out work.json
```

文件 CLI 支持 `inspect`、`move`、`add-tube`、`delete`、`delete-connectors`
和原子 `apply`。Agent 使用说明见
[`.agents/skills/quadro-designer/SKILL.md`](.agents/skills/quadro-designer/SKILL.md)。

## 已知验证边界

桌面 Chromium、Firefox、WebKit 已自动化；iOS Safari 和实体 Android GPU
仍需真机验证。详见 [`rust/KNOWN_ISSUES.md`](rust/KNOWN_ISSUES.md)。
