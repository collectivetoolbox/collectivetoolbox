# Validated Historical Pin Replay Fixtures

This directory contains ground-truth `(document, pin, input -> output)` test
cases ("pin examples") harvested directly by building and running historic
`ctoolbox` commits alongside `HEAD` via
`scripts/historic-pins/generate_replay_test_cases`.

The integration test suite in
`src/formats/dcstring/tests/validated_pin_replay.rs` walks every
`<YYYY>/<YYYYMMDD>_<short_commit>/<case_name>/` subdirectory and verifies bit-for-bit
replay parity against `HEAD`'s in-graph pin resolution under both
`DcWasmExecutionBackend::Auto` (native Rust WASM substitutes where registered)
and `DcWasmExecutionBackend::ForceTinyWasm` (pure `tinywasm` WebAssembly
interpretation), as well as pre-WASM `DcMstr::decode` projection parity for the
earliest `Dc 641` document-header pin commits.

## Directory Layout & File Components

```text
historic_pin_replay/
  README.md
  <YYYY>/
    <YYYYMMDD>_<short_commit>/
      <case_name>/
        document.dcmm
        input.dcmm
        output.dcmm          # omitted only when `expected_error_substring` is set
        snapshot.json
```

Each pin example directory contains:

- **`document.dcmm`**: The raw `DcMixed2` (`.dcmm`, 21-byte `DcMM\0` + format
  UUID header followed by the DcTF / `Dc 203` mixed payload) document evaluated
  at the historic commit. Pinned documents carry a leading
  `Dc 641 "Global graph system block most recent node ID at time of document creation"`
  watermark header (or invoke `Dc 1938 "Resolve to pin"` /
  `Dc 2608 "Convert Dc string to WASM"` at `snapshot.json`'s `pin`).
- **`input.dcmm`**: The raw `DcMixed2` (`.dcmm`) program input supplied to the
  compiled `DcWasmSession` mailbox (or empty 21-byte `DcMixed2` header for
  zero-input / declarative documents).
- **`output.dcmm`**: The exact raw `DcMixed2` (`.dcmm`) output bytes produced
  when executing the case on the historic commit named by the parent folder.
  Omitted only for authentic negative replay cases where `snapshot.json`
  specifies a non-null `expected_error_substring`.
- **`snapshot.json`**: Structured metadata describing the harvested pin example:
  - `name` (`string`): Case identifier matching `<case_name>`.
  - `commit` (`string`): Full 40-character Git commit SHA from which the case
    was built and confirmed.
  - `commit_short` (`string`): 9-character short commit prefix matching the
    `<YYYYMMDD>_<short_commit>` folder name.
  - `commit_date` (`string`): Commit date (`YYYY-MM-DD`).
  - `pin` (`u128` integer): System-graph watermark node ID (`l<pin>`) governing
    evaluation.
  - `evaluation_mode` (`string`):
    - `"pre_wasm_dcmixed_decode"`: Pre-WASM `Dc 641` pinned document projection
      via `DcMstr::decode::<DcMstring>(&DcProjectionPolicy::strict())` (used in
      `20261104_60dfe654e`, the oldest buildable commit after the pin system was
      added, before WASM or `ctoolbox run` existed; also replayed through
      in-graph `Dc 2608` declarative compilation where supported).
    - `"direct_dc_wasm"`: Direct `.WASM` (`Dc 1927`..`Dc 1928`) assembly and
      `DcWasmSession` execution under the pinned `SyntaxRuleResolver` (used in
      early WASM commits such as `20261108_50e197ec7` before `Dc 2608` existed,
      and replayed through `[Dc 1938 [Dc 641 l<pin>] [Dc 2608 ...]]` on `HEAD`).
    - `"navigator_stream_splice"`: Evaluated `DcDocumentNavigator` stream
      splicing (used in `20261110_75344527f` when `Dc 256` `lang.say` was first
      self-hosted as graph `.WASM` before `Dc 2608` declarative compilation,
      and replayed through `[Dc 1938 [Dc 641 l<pin>] [Dc 2608 ...]]` on `HEAD`).
    - `"dc_2608_wasm"`: Compilation via
      `[Dc 1938 [Dc 641 l<pin>] [Dc 2608 <quoted_document>]]` followed by
      executing the emitted Dc-WASM module on `input.dcmm`.
    - `"dc_2608_transpile_only"`: Direct transpilation of a full source module
      to WASM-Dcs (`Dc 1927`..`Dc 1928`) via `Dc 2608` at `pin`, where
      `output.dcmm` records the complete emitted WASM-Dc token stream itself
      (and `validated_pin_replay.rs` additionally verifies that assembling and
      running `output.dcmm` on `verify_compiled_input_hex` produces
      `verify_compiled_output_hex`).
  - `shared_case_id` (`string | null`): Optional cross-commit group key. Every
    pin example sharing the same `shared_case_id` across different historic
    commits must have identical `pin`, `document.dcmm`, `input.dcmm`, and
    `output.dcmm` bytes, confirming cross-commit replay stability.
  - `path2_in_graph_narrowing` (`bool`): When `true`, `validated_pin_replay.rs`
    also runs `[Dc 2608 <quoted_pinned_document>]` directly inside `HEAD`'s
    `Dc 2608` WASM with zero outer `Dc 1938` wrapper to exercise 100% in-graph
    `Dc 641` pin narrowing.
  - `binary_output_payload_hex` (`string | null`): For binary (`l/u8`) cases,
    hex-encoded raw non-UTF-8 byte slice expected inside `output.dcmm`'s
    `DcMixedChunk::Binary` payload.
  - `expected_error_substring` (`string | null`): When non-null, asserts that
    compiling/evaluating `document.dcmm` at `pin` authentically fails with an
    error containing this substring.
  - `verify_compiled_input_hex` / `verify_compiled_output_hex`
    (`string | null`): Optional secondary execution check for
    `"dc_2608_transpile_only"` cases.
  - `description` (`string`): Human-readable summary of what the case covers.

## Binary (`l/u8`) Inputs and Outputs: Why `.dcmm` Rather Than Raw `.bin`

At the `DcWasmSession` host boundary (`src/formats/dcstring/converters/wasm.rs`)
and in `ctoolbox run --program-input-file` (`src/runtime/cli.rs`), inputs and
outputs are **always `DcMixed` (`DcMstr` / `DcMstring`, `.dcmm`) documents**:

1. `DcWasmSession::provide_input(input: &DcMstr)` strips the 21-byte `DcMM\0` +
   format UUID file header and copies `input.payload_bytes()` into WASM linear
   memory at `(input_ptr, input_len)`. Arbitrary non-UTF-8 binary data inside a
   `DcMstring` is represented as a 21-byte
   `Dc 203 "Begin encapsulated binary data"` direct-binary chunk header
   (`[0xF4, 0x90, 0x83, 0x8B, TYPE_BINARY, byte_len_u128_be (16 bytes)]`, where
   `TYPE_BINARY` is `0x80` in `DcMixed3` at `pin >= firstDcMixed3Pin` and `0x00`
   in legacy `DcMixed2` at `pin < firstDcMixed3Pin`) immediately followed by the
   raw unencoded bytes.
2. `DcWasmSession::step()` validates the guest's `(out_ptr, out_len)` slice
   through `decode_output_bytes_to_dcmstring`: raw unencapsulated non-UTF-8 /
   non-DcTF byte slices are rejected as malformed DcTF, whereas raw binary
   `l/u8` outputs framed in a `Dc 203` `TYPE_BINARY` chunk decode losslessly
   into `DcMixedChunk::Binary` (with pre-`DcMixed3` pinned guest outputs
   transparently upgraded `0x00 -> 0x80` in-graph by
   `std/runtime/kernel_dcmm2_compat.sr3`).

Consequently, binary multi-argument StageL 3 and StageR 3 pin examples use the
same `{document.dcmm, input.dcmm, output.dcmm}` filenames as textual examples:
`input.dcmm` carries multiple arguments (including non-UTF-8 `l/u8` slices in
`Dc 203` `TYPE_BINARY` chunks plus scalar parameters), the StageL/StageR `step`
entry unpacks those raw `l/u8` slices and scalar arguments, invokes the target
multi-argument `(l/u8, ..., l/u8) -> l/u8` function, and frames the returned raw
`l/u8` bytes in a `Dc 203` `TYPE_BINARY` chunk inside `output.dcmm`.

## Historical Commit Timeline Covered

1. **`2026/20261104_60dfe654e`** (`2026-11-04`, `l8589958851`): Oldest buildable
   commit after `Dc 641` document-header pinning was introduced (pre-WASM,
   pre-`ctoolbox run`).
2. **`2026/20261108_50e197ec7`** (`2026-11-08`, `l8589975776`): Gate 1/2 WASM
   snapshot isolation and `Dc 1936` execution kernel introduction.
3. **`2026/20261110_75344527f`** (`2026-11-10`, `l8589975805`): First
   self-hosted graph `.WASM` `Dc 256` (`lang.say` with trailing LF) and
   `Dc 1936`/`1937`.
4. **`2026/20261114_d0b04de19`** (`2026-11-14`, `l8589979364`): First `Dc 1938`
   + `Dc 2608` + Stage 0 `f1680` StageL 3 pinned WASM execution (including
   multi-argument binary `l/u8` StageL 3 execution).
5. **`2026/20261115_be91a316e`** (`2026-11-15`, `l8589984203`): First end-to-end
   StageR 3 (`f1681 -> f1680`) WASM execution.
6. **`2026/20261120_0fdebaf32`** (`2026-11-20`, `l8589994087`): First
   graph-resident StageR 3 `Dc 2608` implementation.
7. **`2026/20261121_8853f856e`** (`2026-11-21`, `l8589995915`): Authentic
   broken-pin verification for the `0c62a50a4`..`8853f856e` unclosed `dc:260`
   interning range (`0c62a50a4` failed its asset-bundle journal check;
   `8853f856e` compiled as a crate binary but genuinely failed `Dc 2608`
   decoding at `l8589995915` before `fe9d129bf` superseded those nodes).
8. **`2026/20261121_fe9d129bf`** (`2026-11-21`, `l8589997484`): Immediate
   subsequent commit reconciling repaired comment and identifier interning in
   the System graph.
9. **`2026/20261123_72839d32b`** (`2026-11-23`, `l8590004780`): `Dc 2240`
   anonymous routine values and declarative `Dc 256` document compilation.
10. **`2026/20261126_00f5aee81`** (`2026-11-26`, `l8590005176`): Post-VSO
    `Dc 591` stdlib identifier rollback (`std/bytes`, `std/math`) and pre-`}`
    StageR 3 nominal type compilation.
11. **`2026/20261202_6af20d8b2`** (`2026-12-02`, `l8590006825`): Multi-helper
    `f1681` and `Dc 2608` graph decomposition after splitting large StageL 3 and
    StageR 3 compiler routines.
12. **`2026/20261208_c7af5e185`** (`2026-12-08`, `l8590029659`): In-graph
    `Dc 1938` / `Dc 641` pin narrowing (`preDc2608BootstrapPin`), `}` block
    syntax cutover, and `f1681`-injected forward bundler edge preservation.
13. **`2026/20261215_07ca4c071`** (`2026-12-15`, `l8590054126`): `Dc 1962` /
    `Dc 1963` module-path codecs, V3 checkpoint quota accounting cutover
    (`firstV3AccountingPin`), and `graph_to_rust` per-node overlaid `std`
    substitutes.
14. **`2026/20261216_3eaf1621a`** (`2026-12-16`, `l8590061361`): Stage 0
    `Dc 1936` nested `HEAD -> Pinned` kernel supervisor, in-graph
    `wasm_quota_v3` instrumenter, and StageR 3 slurpy variadic parameters
    (`Dc 274`).
15. **`2026/20261221_d9f8d7e69` (`HEAD`)** (`2026-12-21`, `l8590071100`):
    `DcMixed3` (`f923`) `0x80` `TYPE_BINARY` cutover (`firstDcMixed3Pin`),
    `immu` local bindings, and `std/runtime/kernel_dcmm2_compat.sr3` pre-`DcMixed3`
    guest mailbox upgrading.

## Regenerating and Confirming All Fixtures

Run:

```bash
./scripts/historic-pins/generate_replay_test_cases --offline
```

Add `--verify-only` to build every historic commit in an isolated temporary Git
clone and confirm all on-disk `{document.dcmm, input.dcmm, output.dcmm,
snapshot.json}` files match without modifying the repository working tree.
