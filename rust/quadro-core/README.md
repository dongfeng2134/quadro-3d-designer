# quadro-core

Pure-Rust QUADRO geometry, QDF import/export, selection and snapping
primitives used by the browser frontend and CLI.

## Verify

```sh
cargo test --manifest-path rust/quadro-core/Cargo.toml
```

`tests/recorded_cases.rs` replays 3,779 frozen behavior cases through the Rust
API. The production crate has no Node, N-API or wasm-bindgen export surface;
`js.rs` is the in-tree implementation of the JavaScript number semantics the
recorded behavior depends on.
