# quadro-domain

Pure-Rust QUADRO editor reducer, history, object creation, deletion,
selection, material edits and connected-assembly operations.

## Verify

```sh
cargo test --manifest-path rust/quadro-domain/Cargo.toml
```

`tests/recorded_cases.rs` replays 258 frozen state-transition cases through
the Rust reducer. Object IDs use the process clock in production; deterministic
ID cases pass an explicit seed to the reducer.
