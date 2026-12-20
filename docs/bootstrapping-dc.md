# Bootstrapping and Running Dc Documents

This text is self-contained. With a standard WebAssembly implementation, a
compiler/interpreter, and the live `.ctbnbdl` System graph file(s), you can
decode the graph and run Dc documents without any other documentation.

---

## 1. Finding and Parsing `.ctbnbdl`

If human-readable text precedes the binary bundle, scan forward to the 8-byte
magic:

- Magic (v2): `43 54 42 4e 42 44 4c 02` (`CTBNBDL\x02`; legacy v1: `CTBNBDL\x01`).
- Next 21 bytes (`DcMixed2` header): `44 63 4d 4d 00` (`DcMM\0`) followed by
  UUID `b0 32 7a 84 b7 45 49 2c b3 9d 77 c2 82 7e 3a 6f`.
- Optional watermark: `Dc 641` (`"Global graph system block most recent node ID at time of document creation"`)
  followed by `[atom_dc: l<max_node_id>]`.
- Remainder of file: a stream of checksummed node sections, each formatted as:
  1. `Dc 543` (`"Begin checksummed document section"`)
  2. `Dc 617` (`"Begin graph node definition"`) + `[atom_dc: l<id>]` +
     `<body tokens>` + `Dc 618` (`"End graph node definition"`)
  3. Optional timestamp: `Dc 1941` (`"Section timestamp: node creation time"`) +
     `Dc 390` `f487` `Dc 6` `f199` `[Dc 11]` `<base64 digits>` `Dc 7` `Dc 391`
     (signed nanoseconds since Unix epoch; `Dc 11` denotes negative).
  4. `Dc 544` (`"End checksummed document section"`)
  5. `Dc 545` (`"Section digest"`) + a `Dc 203` type `0x02` binary frame
     carrying the 32-byte SHA-256 of the raw bytes strictly between `Dc 543` and
     `Dc 544` (metadata token: `f245`).

Escaping: `Dc 255` (`"Ignore following Dc"`) quotes the next token literally.
Inside a node body it escapes `Dc 255` and `Dc 618`; inside `[atom_dc]` it also
escapes `Dc 203` and `Dc 616` (`"Evaluate value as atom"`).

---

## 2. Token Encoding (`DcTF`), Binary Frames, and ID Regions

Each token is a non-negative integer encoded in `DcTF` (UTF-8 extended to 128
bits, big-endian 6-bit groups, continuation bytes `10xxxxxx`):

| Value range                     | Bytes  | Layout                                          |
| ------------------------------- | ------ | ----------------------------------------------- |
| `0 ..= 0x7F`                    | 1      | `0xxxxxxx`                                      |
| `0x80 ..= 0x7FF`                | 2      | `110xxxxx 10xxxxxx`                             |
| `0x800 ..= 0xFFFF`              | 3      | `1110xxxx 10xxxxxx` (x2)                        |
| `0x10000 ..= 0x1FFFFF`          | 4      | `11110xxx 10xxxxxx` (x3)                        |
| `0x200000 ..= 0x3FFFFFF`        | 5      | `111110xx 10xxxxxx` (x4)                        |
| `0x4000000 ..= 0x7FFFFFFF`      | 6      | `1111110x 10xxxxxx` (x5)                        |
| `0x80000000 ..= 0xFFFFFFFFF`    | 7      | `11111110 10xxxxxx` (x6)                        |
| `> 0xFFFFFFFFF` (up to 128-bit) | `8+k`  | `11111111 10kkkktt 10xxxxxx` (x`6+k`), `k=0..15`|

Direct binary frames in `DcMixed2` begin with `Dc 203` (`f4 90 83 8b`) followed
by a type byte:

- `0x00`: `u128` BE `payload_len` + `payload_bytes`.
- `0x02`: `u128` BE `payload_len` + `u128` BE `meta_len` + `meta_bytes` + `payload_bytes`.
- `0x03`: `u128` BE `payload_len` + 32-byte SHA-256 + `payload_bytes`.

Textual fallback for `Dc 203` (used inside pure `DcTF` streams):
`Dc 203` + optional `[number]` length + base64 digits `Dc 127..190`
(padding `Dc 195`) + `Dc 204` (`"End encapsulated binary data"`).

Global ID (`l<id>`) regions:

- `0 ..= 1_114_111`: Unicode scalar values
- `1_114_112 ..= 2_228_223`: Short Dcs (`Dc n` = `1_114_112 + n`)
- `2_228_224 ..= 3_342_335`: Format IDs (`fn` = `2_228_224 + n`)
- `4_294_967_296 ..= 8_589_934_591`: Reserved Data block
- `8_589_934_592 ..= 12_884_901_887`: System block (nodes in `.ctbnbdl`)

---

## 3. Reading the Graph

The graph is strictly append-only in ascending `node_id`. When evaluating at a
historical pin `P`, ignore all nodes with `id > P`.

Core statement nodes:

- `Dc 584` (`"Has a"`) `<subject>` `<predicate>`: declares a property slot.
- `Dc 610` (`"Has value"`) `<has_a_node_id>` `<value>`: binds a value to that slot.
- `Dc 591` (`"Supersedes"`) `<old_id>` and `Dc 592` (`"Retracts"`) `<old_id>`:
  deactivate earlier node `<old_id>`.

Resolving a program attached to `<subj>` (for example, `Dc 1936`, `f1683`, or
`f1680`):

1. Find the active `Dc 584 <subj> <pred>` node checking predicates in order:
   `Dc 611` (`"Canonical decomposition"`), `Dc 571` (`"Decomposition"`),
   `Dc 614` (`"Semantic decomposition"`).
2. Find the active `Dc 610 <has_a_id> <wasm_node_id>` node.
3. Read `<wasm_node_id>` and expand any unquoted System-block `l<id>`
   references recursively. Strip inner `Dc 1927`..`Dc 1928` wrappers during
   expansion. Do not expand the token immediately after `Dc 2239`
   (`"Quote following Dc as atom"`).

---

## 4. Lowering WASM-Dc to Standard `\0asm`

System programs are stored as human-readable WASM-Dc token streams delimited by
`Dc 1927` (`"Begin WASM program"`) .. `Dc 1928` (`"End WASM program"`), not
precompiled binaries.

Tokens `Dc 647`..`Dc 1926` map directly to WebAssembly binary opcodes and
constructs (for example: `Dc 647` = `0x00` `unreachable`, `Dc 648` = `0x01`
`nop`, `Dc 649` = `0x02` `block`, `Dc 650` = `0x03` `loop`, `Dc 651` = `0x04`
`if`, `Dc 652` = `0x05` `else`, `Dc 658` = `0x0B` `end`, `Dc 659` = `0x0C` `br`,
`Dc 663` = `0x10` `call`, `Dc 679` = `0x20` `local.get`). Complete definitions
and opcode numbers are stored in the System graph itself. Assemble the lowered
sections into a standard `\0asm\x01\x00\x00\x00` module before instantiating.

---

## 5. Host ABI and Running a Document

Payloads passed through linear memory are headerless raw `DcTF`/`DcMixed2` byte
streams (no 21-byte `DcMM` file header).

### Linear-Memory Mailbox (bytes `0..16`, little-endian `u32`)

| Offset  | Field     | Direction / Meaning                         |
| ------- | --------- | ------------------------------------------- |
| `0..4`  | `in_ptr`  | Host writes input/response bytes here       |
| `4..8`  | `in_len`  | Byte length of input/response               |
| `8..12` | `out_ptr` | Guest writes output/request bytes here      |
| `12..16`| `out_len` | Byte length of output/request               |

Bytes `16..32` are reserved mailbox padding; guest heap starts at `>= 32`
(typically `>= 512`, 8-byte aligned).

### Module Exports

- `memory`: linear memory containing the mailbox.
- `step() -> i32`: runs one quantum. Return codes:
  - `0`: Complete — read final result from `[out_ptr .. out_ptr + out_len)`.
  - `1`: YieldFrame — read frame from `[out_ptr .. out_ptr + out_len)` and call `step()` again.
  - `2`: RequestCapability — handle request at `[out_ptr .. out_ptr + out_len)`, write response, update `in_ptr`/`in_len`, and resume.
- `__ctb_capability_yield()`: invoked by the guest after setting `out_ptr`/`out_len`
  for a capability request. Service the request, write the response into linear
  memory, update `in_ptr`/`in_len`, and return to the guest.

### Minimal Host Capabilities

1. **`Dc 1961` (`"Direct raw query of System block of global graph"`)** — raw,
   semantics-free lookup against `.ctbnbdl`:
   - `Dc 1961 Dc 641 Dc 600` -> `Dc 641 l<max_id>` (or `Dc 316` if absent).
   - `Dc 1961 Dc 617 l<id> Dc 600 Dc 618` -> raw body tokens of `l<id>` wrapped
     in a `[string]` literal: `Dc 260 262 264 263 <escaped tokens> Dc 261`
     (escape `Dc 255`, `Dc 261`, `Dc 2239` with `Dc 255`).
   - `Dc 1961 Dc 617 Dc 600 <tokens...> Dc 618` -> exact-token reverse lookup.
2. **`Dc 1939` (`"Minimal query of system graph"`)** — active-state query
   respecting `Dc 591` (`"Supersedes"`) / `Dc 592` (`"Retracts"`), e.g.:
   - `Dc 1939 Dc 584 <subj> <pred>` -> active `has_a` node ID(s).
   - `Dc 1939 Dc 610 <has_a_id> Dc 600` -> active value node ID(s).
3. **`Dc 1940` (`"Execute pure WASM program"`)**:
   - Request: `Dc 1940` + `Dc 1927 .. Dc 1928` + `Dc 260 262 264 263 <escaped input> Dc 261`.
   - Action: lower the WASM-Dc program to `\0asm`, run it purely on the
     unescaped input bytes, and return its output wrapped in
     `Dc 260 262 264 263 <escaped output> Dc 261` (or `Dc 552 .. Dc 553` error).

### Execution Sequence

1. Resolve, expand, lower, and instantiate `Dc 1936` (`"Dc document execution kernel"`)
   at `HEAD` (never skip straight to a pinned revision).
2. Copy the target Dc document bytes into linear memory, set `in_ptr`/`in_len`,
   and call `step()`.
3. `Dc 1936` cold-boots entirely from unlowered System-graph source: it loads
   Stage 0 `f1683` and `f1680` via `Dc 1939`/`Dc 1961`, compiles Stage 1 `f1684`
   and `f1681`, compiles the StageR 3 kernel (`l8590058664`), and invokes it via
   `Dc 1940` on your input document.
4. Continue servicing capability calls and `YieldFrame` steps until `step()`
   returns `0`. Read the result from `[out_ptr .. out_ptr + out_len)`.
