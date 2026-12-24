# Execution Kernel, Dual-Layer Compute Quotas, Replay, & Tag-Soup Document Evaluation

This guide documents the permanent architectural invariants governing `Dc 1936 "Dc document execution kernel"`, historical graph pinning (`Dc 641 "Global graph system block most recent node ID at time of document creation"`), dual-layer compute-quota accounting, `WasmReplayLog` (`Dc 1943 "Begin Dc document operation session replay description"`..`Dc 1944 "End Dc document operation session replay description"`) watched and interactive "time machine" replay, forgiving user-document evaluation, and headerless WASM linear-memory IPC.

---

## 1. Minimal Stage 0 `.wat` Entry & Full-Source Bootstrap Chain

- **Keep `.wat` to the absolute bare minimum**: `src/formats/dcdata/data-src/stage_0_impls/1936_dc_document_execution_kernel.wat` is a minimal bootstrap entry stub (`initrd`). Its sole job beyond trivial configuration validation is to cold-boot the System-graph execution kernel from unlowered human-readable source in the graph via Stage 0 `.wat` `f1683` (`Bundle Stage 1 Dcs for WASM`) + `f1680` (`StageL 3 Dcs to WASM`) over `Dc 1961 "Direct raw query of System block of global graph"`.
- **Zero pre-baked compiled dependencies**: Given only the System graph, a mechanical WASM-Dc (`Dc 1927 "Begin WASM program"`..`Dc 1928 "End WASM program"`) -> standard `\0asm` binary converter, and a minimal host capability-request wrapper, an unmodified standard WebAssembly runtime must be able to execute any document from human-readable source. Native `ctb-wasm-substitutes` are strictly an optional, best-effort bit-identical accelerator.

---

## 2. Nested Kernel Execution (`HEAD` Outer -> `Pinned` Inner) & Hard Dual-Quota Replay Constraints

When running or replaying any document, **both** historic (`Pinned`) quota checkpoints and current (`HEAD`) quota enforcement are hard architectural constraints:

1. **Always enter at `HEAD` (Outer Kernel)**:
   - Execution always starts in the unpinned **latest (`HEAD`)** `Dc 1936 "Dc document execution kernel"`.
   - The outer (`HEAD`) kernel scans and resolves the target document's pin (`Dc 641 "Global graph system block most recent node ID at time of document creation"`) in-graph (with zero host-side pin-floor constants).
2. **Nested `HEAD` -> `Pinned` invocation when `P < HEAD`**:
   - When a document specifies an older pin `P < HEAD`, the outer (`HEAD`) kernel resolves the **`P`-pinned kernel** (a nested invocation of `Dc 1936` at revision `P`, or the in-graph historic compatibility kernel profile for pre-nested-kernel pins), **instruments and meters that inner kernel under current (`HEAD`) compute-quota and resource rules**, and invokes it.
   - The inner (`P`) kernel then compiles, instruments, and executes the target document under **historic (`P`) compute-quota and resource rules**.
3. **Why both quota layers are mandatory (Watched Replay vs. Interactive "Time Machine" Replay)**:
   - **Non-interactive "watched" replay**: Replays are designed to be watched end-to-end with bit-for-bit identical UI behavior. Because compute-quota exhaustion raises user-facing permission prompts (`Dc 1951 "Host compute quota grant"` / `Dc 1952 "Host interruption termination"`), changing historic quota rules without running the inner (`P`) quota layer would shift prompt ordinals and cause UI replay to diverge.
   - **Interactive diverging "time machine" replay**: Replays are also designed so a user can replay a recorded `WasmReplayLog` prefix up to a chosen point and then **jump in interactively and diverge** (for example, replaying a text-editor session up to the moment just before accidentally deleting text in order to copy the text out). Replay orchestration must therefore preserve a live, resumable session state at any prefix boundary, and **both** watched replay and diverging time-machine replay must enforce the outer (`HEAD`) quota layer so pinning to an old graph revision can never bypass resource-exhaustion or DoS fixes.
   - **Independent UI policy controls**: Outer (`HEAD` supervisor) and inner (`Pinned` document-era) quota interruptions are distinct policy layers—users will be able to configure auto-allowing one layer, prompting on the other, or disabling quotas per document as appropriate.

---

## 3. Forgiving "Tag-Soup" User Documents vs. Clean System-Block Definitions

- **System-block definitions (`src/formats/dcdata/data-src/`)** are strictly validated, typed, formatted, and linted.
- **User EM3 / Dc documents are forgiving "tag soup"**:
  - Expect real-world user documents to contain garbled or incomplete code, mojibake, and free-form mishmashes of WASM, EM3, StageR, StageL, foreign language tokens, and prose in arbitrary order.
  - Document Characters encode their own syntax and equivalences specifically so constructs can be mixed freely and continue to work on a best-effort basis.
  - When evaluating a mixed user document:
    1. If a token span makes syntactic sense under the active pinned graph (or has an active converter chain to StageR / WASM, or requires an interpreter because dynamic shenanigans make it uncompilable), convert/interpret and run it.
    2. If a token sequence does **not** make syntactic sense at its position (e.g., stray unframed WASM opcodes `Dc 647`..`Dc 1926`, unmatched delimiters, or garbled fragments), **retain and pass those tokens through literally as document content** rather than rejecting the whole document fail-closed.
  - *(Note: Full forgiving/strict mode diagnostics with warning spans—mirroring Rust `DcDocumentNavigator`—belong in the future EM3 document navigator rather than ad-hoc StageR bootstrap code; bootstrap StageR evaluators should stay simple and pass uninterpretable tokens through literally.)*

---

## 4. Headerless WASM Linear-Memory Mailbox & Native `DcMM` `WasmReplayLog` v4

- The 21-byte `DcMM` header (`DcMM\0` + 16-byte format UUID) is an **on-disk `.dcmm` file identification header**, not an IPC framing header.
- Across the 32-byte WASM linear-memory mailbox (`[in_ptr .. in_ptr + in_len)` and `[out_ptr .. out_ptr + out_len)`), payloads are passed as **headerless `DcMixed3` byte slices** (`0x80..=0x83` binary encapsulation frame tags).
- In `WasmReplayLog` schema v4 (`Dc 1945 "Execution replay schema version"` = `4`), the replay document itself is native `DcMM` (`DcMixed3`) end-to-end with **zero binary sections for protocol or structural metadata**:
  - Open `Dc 1965 "Begin pin description"`..`Dc 1966 "End pin description"` pin descriptions under `Dc 1946 "Execution kernel pin"` (or `Dc 316 "Optional value absent"`),
  - Unified semantic `Dc 1968 "Begin resource limits description"`..`Dc 1969 "End resource limits description"` (`Dc 1970`..`Dc 1979`) shared across `Dc 1936 "Dc document execution kernel"`, graph quota nodes, and replay logs,
  - Single-level quoted `:~ [string]` (`Dc 260 "Begin literal value"`..`Dc 261 "End literal value"`) guest-boundary documents (`Dc 1987 "Execution session initial input document"`, `Dc 1988 "Host capability response document"`, and `Dc 1984 "Host asynchronous push event"`) that preserve embedded `DcMixed3` `0x80`/`0x82`/`0x83` binary user/document sections directly at `1.0x` size (and keep `[data]` blobs containing `.dcmm` bytes opaque without double-deserialization ambiguity),
  - Open `Dc 1980 "Begin recorded session event"`..`Dc 1981 "End recorded session event"` critical timeline records (supporting both `Dc 1982 "Completed logical step count"` step-boundary delivery and `Dc 1983 "Operation checkpoint ordinal"` intra-step deterministic push preemption, failing closed on unknown critical clauses), and
  - Ancillary `Dc 1985 "Begin recorded session observation"`..`Dc 1986 "End recorded session observation"` non-input observation records (preserved losslessly on projection and safely skipped by minimal replay engines).
- `WasmReplayLog` readers permanently support untouched `v1`–`v3` `.dcmm` files (`!`-deprecated `Dc 1947`..`Dc 1950` and `Dc 1953`) without file migration.

---

## 5. Host & In-Graph Replayability Risks During Refactoring

When refactoring host Rust or in-graph (`.wat` / `.sl3` / `.sr3` / `.em3`) code, preserve these invariants so historical pins and `WasmReplayLog` traces never silently diverge:

### Host Refactoring Risks
1. **Dc-WASM Lowering & Linear-Memory Layout (`src/formats/dcstring/converters/wasm.rs`, `module_encoder.rs`, `session.rs`)**:
   - Changing `.wasm` section encoding, LEB128 layout, static data offset (`32`), or `base_io_offset` alignment (`>= 256`, 8-byte aligned) shifts guest pointers, `Sha256(wasm_bytes)` keys, and V2 checkpoint ordinals. Any intentional change here must bump `BootstrapKernelVersion` (`V1 -> V2`) rather than mutating `V1` in place.
2. **Deterministic WASM Subset & `Dc 1961 "Direct raw query of System block of global graph"` (`src/formats/dcstring/navigator/policy.rs`, `src/formats/dcdata/minimal_query.rs`, `src/runtime/supervisor_admission.rs`)**:
   - WASM passed to the interpreter must be filtered/validated to a versioned/pinned known-safe deterministic subset (`BootstrapKernelVersion::is_frozen_v1_deterministic_wasm_token`, excluding non-deterministic float/undefined opcodes), never an unpinned `HEAD` allowlist, and `SystemSupervisorAdmission::scan_first_pin_description` (`initrd` phase) scans strictly under frozen `BootstrapKernelVersion::V1` Short-Dc framing rules rather than `HEAD` `DcRole` queries.
   - `Dc 1961 "Direct raw query of System block of global graph"` (`MAX_RAW_POSTING_PAGE_LIMIT = 4096`, ascending `node_id` order, exact token framing) is re-executed live during replay and is frozen under `BootstrapKernelVersion::V1`.
   - **Authoritative `Dc 1946 "Execution kernel pin"` & blocking graph resolution**: Replay validates consistency between `Dc 1946 "Execution kernel pin"`, any inline `Dc 641 "Global graph system block most recent node ID at time of document creation"` pin, `DcWasmSession::most_recent_node_id()`, and the active `SyntaxRuleResolver` (automatically narrowing `HEAD` resolvers to `Dc 1946`). When canonical graph/node resolution cannot currently be completed (`WasmGraphResolutionBlocked`: unavailable graph/history/nodes, tombstoned node, or host policy block), `ExecutionContext` freezes the `DcWasmSession` in place at its pending `RequestCapability` yield (`WasmTraceEvent::GraphResolutionBlocked`) without delivering an error record or mock value to the guest.
   - **Pure WASM cache transparency & mid-step `OuterSupervisor` clamping**: Both `PURE_WASM_RESULT_CACHE` and `PURE_WASM_CONVERSION_CACHE` include `(max_memory_pages, physical_max_memory_pages, max_table_elements, physical_max_table_elements)` in their keys so failed `memory.grow`/`table.grow` (`-1`) branches cannot poison looser ceilings, and `DcWasmSession::step_bytes` clamps worker step quanta to `min(inner_remaining, outer_remaining)` so `QuotaLayer::OuterSupervisor` enforces mid-step without shifting `QuotaLayer::PinnedDocument` `op_ordinal`s.
3. **Pre-Dc Text Conversion & `.em3` `@pin(...)` Pre-Scan**:
   - `.em3 -> Dc` conversion lives in-graph and faithfully converts file contents without auto-stamping `Dc 641 "Global graph system block most recent node ID at time of document creation"`. Text `.em3` files place an optional `#!/usr/bin/env ctoolbox` shebang on line 1, optional `@pin(...)` **before** `@EM3Syntax(...)` (per `src/formats/stagel/docs/em3.md`), so the pre-scan resolves the pinned converter before interpreting `@EM3Syntax(...)` or `Lang_*`; `Dc -> .em3` lifts `Dc 641 "Global graph system block most recent node ID at time of document creation"` back into `@pin(...)`.
   - **Dual-quota compilation boundary**: Outer (`HEAD`) compilation (`compileDocumentWithNestedKernel` / `Dc 2608`) is metered strictly under `QuotaLayer::OuterSupervisor`, while the compiled target document's `DcWasmSession` starts with `0` pre-consumed `QuotaLayer::PinnedDocument` units (see `notes/memories/nested-kernel-dual-quota-replay.md`).
4. **Effectful `Dc 2616 "Request host capability"` Vocabularies (`Dc 1957`..`Dc 1959`)**:
   - Once sub-operation `[atom_dc]` schemas are defined for `Dc 1957 "Host filesystem operation"`, `Dc 1958 "Host network operation"`, and `Dc 1959 "Host clock or timer operation"`, those schemas are permanent append-only contracts for diverging "time machine" replay.

### In-Graph Refactoring Risks
1. **`graph_to_rust` Native Substitutes (`Auto`) vs. `Dc f1680 "StageL 3 Dcs to WASM"` (`ForceTinyWasm`) Parity**:
   - Any optimization to `GraphSubCtx` or `CtbList<T>` (such as `O(1)` in-place CoW `&mut` buffer reuse) must preserve 100% identical `ctx.deduct(...)` counts, costs, and `op_ordinal` checkpoints relative to `Dc f1680 "StageL 3 Dcs to WASM"` WASM execution.
2. **Hardcoded `: @dc l<id>` Anchors & Acyclic Bootstrap Chain**:
   - Migrating `.sr3` routines to `.em3` must preserve hardcoded entity IDs (`l8590058664` `kernelEntryDcs`, `l8590013773` `prepareDisplayFrame`, `l8590015101` `renderFrameToTeletypeDcs`, `l8590058656` `instrumentWasmModuleMailbox`) via `Dc 591 "Supersedes"` rather than allocating new entity IDs, and must keep the live-graph bootstrap chain acyclic without requiring `system_graph_history.rsrc`.
3. **System-Block Pin Scope & History Availability**:
   - `Dc 641 "Global graph system block most recent node ID at time of document creation"` and `Dc 1946 "Execution kernel pin"` currently pin only the System block (`l8589934592..=l17179869183`), and replaying superseded pins requires `system_graph_history.rsrc` (or on-demand history fetch).

---

## 6. Zero Stringish Cross-Node References (`SL3` / `SR3` / `EM3`)

From `src/formats/stagel/docs/em3.md` (and `notes/memories/dc-runtime.md`):

- **Anything referenceable outside a single `DcMM`/graph document** (exported types, routines, module imports, and built-in/`std` error or `enum` variants) must be referenced in stored Token Dcs **strictly by immutable graph Dc identity**—Short Dcs for core built-ins (allocated only after explicit prior operator approval per Short Dc) and System-block `l<id>` / local `L<id>` entity Dcs for `std/*` and user items, with human-readable names attached via graph statements (`Dc 584 "Has a"` `Dc 574 "Programmatic identifier"`).
- **Never** identify cross-node items by stringish or mutable identifiers (such as StageR 3's legacy `Dc 2238 "Error tag value"` `[identifier]`). Stringish identifiers are strictly for single-document-local bindings/labels, preventing renames in one file from silently breaking or hijacking other documents. For StageR 3 and EM3 Token Dcs, top-level `: @dc` `struct` fields, `enum` variants, and built-in/`std` `error` variants must all carry immutable Dc identities (`l<id>` / `L<id>` or approved Short Dc).
- **Module-private top-level `: @dc` `struct`s and `enum`s DO cross graph node boundaries**: Because every top-level routine, constant, and type in a System-graph `.sr3` module is decomposed into its own separate System-block `l<id>` graph node (`graph.sr3`, `graph_reconcile.rs`), even a module-private top-level `: @dc l<id>` `struct` or `enum` is referenced across graph node boundaries by the module's separate `l<fn_id>` routine nodes. Therefore, fields and variants of **all** top-level `: @dc` `struct`s and `enum`s (not only `pub` ones) receive their own `: @dc l<member_id>` entities (with `Dc 574 "Programmatic identifier"` scoped via `Dc 646 "In context of"` `l<parent_type_id>` and optional `Dc 573 "Description"`), and their `Dc 611 "Canonical decomposition"` value nodes strip embedded member names and comments while rewriting `structNew`, `field`, `with`, enum variant constructors, and `match` arms to `[atom_dc]`. String `[identifier]` fields and variants remain valid for un-assigned standalone single-document modules, historic nodes, and function/block-local types that never cross a graph node boundary.
- **StageR bootstrap isolation**: EM3 is **not** constrained to StageR 3's bootstrap-only types (such as StageR's string-tag `Dc 2238 "Error tag value"` 11-tag `error`—StageR bootstrap types may be isolated under `std/bootstrap` while primary EM3 built-ins and `std/*` expose idiomatic Dc-backed interfaces and error variants).

# Operator notes about node access

- Documents can request a node or query result from the host.
- For a given graph and pin, the canonical outcome of such a request is fully deterministic and infallible, from the perspective of a document that's running (whether the first time, or when being replayed).
- However, there are cases where in practice that canonical outcome either is not currently known, or cannot be known:
  - If the graph is not available (None seed_graph, for instance).
  - If the node or query depends on parts of the graph that are not available, or indices that are not available and cannot be computed without nodes that are not available locally (for instance, if the computer is offline and the required nodes are only available on another computer).
  - If (for a local or team graph), the node has been deleted and replaced with a tombstone.
  - If the node is blocked by the user's or company's policies or configuration, such as a confidential document.
- My intent is that node retrieval or graph queries are, from the perspective of a document, deterministic, infallible, and blocking. As they are blocking, if the underlying node or query cannot be resolved, the document execution will be frozen at its final state and cannot continue until the required node has been retrieved, index has been computed, etc. - and consequently, a document that, for instance, depends on a node that is not available in an offline environment, will block indefinitely.
- Later, there will need to be some asynchronous facility for a document to check for the availability of a node, or to request it start being loaded, or to check on the progress of an ongoing node retrieval; these operations and their outcomes would be recorded in replay logs. Similarly for queries. That would allow a file to be opened with a progress bar by an outer workspace document, for instance, while allowing documents in general to continue to disregard the complexities.
- **Framed vs. unframed blocking containment**: A blocked **unframed** node invocation (e.g., direct code/data node invocation or unframed `{!! ... !!}` `Dc 2302 "Interpolated raw slot"` splicing) blocks the invoking document, whereas a blocked **framed** node invocation (`Dc 1989 "Begin subdocument frame"`..`Dc 1990 "End subdocument frame"`, including **both** inline-framed `e(...)` / `Dc 2301 "Interpolated framed slot"` and block-framed references—inline-framed behaves like block-framed, *not* like unframed!) freezes only that subdocument frame and **does not block the enclosing document**. Blocking or resumption of a framed subdocument must leak zero state to the enclosing document outside of recorded replay traces (`Dc 1943 "Begin Dc document operation session replay description"`..`Dc 1944 "End Dc document operation session replay description"`), so replays remain bit-for-bit deterministic.