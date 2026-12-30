# quadro-web

Browser-only Rust/WASM frontend for QUADRO 3D Designer.

The HTML shell loads the wasm-bindgen entry and provides a canvas. UI and
layout are implemented with eframe/egui; the central viewport uses a custom
wgpu render pipeline and WGSL shader. Editor state comes from `quadro-engine`;
file formats and geometry come from `quadro-core`.

## Build

```powershell
rustup target add wasm32-unknown-unknown
pnpm install
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cargo run --manifest-path ../xtask/Cargo.toml -- build
```

The static package is written to `dist/`. Serve it over HTTP for WebAssembly
module loading:

```powershell
python -m http.server 8000 --directory dist --bind 127.0.0.1
```

Open `http://127.0.0.1:8000/`.

## Verify

```powershell
cargo test --lib
cargo clippy --target wasm32-unknown-unknown --all-targets -- -D warnings
```

From the repository root, run the static-browser suites described in
`tests/ui/README.md` against the server. `rust-browsers.mjs` checks Chromium,
Firefox and Playwright WebKit; `rust-webgl.mjs` forces the WebGL2 path by
disabling WebGPU.
