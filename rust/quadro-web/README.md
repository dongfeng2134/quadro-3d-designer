# quadro-web

Browser-only Rust/WASM frontend for QUADRO 3D Designer.

The HTML shell loads the wasm-bindgen entry and provides a canvas. UI and
layout are implemented with eframe/egui; the central viewport uses a custom
wgpu render pipeline and WGSL shader. Editor state comes from `quadro-engine`;
file formats and geometry come from `quadro-core`.

## Build

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cargo run --manifest-path ../xtask/Cargo.toml -- build
```

The static package is written to `dist/`. Serve it over HTTP for WebAssembly
module loading with the Rust test/serve binary:

```powershell
cargo run --manifest-path ../quadro-ui-tests/Cargo.toml -- serve
```

Open the URL printed by the command.

## Verify

```powershell
cargo run --manifest-path ../xtask/Cargo.toml -- test
```

This runs WASM clippy, Rust unit/integration tests, the browser package build,
and the pure-Rust browser suites. `browsers` covers Chromium, Firefox and
WebKit; `webgl` forces the WebGL2 path by disabling WebGPU.
