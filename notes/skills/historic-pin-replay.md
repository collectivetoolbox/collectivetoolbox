# Capturing New Historic Pin Replay Tests

Short guide for capturing ground-truth `(document, pin, input -> output)` replay fixtures under `src/formats/dcstring/tests/fixtures/historic_pin_replay/`. See `src/formats/dcstring/tests/fixtures/historic_pin_replay/README.md` for full schema details and historical timeline.

## Cadence & Scope Policy

- **1 fixture per week is a minimum, not a limit**: `./lint` (`ctb-lint`) and `validated_pin_replay.rs` strictly fail if `HEAD`'s commit date is `> 7` days newer than the latest captured pin snapshot or if any consecutive pair of snapshots has a gap `> 7` days.
- **Capture intermediate replay-significant milestones**: Whenever significant runtime, kernel, format, quota-accounting, or compiler changes land during a week (for example, a new `DcMixed` format version, `Dc 1936 "Dc document execution kernel"` transition, or `Dc 591 "Supersedes"` stdlib reconciliation), it is encouraged to capture or backfill intermediate commit fixtures as well rather than waiting 7 days.
- **Never alter or remove existing committed fixture directories**: Always add new snapshot folders forward so historical pins stay permanently covered.

## Fixture Layout

Each snapshot lives under its 4-digit year folder and is automatically discovered by `src/formats/dcstring/tests/validated_pin_replay.rs` and `src/formats/wasm_substitutes_gen/wasm_substitutes_gen.rs`:

```text
src/formats/dcstring/tests/fixtures/historic_pin_replay/
  <YYYY>/
    <YYYYMMDD>_<short_commit>/
      <case_name>/
        document.dcmm    # DcMixed document pinned via Dc 641 (or Dc 1938 / Dc 2608)
        input.dcmm       # DcMixed program input (21-byte header only for zero-input cases)
        output.dcmm      # Exact DcMixed output (omit only when expected_error_substring is set)
        snapshot.json    # Case metadata (name, commit, commit_short, commit_date, pin, evaluation_mode, ...)
```

- `<short_commit>` is the 9-character Git commit prefix.
- Binary (`l/u8`) inputs and outputs are `.dcmm` files wrapping raw non-UTF-8 bytes in `Dc 203 "Begin encapsulated binary data"` `TYPE_BINARY` chunks (`0x80` in `DcMixed3` at `pin >= firstDcMixed3Pin`; `0x00` in legacy `DcMixed2` at `pin < firstDcMixed3Pin`, upgraded on replay by `std/runtime/kernel_dcmm2_compat.sr3`).

## Capturing & Verifying with `scripts/historic-pins/generate_replay_test_cases`

1. **Graduate the previous `HEAD` snapshot and add any new probes**:
   - Before capturing a new `HEAD` commit, graduate the previous `HEAD` commit SHA into `HISTORIC_SHAS` in `scripts/historic-pins/generate_replay_test_cases` and move/copy its probe into `scripts/historic-pins/probes_dec2026.sh` (or a new `<period>.sh` probe file if nearing 2,000 lines) so `--verify-only` and full regeneration stay 100% reproducible.
   - Update `RS_CURRENT` (or add intermediate backfill cases) choosing fragile, unique, or boundary-crossing constructs to test.
2. **Generate fixtures in an isolated Git clone** (avoids contending with other agents' Cargo locks):
   ```bash
   GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=safe.directory GIT_CONFIG_VALUE_0='*' \
     ./scripts/historic-pins/generate_replay_test_cases --offline --commits <short_sha>
   ```
   Pass `--work-dir <dir>` to reuse an isolated Git clone and Cargo build cache across multiple commits (clean `<dir>` afterward so disk space stays >= 25 GB free).
3. **Verify byte-for-byte parity without modifying the working tree**:
   ```bash
   GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=safe.directory GIT_CONFIG_VALUE_0='*' \
     ./scripts/historic-pins/generate_replay_test_cases --offline --verify-only --commits <short_sha>
   ```
4. **Regenerate WASM substitutes & run verification**:
   - Run `./scripts/generate-wasm-substitutes --offline` so `ctb-wasm-substitutes` registers native substitutes for every new `snapshot.json` pin (`Auto` backend).
   - Verify replay under both `DcWasmExecutionBackend::Auto` and `DcWasmExecutionBackend::ForceTinyWasm`, update `EXPECTED_HISTORIC_PIN_SHA256` in `src/formats/dcstring/tests/validated_pin_replay.rs` if new `pre_wasm_dcmixed_decode` fixtures were added, and run the weekly cadence linter:
     ```bash
     cargo test --target=x86_64-unknown-linux-musl -p ctb-formats-dcstring --test validated_pin_replay
     ./lint --quick
     ```
   - In `snapshot.json`, set `shared_case_id` when sharing an identical case across commits (use `dcmstring_to_dcmm2` when sharing a `DcMixed2`-era baseline on a `DcMixed3` commit), `path2_in_graph_narrowing: true` to test `Dc 2608 "Convert Dc string to WASM"` without an outer `Dc 1938 "Resolve to pin"` wrapper, and `expected_error_substring` (omitting `output.dcmm`) only for authentically broken historic pins.
