# quadro-ui-tests

Pure-Rust browser regression runner for the browser-only QUADRO frontend.

- `ferridriver` drives Chromium, Firefox and WebKit without Node or Playwright
- `chromiumoxide` sends native CDP touch sequences
- the `image` crate performs screenshot and region comparisons
- an in-process Tokio HTTP server serves `../quadro-web/dist/`

Run every suite:

```sh
cargo run --manifest-path rust/quadro-ui-tests/Cargo.toml -- all
```

Run every behavioral suite without the fixed-renderer screenshot comparison:

```sh
cargo run --manifest-path rust/quadro-ui-tests/Cargo.toml -- functional
```

Run one suite (`visible`, `operations`, `regressions`, `interactions`,
`touch`, `parity`, `connector-visual`, `webgl`, `browsers`) by passing its name.
Pass `serve` to keep the Rust static server running for manual inspection.

Browser binaries are external prerequisites. `ferridriver-cli` can install
them without Node:

```sh
cargo install ferridriver-cli
ferridriver install chromium firefox webkit
```

Set `QUADRO_CHROMIUM` to override the Chromium executable used by the native
touch suite.
