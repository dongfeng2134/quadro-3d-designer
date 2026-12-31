---
name: quadro-designer
description: Inspect and edit QUADRO 3D Designer local design files by running the repository Rust CLI on the user's behalf. Use when the user asks to change a design; do not use it to edit an already-open browser canvas.
---

# QUADRO Designer

Operate the repository Rust CLI yourself from the repository root. The user should only describe the file and desired change; do not ask them to run terminal commands or import a file. Run:

```bash
cargo run --quiet --locked --manifest-path rust/quadro-cli/Cargo.toml -- <command>
```

The CLI reads Design JSON and QUADRO QDF files. Mutations write Design JSON so panels, slides, corners, and bridges are preserved. It does not start the product browser or a local preview server.

## Edit workflow

1. Identify the input file. If the user did not provide a path and it cannot be inferred safely, ask for the file. Use IDs already returned earlier in the conversation without inspecting again. Otherwise run the compact lookup once:

   ```bash
   cargo run --quiet --locked --manifest-path rust/quadro-cli/Cargo.toml -- inspect path/to/design.json --brief
   ```

   Treat IDs printed by this command as the source of truth. Do not guess IDs.

2. Perform the request as one mutation command. Unless the user explicitly asked to modify the source in place, use `--out` on the first mutation to create a JSON working copy without touching the source:

   ```bash
   cargo run --quiet --locked --manifest-path rust/quadro-cli/Cargo.toml -- move path/to/design.json \
     --ids t_1,c_2 \
     --by 0,0,10 \
     --out path/to/work.json
   ```

   `--by` is a world-axis delta in centimeters (`x,y,z`). Selecting any frame part expands to its connected assembly; disconnected selected assemblies move by the same delta.

   When one request contains multiple move groups, combine them into a single atomic command:

   ```bash
   cargo run --quiet --locked --manifest-path rust/quadro-cli/Cargo.toml -- apply path/to/work.json \
     --operations '[{"ids":["t_1","c_2"],"by":[0,0,10]},{"ids":["t_3"],"by":[10,0,0]}]' \
     --in-place
   ```

   For the other supported mutations, use `add-tube`, `delete`, or `delete-connectors` with their typed flags from `--help`. Use `--in-place` only on an existing Design JSON working copy.

3. Use the mutation command's JSON result as verification. A successful file mutation contains the output path, affected IDs where applicable, and post-write part counts. Do not run a second mutation merely to “verify”; inspect again only when the result is missing or the user asks for an independent audit.

4. For a later request in the same conversation, reuse IDs and the same working path. Apply later moves to the working copy with `--in-place`:

   ```bash
   cargo run --quiet --locked --manifest-path rust/quadro-cli/Cargo.toml -- move path/to/work.json \
     --ids t_1 --by 0,0,5 --in-place
   ```

## Constraints

- `move` always writes JSON because QDF export drops panels, slides, corners, and bridges. Never rename its output to `.qdf`.
- `--in-place` is valid only for Design JSON. Use a working copy so the original design remains recoverable.
- If an ID is unknown, stop and inspect again instead of retrying with a guessed ID.
- The Rust product package has no local preview server or detached preview process. Do not pass `--preview` or promise `preview --status` synchronization. The legacy Vite preview remains development-only reference tooling.
- This Skill edits design files; it does not automate an already-open browser canvas. Use a browser-control interface for an explicit request to operate the live UI.
