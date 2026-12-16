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

## 4. Headerless WASM Linear-Memory Mailbox & `WasmReplayLog` `[data]` Payloads

- The 21-byte `DcMM` header (`DcMM\0` + 16-byte format UUID) is an **on-disk `.dcmm` file identification header**, not an IPC framing header.
- Across the 32-byte WASM linear-memory mailbox (`[in_ptr .. in_ptr + in_len)` and `[out_ptr .. out_ptr + out_len)`) and inside `WasmReplayLog` v2 (`Dc 1948 "Execution session initial input"` and `Dc 1950 "Host capability response"`), both sides already know the stream contract:
  - Payloads are passed and recorded as **headerless raw byte slices** (`:~ [data]`, encoded via `DcMixed2`'s direct non-base64 `TYPE_BINARY` byte span `Dc 203`..`Dc 204`).
  - Keeping `Dc 1948` and `Dc 1950` as headerless `[data]` avoids both the 21-byte `DcMM` allocation/copy tax and the `O(N)` token-escaping scan that `[string]` (`Dc 260`..`Dc 261`) would impose on high-frequency `l/u8` buffers such as 60 fps rendered raster frames.
  - `WasmReplayLog` readers retain backwards-compatible support for `schema_version == 1` logs by stripping their 21-byte `DcMM` prefix on decode.
