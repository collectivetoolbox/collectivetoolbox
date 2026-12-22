# StageL 3 Specification (`f656` `.sl3` / `f659` `.sli3`)

**Implementation Status**: `Partially Implemented`
- **Implemented**: Format registrations (`FormatId::StageL3` `f656` `.sl3`, `FormatId::StageL3Intermediate` `f659` `.sli3`, `FormatId::Boolean` `f1424`, `FormatId::Void` `f1425`, `FormatId::Never` `f1426`, `FormatId::StageL3ToWasm` `f1680`, `FormatId::StageR3ToStageL3` `f1681`, and `FormatId::DcStringToStageR3` `f1682`), shared `.EM` and `.EM StageL` Token Dc repertoire (`Dc 2192 "Begin module"`..`Dc 2220 "End positional struct value"`, `Dc 2240 "Begin routine"`..`Dc 2242 "Enclosing routine"`, `Dc 2448 "If conditional"`..`Dc 2455 "No-op"`, `Dc 2512 "Add (faulting)"`..`Dc 2548 "With positional field"`, `Dc 2576 "StageL list type"`..`Dc 2585 "StageL buffer freeze"`, `Dc 2608 "Convert Dc string to WASM"` in `.EM Miscellaneous`, `Dc 2672 "Built-in type identifier: Tuple"`, and `Dc 2673 "Built-in type identifier: Struct"`), `.Semantic` snapshot scoping (`Dc 1938 "Resolve to pin"`), pure anonymous routine value nodes (`Dc 2240 "Begin routine"`..`Dc 2241 "End routine"` with `Dc 2242 "Enclosing routine"`) and decoupled `Dc 1942 "Routine test suite"` / `Dc 573 "Description"` / `Dc 574 "Programmatic identifier"` / `Dc 598 "Is associated with"` graph metadata, Option B `DcWasmSession` pure host capability ABI (`Dc 1939 "Minimal query of system graph"`, `Dc 1940 "Execute pure WASM program"`, `Dc 2616 "Request host capability"`), graph-resident StageR 3 `Dc 2608 "Convert Dc string to WASM"` (`src/formats/dcdata/data-src/impls/std/formats/transformations/dc_to_wasm.sr3`, chaining `f1682` `DcStringToStageR3`, `f1681` `StageR3ToStageL3`, and `f1680` `StageL3ToWasm`, with in-graph `Dc 1938 "Resolve to pin"` / `Dc 641 "Global graph system block most recent node ID at time of document creation"` delegation to each pin's own `Dc 2608` or the frozen pre-`Dc 2608` floor pin `PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID`), Guix-style native Rust WASM substitutes (`ctb-wasm-substitutes` / `ctb-wasm-substitutes-gen`, including Merkle-deduplicated shared functions, auto-discovered runnable System-block snapshots, and `mem0` fast-path access) with deterministic V2 checkpoint-ordinal compute-quota metering, in-graph StageL 3 + StageR 3 support toolchain (`src/formats/dcdata/data-src/stage_1_impls/std/formats/stager/` and `src/formats/dcdata/data-src/impls/std/formats/stager/`, providing literal-aware 32-character normalization, lossless `.sl3`/`.sr3 <-> Token Dcs` encoding/decoding, strict `<= 70`-column auto-formatting for `validate-data-tables --format-stagel` / `--check-stagel-format`, `ctb-lint stagel` style/`<= 300`-line/`unwrapOr` linting, and `: @dc` System-graph canonicalization/splitting via strictly one-way Rust -> pure StageL/StageR transpiled bridges `stage1_compiler.generated.rs`, `stagel_linter.generated.rs`, and `stager_host_bridge.generated.rs`), normalized fixture (`src/formats/stagel/fixtures/sl3/`), `: @dc l<id>` ledger auto-allocator & PSR-4 System-graph Token-Dc emitter (`src/formats/dcdata/support/stagel_dc_alloc.rs`), pure StageL 3 Rust safety-net parser, Token-Dc codec, static type/definite-assignment/cycle/stage-boundary/overload validator (`src/formats/dcdata/stagel3/validator.rs`), `SeedGraphIndex` snapshot Token-Dc linker (`src/formats/dcdata/stagel3/seed_linker.rs`), reference evaluator (`src/formats/dcdata/stagel3/eval.rs`), Rust transpiler (`src/formats/stagel/stagel3/rust_codegen.rs`), and in-graph `Dc 1942` routine `test` runner (`src/formats/dcdata/data-src/impls/std/formats/stager/{test_runner_emit,test_runner,workspace_runner}.sr3`, with host adapter `src/formats/stagel/stagel3/graph_test_runner.rs`) with zero StageR or variadic/slurpy implementation code in Rust, all 39 Stage 0 `.wat` built-in `.WASM` primitives, and the self-hosted Stage 0 `.wat` StageL-Dc-to-WASM document transformation (`src/formats/dcdata/data-src/stage_0_impls/f1680_stagel3_to_wasm.wat`, `f1680` `StageL3ToWasm`, `@chain(2192 > 1927)`), format-implementation boundary linter restricting direct format implementations to `.Formats:transformation`, Stage 1 standard library modules (`src/formats/dcdata/data-src/stage_1_impls/std/{assert,bytes,math,u128,i128,dctf,bigint,rat,dcs,dcmst,stager3_to_stagel3}.sl3` and `stage_1_impls/std/formats/stager/`), multi-stage namespace overlaying, Stage 2 overlays (`src/formats/dcdata/data-src/stage_2_impls/std/{math,dcs}.sr3`), modular `impls/std/{formats,runtime,renderer}/` standard library tree, staged bootstrap loader & multi-step converter chain execution (`src/formats/dcdata/support/wat.rs`, `src/formats/dcstring/converters/wasm.rs`), and `tinywasm` constant-stack tail-call execution (`return_call` / `return_call_indirect`).
- **Pending Work**: Resumable supervisor-intercepted `(memory.grow ...)` logical-quota suspension in `DcWasmSession` (replacing current `max_memory_pages -> -1` guest return so logical memory-quota exhaustion pauses in place without hitting guest `unreachable`), non-`Dc 255`-injecting `sFromDcs` / `dcsFromS` chunk-tag alignment in `stage_1_impls/std/dcmst.sl3` and `src/formats/dcstring/dc_mixed.rs`, fine-grained `Dc 2616 "Request host capability"` permission Dcs, checksum-indexed `Dc 1939 "Minimal query of system graph"` reverse lookup, optional standalone `.Formats:transformation` Format Dc registrations wrapping the `std/formats/stager` ASCII `.sl3`/`.sr3 <-> Token Dcs` codecs, and snapshot-keyed Rust AOT precompilation/caching (`issues/language.md`).

---

## 1. Role in the Language Hierarchy & Graph Storage Model

The language stack is split into three distinct languages (separate from the bootstrap directory numbers):

1. **StageL 3 (`f656`, `.sl3`)**: Small, strictly typed, expression-oriented Polish-prefix core language with **explicit parameter-list closing** (`}` inline before sibling tokens, `.` at statement end, or newline dedent—never hidden verb-arity mid-line termination and **zero variadic operators**) and **colon disambiguation on all non-verb / non-keyword names**. Supports anonymous `n`-ary tuples (`tup: ... }`), nominal positional `struct`s (`struct NAME: T_0 ... T_{n-1}.`, `Dc 2217 "Begin positional struct declaration"`..`Dc 2218 "End positional struct declaration"`), named nested verbs (`const v/RET/name ...`) with shared lexical capture, indented statement blocks (`if` / `elif` / `else`, `while`, `foreach T/x: LIST`), and mandatory constant-stack tail calls, while **deliberately omitting first-class function values** (routines cannot be stored in variables, passed as parameters, or returned as values, keeping control flow and capture lifetimes straightforward to reason about).
2. **StageR 3 (`f657`, `.sr3`)**: Implemented using StageL 3; extends StageL 3 with 128-bit and arbitrary-precision numbers (`i128`, `u128`, `int`, `rat`), Document Character and string types (`dc`, `dcs`, `s`), zero-copy `view`/`cursor` handles, `option/T`, `result/T`, additional monomorphic nominal value types (`brand` / `type`, named-field `struct`, and `enum`) with shallow exhaustive `match`, and bare `"..."` Dcts literals, while likewise omitting first-class function values. See [`sr3.md`](./sr3.md).
3. **EM3 (`f658`, `.em3`)**: Full unified VSO semantic and programming language bootstrapped from live StageR 3 via a minimal `@EM3Syntax(Strict 3.0)` `Core A`+`Core B` preliminary lowerer (Tier 1 in StageR 3) into the full live-bootstrapped EM3 compiler (Tier 2 in EM3), adding seven `@EM3Syntax(...)` surface profiles (`Flexible`, `Strict`, `Literate`, `Shell`, `Template`, `Speakable`, `SpeakableOnly`), compile-time `!` / `halts` proof checking (lowering proven `+!`/`-!`/`*!` to `wrapAdd`/`wrapSub`/`wrapMul`, guarding signed `%!` for `-1 -> 0`, and lowering remaining Tier-2-verified `!` operations via `f1681` onto StageL 3's unboxed `Dc 2515 "Divide (faulting)"` / `Dc 2544 "Get element (faulting)"` / `Dc 2545 "Slice sequence (faulting)"` and dead-branch `Dc 2454 "Fault trap"` `never` arms), and **first-class functions** (anonymous verbs as values, passed callbacks, and cycle-free snapshot closures lowered into StageR 3 / StageL 3 helpers and environment records). See [`em3.md`](./em3.md).

### Tokenized Dc Graph Representation vs. Seed ASCII Source (`.WASM` Restriction)
- **Strict `.WASM` and format-implementation boundary in the graph**: **Only** foundational Stage 0 `.wat` foundations (`Dc 1936 "Dc document execution kernel"`, Stage 0 `.Formats:transformation` compilers such as `f1680` `StageL3ToWasm` in `f1680_stagel3_to_wasm.wat`, standalone `@converts(...)` routines, and **StageL built-in primitives**) are emitted into the graph as `.WASM` Document Characters (`Dc 1927 "Begin WASM program"`..`Dc 1928 "End WASM program"`, optionally paired with `Dc 397 "Equivalent representations"`). Direct implementations may **never** be attached to non-transformation Format Dcs (such as `f656` StageL 3 or `f657` StageR 3); compilers operating on Dc streams are registered as `.Formats:transformation` entries (`f1680` `StageL3ToWasm`, `f1681` `StageR3ToStageL3`) or standalone `Routine` (`Dc 280 "Built-in type identifier: Routine"`) verbs declaring `Dc 302 "Type conversion"`. `Dc 1936 "Dc document execution kernel"` (`1936_dc_document_execution_kernel.wat`) validates the 76-byte kernel resource configuration at admission while `ExecutionContext::execute_dc_document_default_with_trace` (`src/runtime/runtime.rs`) evaluates `Dc 1938 "Resolve to pin"` over `Dc 2608 "Convert Dc string to WASM"` (`src/formats/dcdata/data-src/impls/std/formats/transformations/dc_to_wasm.sr3`, accelerated by `ctb-wasm-substitutes`, delegating historical pins in-graph to the pinned snapshot's own `Dc 2608` or the frozen pre-`Dc 2608` floor pin `PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID`) under the same shared compute/memory quota as target `.WASM` execution.

### Bootstrap Stage Directories (`src/formats/dcdata/data-src/`)
- **`stage_0_impls/` (`.wat` only)**: Hand-written WAT foundations (`1936_dc_document_execution_kernel.wat`, the `f1680_stagel3_to_wasm.wat` StageL-Dc-to-WASM document transformation, and non-trivial StageL built-in `.WASM` primitives).
- **`stage_1_impls/` (`.dcsh`, `.sl3`)**: StageR 3-to-StageL 3 document transformation (`pub dc/f1681` in `stage_1_impls/std/`) and core bootstrap libraries written in StageL 3 (emitted into the graph as StageL Token Dcs).
- **`stage_2_impls/` (`.dcsh`, `.sl3`, `.sr3`)**: Higher-level StageR 3 standard-library modules and namespace overlays (`stage_2_impls/std/{math,dcs}.sr3`), ordered `stage_0_impls/` < `stage_1_impls/` < `stage_2_impls/` < `impls/`.
- **`impls/` (`.dcsh`, `.sl3`, `.sr3`)**: Higher-level Document Character, UI, application, and EM3 implementations (emitted into the graph as StageL / StageR / EM3 Token Dcs).

### Execution, Concurrency, and Graph DRYness
- **Single-threaded language semantics**: StageL 3 and StageR 3 have no built-in multithreading; parallelism is handled at the host level by running separate Dc documents as isolated processes (optionally sharing memory/extents), while intra-document concurrency is deferred to future EM3 design.
- **Function-granularity Dcs**: Because the graph is append-only, reusable helpers should be allocated their own Dcs rather than duplicated across implementations, enabling both compact graph storage and per-Dc native Rust precompilation/caching (see [`issues/language.md`](../../../../issues/language.md)).

---

## 2. Lexical Rules & 32-Character Intermediate Format (`.sli3`)

StageL 3 source (`.sl3`) normalizes into `FormatId::StageL3Intermediate` (`.sli3`, `f659`), whose entire byte repertoire consists of **32 ASCII characters**:

- Uppercase letters: `A`–`Z` (26)
- Punctuation & whitespace: `/` `: ` `' '` `'\n'` `'"'` `'.'` (6)

### Source-to-`.sli3` Normalization Rules (`impls/std/formats/stager/normalize.sr3` / `ctb_formats_stagel::stagel3::normalize`)
1. **Line endings**: `\r\n` and standalone `\r` normalize to `\n` outside string literals. Raw `\r` or `\n` inside an unclosed string literal is a lexical error.
2. **Comments**: After optional leading spaces at the start of a line (including line 1, byte 0), a single `:` followed by `' '`, `\r`, `\n`, or EOF starts a comment through the end of the line.
   - Leading `::` is an inline-header / block-closer delimiter, **never** a comment.
   - Mid-line colons followed by spaces (such as list openers `l/u32: u32:1 }`) are **not** comments.
   - Inside comments, `a-z` fold to `A-Z`, `;` folds to `.`, digits `0-9` encode as `N:A:`..`N:J:`, and any character outside `{A-Z, ' ', '.', '/', ':'}` (including `"`) escapes as `:CHAR:<shifted_dec>:` where decimal digits `'0'..'9'` of the byte value map to `'A'..'J'`. Consequently, `"` **never** appears inside a `.sli3` comment, allowing a Stage 0 WAT lexer to scan string quotes without comment ambiguity.
3. **Delimiters & Identifiers**:
   - Outside comments and literals, `;` normalizes to `.` (statement separator) and `}` normalizes to `::` (canonical `.sl3`/`.sr3` closer for inline open parameter lists, lists, tuples, structs, `use`, and inline routine headers). Opening `{` and tabs `\t` are rejected outside comments/literals.
   - Identifiers are ASCII case-insensitive (`a-z` -> `A-Z`).
   - Decimal digits `0`–`9` outside literals encode as `N:A:` (`0`) through `N:J:` (`9`).
   - A leading minus sign immediately after `:` before a digit in a typed negative number (e.g. `i32:-2147483648`) encodes as `N:M:` (yielding `IN:D:N:C::N:M:...`), allowing minimum two's-complement literals without permitting hyphens inside identifiers.
4. **Byte Literals (`b"..."` -> `B"..."`)**:
   - Denotes a literal of type `l/u8`. Payload byte values are **case-preserving** (`b"a"` is `[0x61]`, distinct from `b"A"` `[0x41]`).
   - Source slash escapes: `/"` (`0x22`), `//` (`0x2F`), `/0` (`0x00`), `/a` (`0x07`), `/b` (`0x08`), `/t` (`0x09`), `/n` (`0x0A`), `/v` (`0x0B`), `/f` (`0x0C`), `/r` (`0x0D`), and `/xHH` (exactly two hex digits `0x00..=0xFF`, e.g. `/x1a`, `/x5c` for backslash).
   - In `.sli3`, `A-Z`, `' '`, `:`, and `.` remain verbatim; `/"`, `//`, `/A`, `/B`, `/T`, `/N`, `/V`, `/F`, `/R` represent their respective escapes; and all other bytes (including lowercase `a-z`, digits `0-9`, `/0`, and `/xHH`) normalize losslessly to `/X<HI><LO>`, where `<HI>` and `<LO>` map nibbles `0..=15` to `A..=P`.
   - Raw control bytes and raw non-ASCII bytes (`>= 0x80`) are rejected in `b"..."` (use `/xHH`).
   - Bare `"..."` literals are **rejected** in StageL 3 (they belong to StageR 3 Dcts `s` literals).

---

## 3. Type System

Typing is static and strict with **zero implicit coercions**:

| Type | Token Dc / Format | Description | Literal / Constructor Syntax |
| :--- | :--- | :--- | :--- |
| `b` | `f1424` (`Boolean`) | Boolean | `true` (`Dc 517 "Boolean true"`), `false` (`Dc 518 "Boolean false"`) |
| `u8` | `f203` (`U8`) | Unsigned 8-bit integer (`0..=255`) | `u8:0`, `u8:255` |
| `i32` | `f208` (`I32`) | Signed 32-bit two's-complement integer | `i32:-2147483648`, `i32:42` |
| `u32` | `f207` (`U32`) | Unsigned 32-bit integer | `u32:0` |
| `i64` | `f210` (`I64`) | Signed 64-bit two's-complement integer | `i64:-1`, `i64:0` |
| `u64` | `f209` (`U64`) | Unsigned 64-bit integer | `u64:0` |
| `l/T` | `Dc 2576 "StageL list type"` | Immutable value-semantics list of element type `T` (`b"..."` has type `l/u8`) | `l/u32: u32:1 u32:2 }`, `b"abc"` |
| `buf/T` | `Dc 2577 "StageL buffer type"` | Mutable local StageL builder buffer over element type `T` (`O(1)` amortized push/set, zero-copy `bufFreeze -> l/T`; local-only, disallowed in exported `pub` constants/signatures and `l/T` elements) | `bufNew u8: u64:64`, `bufFill u8:0 u64:16` |
| `tup: T_0 ... T_{n-1} }` | `Dc 2672 "Built-in type identifier: Tuple"` | Anonymous immutable `n`-ary structural tuple (`n >= 0` ordered typed slots; distinct from binary `Dc 514 "Key-value pair (tuple)"`..`Dc 515 "End key-value pair"`, which remains fixed at arity 2) | `tupNew: }`, `tupNew: u32:7 b"ok" }` (`Dc 2215 "Begin n-ary tuple list (ordered, contiguous, typed slots, length n)"`..`Dc 2216 "End n-ary tuple list"`) |
| `NAME` / `dc/<shorthand>` | `Dc 2673 "Built-in type identifier: Struct"` | Nominal immutable positional `struct` declared at module top level (`[pub [dc/<sh>]] struct NAME: T_0 ... T_{n-1}.`, `n >= 1` slots; `Dc 2217 "Begin positional struct declaration"`..`Dc 2218 "End positional struct declaration"`) | `structNew NAME: E_0 ... E_{n-1} }` (`Dc 2219 "Begin positional struct value"`..`Dc 2220 "End positional struct value"`) |
| `void` | `f1425` (`Void`) | Unit type (single unit value returned by declarations, `set`, buffer mutators, loops, 1-armed `if`, and `nop`) | `nop` (`Dc 2455 "No-op"`) |
| `never` | `f1426` (`Never`) | Bottom / non-returning type (`break`, `continue`, `return`, `fault`) — compatible with any branch type in `if` | *(control transfer)* |

Named verbs (`v/RETURN/name ...`) are declarations, **not** value types. Assigning, passing, or returning a verb is prohibited in StageL 3 and StageR 3.

---

## 4. Namespaces, Declarations, Visibility (`const` / `pub`), and `: @dc` Allocation

### 4.1 File Organization: Standalone Dc Implementations vs. PSR-4 Namespaces (`ns` & `use`)
StageL 3 and StageR 3 support two file layouts under `stage_1_impls/`, `stage_2_impls/`, and `impls/`:
1. **Standalone implementation of an already-assigned Dc (`<dcsh>_<slug>.sl3` / `.sr3`)**:
   - Placed at the stage directory root with the target `DcShorthand` prefix in the filename (e.g. `f657_stager3_compiler.sl3`, `256_lang_say.sr3`), matching `stage_0_impls/1936_dc_document_execution_kernel.wat`.
2. **Multi-definition namespace modules (`ns` + PSR-4 directory path)**:
   - Placed in a subdirectory matching its declared `/` namespace path (`stage_1_impls/std/dctf/codec.sl3` -> `ns std/dctf/codec.`, or `ns std:.` for a single-segment namespace):
     ```text
     ns std/dctf/codec.
     use std/bytes/slice: startsWith endsWith }.
     use std/ascii/char: isDigit as isAsciiDigit }.
     ```
   - `use` imports explicitly named `pub` types (`pub struct` in StageL 3; `pub brand`, `pub type`, `pub struct`, and `pub enum` in StageR 3), `pub` verbs, and `pub` constant values from other namespaces (wildcard `*` imports are disallowed so pass-1 signature collection can validate every verb's fixed arity after explicit `}` / `.` / dedent call closing, and `use` dependencies must form an acyclic DAG).
   - **Multi-stage namespace overlaying**: Across the ordered stage directories (`stage_0_impls/` < `stage_1_impls/` < `stage_2_impls/` < `impls/`), a file in a higher stage may declare the same `ns path/to/mod.` as a lower-stage file to supplement that namespace (e.g. `stage_2_impls/std/math.sr3` overlaying `stage_1_impls/std/math.sl3`). Every higher-stage stratum has direct module-local access to definitions declared in lower strata of the same namespace, while cross-stratum `pub` export collisions (duplicate constants, types, or routines with identical parameter signatures) are compile-time errors, and lower stages may never `use` symbols defined in higher stages.

### 4.2 Unified Top-Level `const` / `pub` Model & Auto-Assigned `: @dc` Annotations
At file top level, all declarations are immutable (`let` and `set` are local-block-only). In the tokenized AST (`Dc 2192 "Begin module"`..`Dc 2193 "End module"`), `let` (`Dc 2198 "Declare mutable binding"`), `const` (`Dc 2199 "Declare constant binding"`), and `pub` (`Dc 2200 "Declare public binding"`) are three peer binding-declarator verbs (`pub` never wraps `const`), while routines (`Dc 2203 "Begin routine declaration"`..`Dc 2204 "End routine declaration"`) carry a boolean export visibility flag (`Dc 517 "Boolean true"` for `pub v/...`, `Dc 518 "Boolean false"` for private `v/...`):
- **Bare top-level `v/RETURN/name ...` is an implicit private routine (`Dc 2203` with `false`)**: Declares a file-private verb (do **not** write redundant `const v/...`).
- **Top-level `[pub [dc/<shorthand>]] struct NAME: TYPE_0 ... TYPE_{n-1}.` (`Dc 2217 "Begin positional struct declaration"`..`Dc 2218 "End positional struct declaration"`)**: Declares a module-private or exported positional `struct` with one or more non-`void`, non-`never` slot types (either inline on the `struct NAME:` line or with `+4`-indented `TYPE_i.` lines). Unguarded zero-indirection value cycles across positional `struct`s and `tup: ... }` slots are rejected at compile time, while recursion guarded behind `l/T` (`struct tree: point l/tree.`) is valid. Transitive `buf/T` containment is tracked across tuples and positional `struct`s so `buf`-containing composites remain local-only (forbidden on `pub struct`, `pub`/`const` top-level values, `pub` routine signatures, captured variables, tail-call parameters, and `l/T` elements).
- **`const TYPE/name EXPR.` (`Dc 2199`)**: Declares a file-private constant value/data/list (evaluated as a pure constant expression).
- **`pub` is the exported declaration form (`Dc 2200` for values, `Dc 2203` with `true` for routines, `Dc 2217` with `true` for positional `struct`s)**:
  - `pub v/RETURN/name ...` exports a verb from the file's `ns` module.
  - `pub TYPE/name EXPR.` exports a reusable constant value/data/list (referenced via `Dc 2202 "Typed value reference"` `/name` or `TYPE/name`, which never collides with 0-arg verb calls `Dc 2211 "Begin routine call"`..`Dc 2212 "End routine call"`).
  - `pub [dc/<shorthand>] struct NAME: TYPE_0 ... TYPE_{n-1}.` exports a positional `struct` from the file's `ns` module (or binds it to an existing Dc when `dc/<shorthand>` is given).
  - `pub dc/<shorthand> v/...`, `pub dc/<shorthand> TYPE/name EXPR.`, or `pub dc/<shorthand> struct ...` binds an exported namespace item as the implementation/definition of an already-allocated Core Short Dc or Format Dc from `categories/*.csv`.

| Declaration Scope & Form | Visibility | Graph Node Allocation |
| :--- | :--- | :--- |
| **Nested `const v/RET/name ...` or StageR 3 inline `v/RET PARAM* } BODY } ARG*`** (inside a verb or indented block) | Enclosing block / call site | **No separate entity Dc** (compiled inside enclosing verb's `Dc 2240 "Begin routine"`..`Dc 2241 "End routine"` value node; shares lexical frame) |
| **Top-level `v/...`** | File-private | **Dedicated System-region entity Dc (`l<id>`)**: `Dc 611 "Canonical decomposition"` -> pure anonymous `Dc 2240 "Begin routine"`..`Dc 2241 "End routine"` value node (using `Dc 2242 "Enclosing routine"` `rec` for self-calls), uncontextualized `Dc 584 "Has a"` `Dc 574 "Programmatic identifier"`, `Dc 598 "Is associated with"` `Dc 1963 "EM3 Module Path"` namespace node, optional `Dc 573 "Description"` (doc comments), and optional `Dc 1942 "Routine test suite"` -> `Dc 2206 "Begin routine test block"`..`Dc 2207 "End routine test block"` |
| **Top-level `const TYPE/name ...` or `struct NAME: ...`** | File-private | **Dedicated System-region Dc (`l<id>`)** (`Dc 586 "Is an instance of"` `Dc 615 "Enclosing document"` `<type>` for values or `Dc 2673 "Built-in type identifier: Struct"` for structs, plus `Dc 611 "Canonical decomposition"`) |
| **Top-level `pub v/...`** | Exported from `ns` | **Dedicated System-region entity Dc (`l<id>`)**: `Dc 611 "Canonical decomposition"` -> pure anonymous `Dc 2240 "Begin routine"`..`Dc 2241 "End routine"` value node, `Dc 584 "Has a"` `Dc 574 "Programmatic identifier"` qualified by `Dc 646 "In context of"` `Dc 1963 "EM3 Module Path"` namespace node, optional `Dc 573 "Description"`, and optional `Dc 1942 "Routine test suite"` -> `Dc 2206`..`Dc 2207` |
| **Top-level `pub TYPE/name ...` or `pub struct NAME: ...`** | Exported from `ns` | **Dedicated System-region Dc (`l<id>`)** + `Dc 584 "Has a"` `Dc 574 "Programmatic identifier"` qualified by `Dc 646 "In context of"` `Dc 1963 "EM3 Module Path"` namespace node |
| **Top-level `pub dc/<id> ...`** (or `<id>_*.sl3` root file) | Exported / Global Dc | **Attaches `Dc 614 "Semantic decomposition"` (for routines -> `Dc 2240`..`Dc 2241` plus optional `Dc 1942` -> `Dc 2206`..`Dc 2207`) or `Dc 611 "Canonical decomposition"` to pre-assigned Short/Format Dc `<id>`** |

#### Auto-Assigned `: @dc <shorthand>` Directive Comments
Just as leaving Column 1 (`Dc`) blank in `categories/*.csv` causes the generator to assign and write back the permanent ID, top-level types (`struct`, `brand`, `type`, `enum`), verbs, and constants in `.sl3` / `.sr3` seed files without an ID receive an auto-assigned System-block `l<id>` written onto a dedicated comment line immediately before the declaration:
```text
: @dc l8590012345
pub l/u8/dcmmMagic b"DcMM/0".

: @dc l8590012346
pub v/b/hasDcmmMagic l/u8/buf
    startsWith l/u8/buf l/u8/dcmmMagic.
```
- **Identity anchor without revision churn**: The generator reads `: @dc l<id>` to preserve the item's permanent graph identity across body edits (`Dc 591 "Supersedes"`), renames, or file reordering, **while stripping `: @dc ...` lines from the emitted Token Dc body and content-change hash** so inserting `: @dc l<id>` never triggers a second graph revision. When rendering Token Dcs back to ASCII source, `: @dc <id>` is reconstructed from the node header.

### 4.3 Verb Syntax & Local Bindings (`let`, `set`, `immu`, `const v/...`)
```text
v/RETURN/name TYPE/param1 TYPE/param2 ...
    test optional test label
        in ARG1 ARG2
        out EXPECTED
    BODY_STATEMENT_1.
    FINAL_EXPRESSION.
```
- An inline single-statement body uses `}` after the parameter list and still ends with `.` (or `;`):
  `v/b/nne i64/a i64/b } ne i64/a i64/b.`
- **Explicit parameter-list closing (zero hidden arity-based mid-line closing, no variadic arguments)**:
  - Open parameter lists in StageL 3 and StageR 3 **never** close mid-line based on verb arity, and StageL 3 has **no** variadic operators (`and`, `or`, and `concat` are strictly binary).
  - Every open call or prefix form stays open until closed by:
    1. `}` (`::` in `.sli3`/`.sri3`) inline before another sibling token on the same line (e.g. `add mul /a /b } sub /c /d.`, `if eq /c dc:254 } set /found true } nop.`),
    2. `.` (`;`) at statement end,
    3. Inline `elif` / `else` (inside an inline `if`), or
    4. Newline with dedent (`next_col < line_indent + 4 * (same_line_depth + 1)`).
  - Atomic expressions (`true`, `false`, `nop`, `fault`, `break`, `continue`, typed numeric/byte/Dc literals, and `/var` value references) do not open parameter lists and do not take `}`.
- **Anonymous routine value nodes (`Dc 2240 "Begin routine"`..`Dc 2241 "End routine"`) & `rec` (`Dc 2242 "Enclosing routine"`)**:
  - Top-level routines in the System graph store their executable `(return type, parameter list, body)` separately as content-addressed `Dc 2240 "Begin routine"`..`Dc 2241 "End routine"` value nodes for deduplication, and `Dc 2211 "Begin routine call"`..`Dc 2212 "End routine call"` accepts `([2240:] | [identifier] | [atom_dc]) [el_expr]* 2212` at the Token-Dc level.
  - In **StageL 3 `.sl3` ASCII source**, inline anonymous routine calls (`v/RETURN PARAM* } BODY } ARG*`) are intentionally disallowed (use a local named routine `const v/RETURN/name ...` instead; `dc_tokens_to_sl3` desugars any raw `Dc 2211` `[2240:]` call into a local `const v/...` declaration + call). StageR 3 `.sr3` supports inline anonymous routine calls (`sr3.md` Section 5.5) and lowers them to StageL 3 local named routines via `f1681`.
  - An anonymous routine (`Dc 2240`..`Dc 2241`) may appear **only** as a graph routine value node or as the immediate static callee of `Dc 2211`..`Dc 2212`; uncalled anonymous routines cannot be stored in variables, passed as arguments, returned, or placed in data structures (first-class function values remain deferred to EM3).
  - Inside any routine (`Dc 2203 "Begin routine declaration"`..`Dc 2204 "End routine declaration"` or `Dc 2240 "Begin routine"`..`Dc 2241 "End routine"`), calling `rec ARG*` (encoded as `Dc 2211` `Dc 2242 "Enclosing routine"` `ARG*` `Dc 2212`) invokes the innermost enclosing routine, preserving tail-call optimization and keeping `Dc 2240`..`Dc 2241` value nodes completely independent of the outer entity's name or Dc ID (while keeping `Dc 599 "Self reference"` strictly in `.Semantic:Pattern`, with read-only compatibility retained for pre-`Dc 2242` historical pins).
- Prefix calls have fixed arity. Verb signatures in a block are collected before parsing bodies so forward and mutually recursive calls work throughout the enclosing block.
- **Fixed-arity exact-parameter-type implementation dispatch & single-definition constant names**:
  - Multiple top-level (`v/...` / `pub v/...`) or `use`-imported routines may share an identifier **iff** they have the **exact same parameter arity** and **pairwise-distinct concrete parameter type tuples** `(T_1, ..., T_n)`. Return-type-only overloading and arity overloading are prohibited, no identifier may denote both a constant and a routine, and a call with a `never` argument (`fault`, `return`, `break`, `continue`) must still select a **unique** candidate overload.
  - Constant and variable names have **at most one definition** in scope (constant-by-type overloading is disallowed; use descriptive camelCase names such as `i32Min` / `i64Min` so `/i32Min` is always unambiguous).
  - Nested lexical routines (`const v/...` inside a verb or indented block) and local bindings (`let` / `immu`) remain strictly non-overloaded and non-shadowing.
  - Each overloaded top-level routine receives its own System-block `l<id>` node, and calls/references inside System-graph bodies resolve statically at compile time to direct `dc/l<id>` references with zero runtime dispatch overhead.
- **Optional type prefix on value references (`/name` vs `TYPE/name`)**:
  - Value reads (`Dc 2202 "Typed value reference"`) may omit the type prefix (`/lhs`, `/dc/l8589978241`), inferring the type from the single declaration in scope, or include an explicit type annotation (`u32/lhs`, `i32/dc/l8589978241`), which the validator verifies against the declared type.
  - Explicit types remain mandatory on all new binding declarations (`let`, `immu`, `const`, `pub`, routine parameters, and `foreach` element bindings).
- **`: @stagel-internal` stage-boundary gating (`Dc 2006 "System programmatic item category: StageL internal item"` + `Dc 2737 "Is a member of"`)**:
  - Top-level Stage 1 bootstrap/StageL-only declarations marked with a leading `: @stagel-internal` directive comment (tokenized as a leading `Dc 2006 "System programmatic item category: StageL internal item"` prefix on `el_module_item` and stored on the allocated graph entity as `(Dc 2737 "Is a member of", subj, Dc 2006)`, e.g. `modStageLInternal`, `assertStageLInternal`, and checked trapping arithmetic helpers) are permitted only in `stage_1_impls/` and prohibited from being declared, `use`-imported (including with `as` or `dc/`), or referenced in `stage_2_impls/`, `impls/`, or `.sr3` files—without matching or coupling to any ASCII identifier suffix.
- **Namespace-scoped identifier validation across StageL 3 and StageR 3**:
  - Any valid `[A-Za-z_][A-Za-z0-9_]*` identifier is permitted for `/`-prefixed bindings, named struct fields, enum variants, and `use`-imported items (so words such as `in`, `out`, `s`, `b`, `len`, `type`, or `error` remain usable in delimited contexts without a global reserved-word table).
  - Type declarations (`struct`, `brand`, `type`, `enum`) reject the built-in type keywords (`BUILTIN_TYPE_WORDS`, checked ASCII case-insensitively), and routine declarations (`v/RETURN/name`) reject the built-in head forms and core verbs (`BUILTIN_HEAD_WORDS`, checked ASCII case-insensitively). Both tables are unified across StageL 3 and StageR 3 so every valid identifier on a StageL 3 declaration remains valid in StageR 3 (preserving the narrow StageL 3 bootstrap exception for `std/bytes::{explode, implode}`), while `struct` declaration and field/slot syntax differs by dialect (positional `struct NAME: T_0 ... .` in `.sl3` vs. named-field `struct name: T_0/f_0 ... .` in `.sr3`).

Inside a verb or indented statement block:
1. **`let TYPE/name [EXPR]`** — Declares a new **mutable** local variable in the current block and returns `void` (unit).
   - With `EXPR` (`let u32/x u32:0.`): declares and initializes `x`.
   - Without `EXPR` (`let u32/x.`): declares `x` in an uninitialized state; `x` **must** be definitely assigned via `set` on all control-flow paths before any read (including reads via nested verbs that capture `x`). Reading a potentially uninitialized `let` variable is a **compile-time error**.
   - Once declared with `let`, `name` **cannot** be re-declared in the same block or shadowed in nested scopes within that block; mutate it with `set`.
2. **`set [/name | TYPE/name] EXPR` (`Dc 2201 "Assign mutable binding"`)** — Mutates an already-declared `let` variable `name` and returns `void` (unit). `set` may **never** change an existing variable's declared type (if `TYPE/name` is written, `TYPE` must equal `name`'s declared type, and `EXPR` must match that type). Using `set` on an `immu` / `const` / `pub` binding, parameter, `foreach` element binding, or undeclared identifier is a **compile-time error**.
3. **`immu TYPE/name EXPR` / `const v/RETURN/name ...`** — Declares a **runtime-immutable** local value binding (`immu TYPE/name EXPR`, mandatory initializer, tokenized to `Dc 2199 "Declare constant binding"`, aligned with EM3's runtime `immu` vs. compile-time `const` split) or compile-time nested routine (`const v/RETURN/name ...`; bare `v/...` is top-level-only, and local value `const TYPE/name` is disallowed) in the current block and returns `void` (unit). Re-declaration, shadowing, and mutation via `set` are prohibited.

---

## 5. Expression-Oriented Control Flow & Tail Calls

Every normally completing construct is an expression returning a value:
- **Indented blocks (`+4` spaces ended by dedent, `Dc 2213 "Begin code block"`..`Dc 2214 "End code block"`; `do` does not exist)**: Routine bodies, `if` / `elif` / `else` branches, `while` and `foreach` bodies, and multi-statement `immu` / `let` / `set` / `return` initializers use `+4`-indented statement blocks ended by dedent without `do` or a trailing `}.`. Statements inside a block evaluate top-to-bottom, discarding intermediate values and returning the final expression's value (`.` and `;` do **not** suppress the final value; statements whose last token ends an indented block omit the trailing `.`).
- **`nop` (`Dc 2455 "No-op"`)**: Evaluates to unit of type `void` (`f1425`). Both `Dc 2455 "No-op"` and an empty `Dc 2213 "Begin code block"` `Dc 2214 "End code block"` pair render canonically as `nop`; a 1-armed statement `if COND` with no `else` branch defaults its `else` branch to `Dc 2455 "No-op"` (`void`).
- **`if COND THEN [else] ELSE` and `if C_1 T_1 elif C_2 T_2 ... else ELSE` (`Dc 2448 "If conditional"`)**: Evaluates `COND` (`b`), then evaluates **only** the selected branch. Result types of all branches must match, except `never` unifies with any type `T` to yield `T` (and 1-armed `if` defaults `ELSE` to `nop` of type `void`). `elif` chains desugar directly to nested `Dc 2448 "If conditional"` nodes in the `ELSE` slot (requiring `else` before the final fallback of an `elif` chain while leaving `else` optional on single-line 2-way `if`, and formatting multi-line conditionals with flat `if` / `elif` / `else` alignment and `+4`-indented statement branches).
- **`while COND` + `+4`-indented `BODY` (`Dc 2449 "While loop"`)**: Repeatedly evaluates `COND` (`b`) and `BODY` (`void`); returns `void` when `COND` is `false` or `break` executes.
- **`foreach T/elem: LIST` + `+4`-indented `BODY` (`Dc 2450 "For each"`)**: Uses `:` immediately after the bound `T/elem` variable, evaluates `LIST` (`l/T`) once (iterating a snapshot), and evaluates `BODY` (`void`) for each element with read-only non-shadowing `T/elem` bound (`: ~ [stagel_type] [identifier] [el_expr] [el_expr]`), supporting arbitrary nested `foreach` loops. (Distinct from declarative graph-relationship `Dc 638 "Distribute statement over each element"` + `Dc 639 "This element"`.)
- **`break` (`Dc 2451 "Break loop"`) / `continue` (`Dc 2452 "Continue loop"`)**: Type `never`; target the nearest enclosing loop within the current verb (cannot cross a verb boundary).
- **`return [EXPR]` (`Dc 2453 "Return from routine"`)**: Type `never`; immediately returns `EXPR` (or `absent` `Dc 316 "Optional value absent"` for `void` routines). A call in `return CALL` is in tail position.
- **`fault` (`Dc 2454 "Fault trap"`)**: Type `never`; deterministically aborts execution with an unrecoverable trap.

### Mandatory Constant-Stack Tail Calls & Lexical Capture Lowering
- **Tail-position guarantee**: Any direct call whose result is returned directly by the enclosing verb—including at the end of a verb body, inside `return`, at the end of a tail-position indented statement block, or in any branch of a tail-position `if` / `elif` / `else` (or StageR 3 `match`)—**must not grow the WASM call stack**, including across mutual recursion (`Dc 665 "WASM return_call"`).
- **Lexical capture**: Named nested verbs capture shared bindings from their **definition site**, not their call site; mutations via `set` are visible to all readers/writers sharing that binding, and bindings never outlive the defining verb invocation in StageL 3 / StageR 3.
- **WAT lowering without leaking linear memory across tail calls**:
  - Uncaptured `immu` and `let` locals live in native WASM locals.
  - Only bindings actually captured by a nested verb are placed in a small linear-memory **shadow frame** allocated on entry to the defining verb and popped before returning.
  - When verb `F` makes a tail call to `G`:
    - If `G` is **not** nested inside `F` (so `G` cannot reference `F`'s shadow frame), `F` pops its shadow frame **before** executing `return_call $G`, preserving both constant WASM call stack **and** constant shadow-stack memory!
    - If `F` calls a nested child `H` in tail position where `H` captures `F`'s frame, `F`'s shadow frame remains live as `H`'s lexical environment; if `H` tail-calls itself or siblings within `F`, no new shadow frame is allocated for `F`.

### Lowering EM3 First-Class Functions Without New `.WASM` Table Dcs
StageL 3 and `.WASM` (`Dc 1927 "Begin WASM program"`..`Dc 1928 "End WASM program"`) intentionally omit user-authored WASM `table` and `elem` sections. EM3 first-class closures compile cleanly through StageR 3 / StageL 3 via **typed defunctionalization**:
1. An EM3 closure value of type `v/R[A, B]` lowers to a 2-field runtime record `{ fn_id: u32, env_ptr: u32 }` (with `env_ptr` pointing to a heap-allocated capture record).
2. For each distinct closure signature `(A, B) -> R` in the program, the compiler synthesizes one direct-call dispatcher function `__dispatch_R_A_B(fn_id, env_ptr, a, b)` using `Dc 661 "WASM br_table"` + `Dc 665 "WASM return_call"` to jump in `O(1)` time and `O(1)` stack space to the concrete lifted target function.

---

## 6. Core Built-in Verbs vs. Standard Library Verbs

Operands evaluate strictly **left-to-right** (except short-circuiting `if`, `and`, `or`) in **VSO (Verb–Subject–Object)** prefix order. Core Token Dc built-in verbs below are type-directed over fixed primitive families (`categories/em.csv` across `.EM Builtins` and `.EM StageL`), while top-level and `use`-imported StageL 3 verbs support fixed-arity exact-parameter-type implementation dispatch across distinct concrete parameter tuples. Higher-level routines that can be written performantly in StageL 3 (`mod`, `can*`, `explode`, `implode`, `assert`) are Stage 1 library verbs (`stage_1_impls/std/`) rather than core Token Dcs.

### 6.1 Checked & Wrapping Arithmetic (`u8`, `i32`, `u32`, `i64`, `u64`)
Invalid checked arithmetic (overflow, division/remainder by zero, or signed `MIN / -1` and `MIN % -1`) terminates evaluation with a deterministic fault (**never** silent two's-complement wrapping):
- `add X Y` (`Dc 2512 "Add (faulting)"`), `sub X Y` (`Dc 2513 "Subtract (faulting)"`), `mul X Y` (`Dc 2514 "Multiply (faulting)"`), `div X Y` (`Dc 2515 "Divide (faulting)"`), `rem X Y` (`Dc 2516 "Truncating remainder (faulting)"`) -> `(T, T) -> T`
  - `div` and `rem` truncate toward zero across all integer types (`u8`, `i32`, `u32`, `i64`, `u64`), faulting when `Y == 0` or signed `X == MIN && Y == -1`.
- `neg X` (`Dc 2517 "Negate (faulting)"`) -> `T -> T` (signed `i32`, `i64` only; faults on `i32::MIN` / `i64::MIN`).
- Explicit modular two's-complement wrapping arithmetic (`2^width`, never faulting; needed for hashing, PRNGs, and multi-limb StageR `i128`/`u128`/`int` lowering):
  - `wrapAdd X Y` (`Dc 2518 "Wrapping add"`), `wrapSub X Y` (`Dc 2519 "Wrapping subtract"`), `wrapMul X Y` (`Dc 2520 "Wrapping multiply"`) -> `(T, T) -> T`.
- **Standard library arithmetic (`stage_1_impls/std/{math,u128,i128,bigint,rat}.sl3` and Stage 2 overlays `stage_2_impls/std/math.sr3`, not core Token Dcs)**:
  - StageL-internal Euclidean modulus (`modStageLInternal` across `u8`, `i32`, `u32`, `i64`, `u64`, restricted to `stage_1_impls/`), single-definition camelCase integer bounds constants (`u8Min`, `u8Max`, `i32Min`, `i32Max`, `u32Min`, `u32Max`, `i64Min`, `i64Max`, `u64Min`, `u64Max`, `i128Min`, `i128Max`, `u128Min`, `u128Max`), total pre-check predicates (`canAdd`, `canSub`, `canMul`, `canDiv`, `canNeg`), and unified parameter-type-dispatched overloads across core integers (`u8`, `i32`, `u32`, `i64`, `u64`) and Stage 1 carriers (`i128Val`, `u128Val`, `bigInt`, `ratVal`)—covering `add`, `sub`, `mul`, `neg`, `div`, `rem`, `truncRem`, `mod`, wrapping `wrapAdd`/`wrapSub`/`wrapMul`/signed `wrapNeg`, relational `eq..ge`, bitwise/shifts `bitAnd`/`bitOr`/`bitXor`/`bitNot`/`shl`/`shr`/`clz`/`ctz`/`popcnt`, and unsigned-only `rotl`/`rotr`, plus Stage 2 `min`/`max`/`signum`/`abs`/`gcd`/`lcm`—are exported from `std/math` and the individual type modules (with `try*` tuple-returning total helpers where checked/StageR-ABI semantics apply). Explicit-`fault` arithmetic/shift routines are tagged `may_fault` transitively and rejected in `.sr3`, `stage_2_impls/`, and `impls/`.

### 6.2 Bitwise, Shift, Rotate, and Bit-Count Operations (`u8`, `i32`, `u32`, `i64`, `u64`)
- `bitAnd X Y` (`Dc 2521 "Bitwise AND"`), `bitOr X Y` (`Dc 2522 "Bitwise OR"`), `bitXor X Y` (`Dc 2523 "Bitwise XOR"`) -> `(T, T) -> T`
- `bitNot X` (`Dc 2524 "Bitwise NOT"`) -> `T -> T`
- `shl X COUNT` (`Dc 2525 "Shift left (faulting)"`), `shr X COUNT` (`Dc 2526 "Shift right (faulting)"`) -> `(T, u32) -> T`
  - `COUNT` must satisfy `COUNT < bit_width(T)` (`8`, `32`, or `64`); out-of-range shift counts fault rather than silently masking `COUNT`.
  - `shr` performs logical zero-fill right shift on unsigned types (`u8`, `u32`, `u64`) and arithmetic sign-extending right shift on signed types (`i32`, `i64`).
- `rotl X COUNT` (`Dc 2527 "Rotate left"`), `rotr X COUNT` (`Dc 2528 "Rotate right"`) -> `(T, u32) -> T` (unsigned `u8`, `u32`, `u64`).
- `clz X` (`Dc 2529 "Count leading zeros"`), `ctz X` (`Dc 2530 "Count trailing zeros"`), `popcnt X` (`Dc 2531 "Population count"`) -> `T -> u32` (single-instruction WASM bit-scan primitives, e.g. `O(1)` DcTF byte-length decoding).

### 6.3 Booleans, Equality, and Ordering
- `not P` (`Dc 2532 "Boolean NOT"`, `b -> b`), lazy `and P Q` (`Dc 2533 "Boolean AND"`, `(b, b) -> b`), lazy `or P Q` (`Dc 2534 "Boolean OR"`, `(b, b) -> b`).
- `eq X Y` (`Dc 2535 "Equal comparison"`), `ne X Y` (`Dc 2536 "Not equal comparison"`) -> `(T, T) -> b` for `b`, `u8`, `i32`, `u32`, `i64`, `u64`, `l/E`, `tup: T_0 ... ::`, and positional `struct`s (coinductive structural slot-by-slot / element-by-element equality whenever no constituent slot contains `buf/T`, including `l/T`-guarded recursive `struct`s).
- `lt X Y` (`Dc 2537 "Less than comparison"`), `le X Y` (`Dc 2538 "Less than or equal comparison"`), `gt X Y` (`Dc 2539 "Greater than comparison"`), `ge X Y` (`Dc 2540 "Greater than or equal comparison"`) -> `(T, T) -> b` for integer types `u8`, `i32`, `u32`, `i64`, `u64`.

### 6.4 Explicit Numeric Conversions (Colon-Disambiguated Target Type First)
All 20 numeric widening/narrowing conversions and 4 same-width bit reinterpretations write `<TARGET_TYPE>:` first in source (`conv TARGET_TYPE: X`, `bitcast TARGET_TYPE: X`) and tokenize to **two** VSO built-in verbs (`: ~ [el_expr] [stagel_type]`):
- `conv TARGET_TYPE: X` (`Dc 2541 "Convert value (faulting)"`): Lossless when widening (`u8 -> u32/i32/u64/i64`, `u32 -> u64/i64`, `i32 -> i64`); checked narrowing (faults when `X` is outside `TARGET_TYPE`'s range).
- `bitcast TARGET_TYPE: X` (`Dc 2542 "Bitcast value"`): Lossless same-width bit-pattern reinterpretation (`i32 <-> u32`, `i64 <-> u64`; never faults).

### 6.5 Immutable Lists (`l/T`), Local Builder Buffers (`buf/T`), Host Capabilities, and Library Helpers
- **Immutable list construction & sequence operations**:
  - `l/T: ELEM_1 ... ::` (`Dc 2578 "Begin StageL list"`..`Dc 2579 "End StageL list"`) -> `l/T`
  - `len XS` (`Dc 2543 "Sequence length"`) -> `l/T | buf/T -> u64`
  - `get XS IDX` (`Dc 2544 "Get element (faulting)"`) -> `(l/T | buf/T, u64) -> T` (0-based; faults when `IDX >= len XS`)
  - `slice XS START END` (`Dc 2545 "Slice sequence (faulting)"`) -> `(l/T, u64, u64) -> l/T` (half-open `[START..END)`; faults unless `START <= END <= len XS`)
  - `concat A B` (`Dc 2546 "Concatenate sequences"`) -> `(l/T, l/T) -> l/T`
- **Mutable local StageL builder buffers (`buf/T`, enabling `O(N)` construction & `O(1)` lookup tables without hidden refcounting)**:
  - `bufNew T: CAP` (`Dc 2580 "StageL buffer new"`) -> `buf/T` (empty buffer with `u64` initial capacity `CAP`)
  - `bufFill VAL LEN` (`Dc 2581 "StageL buffer fill"`) -> `buf/T` (buffer of length `LEN` initialized with `VAL`)
  - `bufPush BUF VAL` (`Dc 2582 "StageL buffer push"`) -> `void` (amortized `O(1)` append; faults if `BUF` is frozen)
  - `bufExtend BUF LIST` (`Dc 2583 "StageL buffer extend"`) -> `void` (bulk `memcpy` append of `l/T`; faults if `BUF` is frozen)
  - `bufSet BUF IDX VAL` (`Dc 2584 "StageL buffer set (faulting)"`) -> `void` (`O(1)` in-place element write at `IDX < len BUF`; faults if out of bounds or frozen)
  - `bufFreeze BUF` (`Dc 2585 "StageL buffer freeze"`) -> `l/T` (`O(1)` zero-copy conversion to immutable `l/T`, marking `BUF` frozen so later mutations fault)
- **Host capability requests**:
  - `requestCapability REQ` (`Dc 2616 "Request host capability"`) -> `l/u8 -> l/u8`
- **Standard library sequence & assertion helpers (`stage_1_impls/std/{bytes,assert}.sl3`, not core Token Dcs)**:
  - `explode` and `implode` in `stage_1_impls/std/bytes.sl3` are total linear-time byte-slice splitting and joining verbs built over `slice`, `bufNew`, `bufPush`, `bufExtend`, and `bufFreeze`: when `sep` is non-empty, `explode` retains leading, trailing, and adjacent empty slices (`implode sep (explode sep x) == x`); when `sep` is empty (`b""`), `explode` splits `input` into individual 1-byte slices (`explode b"" b"" == []`, `explode b"" b"abc" == [b"a", b"b", b"c"]`). `assertStageLInternal` in `stage_1_impls/std/assert.sl3` (`if /cond nop fault`) is gated to `stage_1_impls/`.

### 6.6 `n`-Ary Tuples (`tup: ... ::`) and Positional `struct`s
- **Construction**:
  - `tupNew: ELEM_0 ... ELEM_{n-1} ::` (`Dc 2215 "Begin n-ary tuple list (ordered, contiguous, typed slots, length n)"`..`Dc 2216 "End n-ary tuple list"`) evaluates `n >= 0` slot expressions left-to-right and returns an immutable `tup: T_0 ... T_{n-1} ::` value (`Dc 2672 "Built-in type identifier: Tuple"`).
  - `structNew NAME: ELEM_0 ... ELEM_{n-1} ::` (`Dc 2219 "Begin positional struct value"`..`Dc 2220 "End positional struct value"`) evaluates `n >= 1` slot expressions left-to-right and returns an immutable nominal positional `struct` instance (`Dc 2673 "Built-in type identifier: Struct"`).
- **Constant-index field access & functional update**:
  - `field BASE u32:IDX` (`Dc 2547 "Get positional field"`) reads zero-based compile-time integer slot `IDX` (`0 <= IDX < n`) from an `n`-ary tuple or positional `struct` in `O(1)` time.
  - `with BASE u32:IDX NEW_VAL` (`Dc 2548 "With positional field"`) evaluates `BASE` then `NEW_VAL` left-to-right and returns a new tuple or positional `struct` with slot `IDX` (`0 <= IDX < n`) replaced by `NEW_VAL`.

---

## 7. Entry-Point & Dc-WASM Linear-Memory Mailbox ABI

Every compiled StageL 3 `.WASM` program executes inside `DcWasmSession` (`src/formats/dcstring/converters/wasm.rs`) using the standard 32-byte mailbox header at linear-memory addresses `0..32`:

| Byte Offset | Type | Name | Description |
| :--- | :--- | :--- | :--- |
| `0..4` | `u32` LE | `MB_IN_PTR` | Byte offset of host-provided DcTF input payload (`>= 32`, placed above static data segments) |
| `4..8` | `u32` LE | `MB_IN_LEN` | Byte length of input payload |
| `8..12` | `u32` LE | `MB_OUT_PTR` | Byte offset of output DcTF slice (pre-initialized by host to `align8(MB_IN_PTR + MB_IN_LEN)`) |
| `12..16` | `u32` LE | `MB_OUT_LEN` | Byte length of output DcTF slice written by guest |
| `16..32` | `u128` LE | `MB_PIN_NODE_ID` | Active `Dc 641 "Global graph system block most recent node ID at time of document creation"` pin (`0` if unpinned) |

### Dynamic Heap Floor & Linear Memory Growth
- `.WASM` modules instantiate 1 initial 64 KiB page (grown automatically by `DcWasmSession::provide_input` to fit the input slice plus initial output reserve).
- Compiled StageL 3 programs **must never** hardcode a fixed heap start such as `4096`, which would collide with inputs larger than 4 KiB. Instead, on entry to `main` / `_start`, the runtime initializes its bump/arena pointer dynamically above both static data and the input buffer:
  ```wat
  ;; Dynamic 8-byte-aligned heap floor above [MB_IN_PTR .. MB_IN_PTR + MB_IN_LEN)
  (global.set $heap_ptr
    (i32.and
      (i32.add (i32.add (i32.load (i32.const 0)) (i32.load (i32.const 4))) (i32.const 7))
      (i32.const -8)))
  ```
- Allocations check remaining byte capacity against `(memory.size) * 65536` and invoke `(memory.grow ...)` on demand. Under the target supervisor memory-quota contract (tracked under `Pending Work`; currently `DcWasmSession` returns `-1` to the guest on logical `max_memory_pages` exhaustion—hitting guest `unreachable`—and raises `WasmResourceInterruption::MemoryLimitExceeded` at `physical_max_memory_pages`), when growth hits the session's logical memory quota, the host execution kernel intercepts the growth request at the supervisor boundary and **suspends the document in place without closing it** so the workspace can prompt the user (preserving the exact state for inspection, pinned replay stepping, or later approval and seamless resumption; the guest cannot catch or recover from a denied memory quota), returning `-1` -> `unreachable` strictly when the hard architectural 4 GiB WASM32 address space itself cannot grow. Small fixed-size tuples, `option/T`, `result/T`, and stack `struct`s in scalar-replaceable / `noalloc` routines lower onto unboxed WASM locals/multi-value slots or reusable stack-disciplined scratch frames rather than requiring monotonic heap bump growth on each call.

### Entry Convention & Stage 0 Built-in Linking
- A StageL 3 program used as a staged Dc/format implementation defines `v/l/u8/step l/u8/input` or `v/l/u8/main l/u8/input` (operating on raw DcTF/byte payload slices) or exports `_start` / `step` / `main () -> i32` returning Dc-WASM `StatusCode` (`0 = Complete`, `1 = YieldFrame`, `2 = RequestCapability`), writing the result slice descriptor to `MB_OUT_PTR` (`8..12`) and `MB_OUT_LEN` (`12..16`).
- All 39 non-short-circuiting StageL 3 built-in verbs and `buf/T` primitives (`Dc 2512 "Add (faulting)"`..`Dc 2532 "Boolean NOT"`, `Dc 2535 "Equal comparison"`..`Dc 2546 "Concatenate sequences"`, and `Dc 2580 "StageL buffer new"`..`Dc 2585 "StageL buffer freeze"`) have readable Stage 0 `.wat` implementations in `src/formats/dcdata/data-src/stage_0_impls/`, emitted into the System graph as `Dc 646 "In context of"` `.WASM` definitions (`tup: ... ::` and positional `struct` linear-memory pointers reuse the 32-bit pointer sequence/buffer helpers), and Stage 1 standard library namespaces (`src/formats/dcdata/data-src/stage_1_impls/std/`) are emitted as lossless StageL Token Dcs and linked directly from `SeedGraphIndex` snapshots by `src/formats/dcdata/stagel3/seed_linker.rs` across the evaluator, Rust transpiler, in-graph `Dc 1942` routine test runner (`src/formats/stagel/stagel3/graph_test_runner.rs`), and the self-hosted Stage 0 `.wat` StageL-Dc-to-WASM document transformation (`src/formats/dcdata/data-src/stage_0_impls/f1680_stagel3_to_wasm.wat`, `f1680` `StageL3ToWasm`, `@chain(2192 > 1927)`), invoked under `Dc 1938 "Resolve to pin"` and shared-quota `Dc 2608 "Convert Dc string to WASM"` by `Dc 1936 "Dc document execution kernel"`.

---

## 8. Source Formatting & Lint Rules (`validate-data-tables --format-stagel` & `ctb-lint stagel`)

Both the strict in-graph auto-formatter (`src/formats/dcdata/data-src/impls/std/formats/stager/format.sr3`, invoked via `validate-data-tables --format-stagel` / `--check-stagel-format`) and `ctb-lint stagel` (`src/formats/dcdata/data-src/impls/std/formats/stager/lint.sr3` via `src/build_support/lint/stagel.rs`, run by `./lint`) enforce the following source invariants:

1. **Strict `<= 70`-column line limit (`.sl3` and `.sr3` only, not `.em3`)**:
   - Every line in `.sl3` and `.sr3` files (including `STAGEL_AGPL_HEADER` and doc comments) must be at most `70` characters (`chars().count() <= 70`).
   - Overlong `"..."` (StageR 3) and `b"..."` (StageL 3 / StageR 3) literals are automatically split at valid escape/UTF-8 character boundaries into nested `concat` expressions so every line stays `<= 70` columns.
   - Deeply nested routines whose 4-space indentation leaves insufficient width to stay within 70 columns must be refactored (via early `return`, `continue`, or extracted helper verbs) rather than relaxing indentation.
2. **Mandatory 4-space indentation & whitespace hygiene (`.sl3` and `.sr3`)**:
   - Every indentation level uses **4 spaces** (`leading_spaces % 4 == 0`), with **no tabs** and **no trailing spaces**.
   - Multi-line top-level or nested routine parameter lists indent continuation lines **`+8` spaces** relative to the `v/...` header (`indent + 8`) so parameters are visually distinct from routine body statements (`indent + 4`), matching multi-line inline anonymous routine calls (`sr3.md` Section 5.5).
3. **Blank line before top-level verb definitions (`.sl3` and `.sr3`)**:
   - Every top-level verb definition (`v/...`, `pub v/...`, `pub dc/<sh> v/...`) must be preceded by a blank line (immediately above any attached doc comments and `: @dc l<id>` directive comment, unless at file start).
4. **Routine length limit (`<= 300` lines across `.sl3`, `.sr3`, and `.em3`)**:
   - Every routine declaration (counted from its `[pub [dc/<sh>]] v/...` header line through its terminating `.` / `;` line, inclusive) must be at most `300` lines long, capping per-edit append-only System-graph revision size and keeping helper functions modular.
5. **Repository `unwrapOr` fallback rationale lint (`: Reason for fallback: ...` across `.sl3`, `.sr3`, and `.em3`)**:
   - In Collective Toolbox repository lints (`ctb-lint stagel`, configurable per project rather than a universal language syntax requirement), every `unwrapOr` outside inline `test` blocks must be accompanied within 5 preceding lines (or inline) by a `: Reason for fallback: <why>` comment explaining why the fallback is genuine domain logic or a statically guaranteed range invariant (warning with `WITHIN_BOUNDS_WARNING` if the comment claims `"within bounds"`, `"within the bounds"`, or `"verified"`).
