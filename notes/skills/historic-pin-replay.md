# Capturing New Historic Pin Replay Tests

Short guide for capturing ground-truth `(document, pin, input -> output)` replay fixtures under `src/formats/dcstring/tests/fixtures/historic_pin_replay/`. See `src/formats/dcstring/tests/fixtures/historic_pin_replay/README.md` for full schema details and historical timeline.

## Fixture Layout

Each snapshot lives in its own directory, automatically discovered by `src/formats/dcstring/tests/validated_pin_replay.rs`:

```text
src/formats/dcstring/tests/fixtures/historic_pin_replay/
  <YYYY>/
    <YYYYMMDD>_<short_commit>/
      <case_name>/
        document.dcmm    # DcMixed2 document pinned via Dc 641 (or Dc 1938 / Dc 2608)
        input.dcmm       # DcMixed2 program input (21-byte header only for zero-input cases)
        output.dcmm      # Exact DcMixed2 output (omit only when expected_error_substring is set)
        snapshot.json    # Case metadata (name, commit, commit_short, commit_date, pin, evaluation_mode, ...)
```

- `<short_commit>` is the 9-character Git commit prefix.
- Binary (`l/u8`) inputs and outputs are still `.dcmm` files, wrapping raw non-UTF-8 bytes in `Dc 203 "Begin encapsulated binary data"` `TYPE_BINARY` chunks.
- Never alter or remove existing committed fixture directories—add new snapshot folders forward so historical pins stay covered.

## Capturing & Verifying with `scripts/historic-pins/generate_replay_test_cases`

1. **Add a probe if capturing a new commit epoch**:
   - Edit `scripts/historic-pins/probes_recent.sh` (or `probes_early.sh` for pre-`be91a316e` commits) to define the case(s) for the commit's short SHA. Try to choose things that are likely fragile, unique, or otherwise interesting to test.
2. **Generate fixtures in an isolated clone**:
   ```bash
   ./scripts/historic-pins/generate_replay_test_cases --offline --commits <short_sha>
   ```
   Pass `--work-dir <dir>` to reuse the isolated Git clone and Cargo build cache across runs, or omit `--commits` to run all configured commits (including `HEAD` / `--current-commit <40-char-sha>`).
3. **Verify byte-for-byte parity without modifying the working tree**:
   ```bash
   ./scripts/historic-pins/generate_replay_test_cases --offline --verify-only --commits <short_sha>
   ```
4. **Run the integration test suite** (verifies replay under both `DcWasmExecutionBackend::Auto` and `DcWasmExecutionBackend::ForceTinyWasm`):
   ```bash
   cargo test -p ctb-formats-dcstring --test validated_pin_replay
   ```
   For `snapshot.json`, set `shared_case_id` when sharing an identical case across commits, `path2_in_graph_narrowing: true` to test `Dc 2608 "Convert Dc string to WASM"` without an outer `Dc 1938 "Resolve to pin"` wrapper, and `expected_error_substring` (omitting `output.dcmm`) only for authentically broken historic pins.
