---
name: quadro-designer
description: Inspect, edit, and visually preview QUADRO 3D Designer local design files by running the repository CLI and preview workflow on the user's behalf. Use when the user asks to change or view a design; do not use it to edit an already-open browser canvas.
---

# QUADRO Designer

Operate the repository CLI yourself from the repository root. The user should only describe the file and desired change; do not ask them to run terminal commands, start a server, or import a file. Use `node scripts/quadro-runner.mjs` for every command: it runs the cached plain-JavaScript CLI without `pnpm` or `tsx` startup overhead. A detached preview survives the command that started it, and the CLI remains the only writer.

## Required visual workflow

Use this workflow for every request to change a design or view a local design file. Skip the browser only when the user explicitly asks for no preview.

1. Identify the input file. If the user did not provide a path and it cannot be inferred safely, ask for the file. Use IDs already returned earlier in the conversation without inspecting again. Otherwise run the compact lookup once:

   ```bash
   node scripts/quadro-runner.mjs inspect path/to/design.json --brief
   ```

   Treat IDs printed by this command as the source of truth. Do not guess IDs.

2. Perform the request as one mutation command. Unless the user explicitly asked to modify the source in place, use `--out` on the first mutation to create the JSON working copy without touching the source. `--preview` starts or reuses the detached browser view and waits for the new revision in the same command:

   ```bash
   node scripts/quadro-runner.mjs move path/to/design.json \
     --ids t_1,c_2 \
     --by 0,0,10 \
     --out path/to/work.json \
     --preview
   ```

   `--by` is a world-axis delta in centimeters (`x,y,z`). Selecting any frame part expands to its connected assembly; disconnected selected assemblies move by the same delta. The browser refreshes automatically while preserving the camera.

   When one request contains multiple move groups, combine them into a single atomic command:

   ```bash
   node scripts/quadro-runner.mjs apply path/to/work.json \
     --operations '[{"ids":["t_1","c_2"],"by":[0,0,10]},{"ids":["t_3"],"by":[10,0,0]}]' \
     --in-place \
     --preview
   ```

3. Use the mutation command's result as verification. A successful result contains the output file, `movedIds`, post-write part counts, and `preview.synchronized: true` with the observed revision and URL. Do not call separate `inspect`, `preview --status`, or another move after a successful synchronized result.

   The command opens the browser when starting or reusing a preview. If no visible window appears, open the returned `url` in a headed browser using an available browser tool. Do not finish by merely printing the URL. If the mutation is not synchronized, diagnose with `preview --status` before reporting completion.

4. For a later user request in the same conversation, reuse IDs and the same working path. Use the same one-command pattern on that file:

   ```bash
   node scripts/quadro-runner.mjs move path/to/work.json --ids t_1 --by 0,0,5 --in-place --preview
   ```

   Returned `preview.reused: true` confirms the existing detached preview was reused. A different output/preview file replaces the previous preview. Use the same runner with `preview <file> --background`, `preview --status`, and `preview --stop` only for view-only requests, recovery, or cleanup; do not insert them into the normal edit loop.

## Constraints

- `move` always writes JSON because QDF export drops panels, slides, corners, and bridges. Never rename its output to `.qdf`.
- `--in-place` is valid only for Design JSON. Use a working copy so the original design remains recoverable.
- If an ID is unknown, stop and inspect again instead of retrying with a guessed ID.
- Browser preview is read-only by design. Do not try to edit, delete, import, or move parts in that page; those actions are blocked to prevent concurrent writers.
- If the user asks to manipulate a live canvas or automate browser clicks, use a browser-control interface instead; preview observes files and opens a visible viewer, but does not mutate through the canvas.
