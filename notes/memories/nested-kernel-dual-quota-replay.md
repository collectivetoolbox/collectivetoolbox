# Nested Kernel Execution (`HEAD` Outer -> `Pinned` Inner) & Dual-Layer Compute Quotas

Consolidated reference for how `Dc 1936 "Dc document execution kernel"` executes and replays pinned documents (`Dc 641 "Global graph system block most recent node ID at time of document creation"` / `Dc 1938 "Resolve to pin"`), synthesizing `notes/skills/execution-and-replay.md`, `QuotaLayer` (`src/runtime/execution_context.rs`), and operator clarifications.

## Core Rule: Always Enter at `HEAD`, Then Nest Into `P`

1. **Outer (`HEAD`) Kernel (`QuotaLayer::OuterSupervisor`)**:
   - Every document execution and replay always starts at the unpinned latest (`HEAD`) `Dc 1936 "Dc document execution kernel"`.
   - The outer kernel resolves the document's pin `P` (via `Dc 641` / `Dc 1938`), compiles/invokes the nested `P`-pinned kernel, and **meters that inner kernel under current (`HEAD`) compute-quota and resource rules**.
   - **Why `HEAD` must always meter the outer layer**: Pinning to an older graph revision `P` must **never** bypass current resource-exhaustion or DoS fixes.
2. **Inner (`P`-Pinned) Kernel (`QuotaLayer::PinnedDocument`)**:
   - When `P < HEAD`, the inner `Dc 1936` kernel at revision `P` compiles, instruments, and runs the target document strictly under **historic (`P`) compute-quota and resource rules** (e.g., `accounting_version == 2` for pins `< l8590054126`, `3` for `>= l8590054126`).
   - **Why `P` must not absorb outer `HEAD` compilation cost**: Outer `HEAD` compilation/supervision cost (`N_compile`) belongs solely to `QuotaLayer::OuterSupervisor`. The inner `PinnedDocument` session must always begin with `0` pre-consumed units against its `Dc 1947 "Effective resource limits configuration"` allowance. Otherwise, any future optimization or edit to `HEAD`'s `compileDocumentWithNestedKernel` would shift `N_compile` and alter inner `Dc 1951 "Host compute quota grant"` prompt ordinals even on pinned documents.
   - **Why unpinned runs must stamp admission `HEAD`**: An unpinned document resolves `HEAD` **once** at admission and stamps that concrete System-block watermark into `Dc 1946 "Execution kernel pin"` in `WasmReplayLog` (`Dc 1943`..`Dc 1944`), so later replays after `HEAD` advances compile and run at the recorded snapshot instead of drifting to the new `HEAD`.

## Both Replay Modes Require Both Layers

1. **Non-interactive "watched" replay**:
   - Replays UI behavior end-to-end bit-for-bit. Because compute-quota exhaustion raises user-facing permission prompts (`Dc 1951 "Host compute quota grant"` / `Dc 1952 "Host interruption termination"`), inner (`P`) quota rules must match the recording era so prompt ordinals never drift.
   - Outer (`HEAD`) quota enforcement still runs around it so watching an old replay cannot bypass modern DoS protections.
2. **Interactive diverging "time machine" replay**:
   - Replays a `WasmReplayLog` prefix up to a chosen boundary and keeps `DcWasmSession` live so the user can jump in interactively and diverge (e.g., recovering text right before an accidental deletion in an editor).
   - Both layers remain active across the prefix and live continuation.
3. **Independent UI policy controls**:
   - `QuotaLayer::OuterSupervisor` and `QuotaLayer::PinnedDocument` are independent policy layers (users can auto-allow one, prompt on the other, or disable quotas per document).
   - Distinct from operation capabilities (`Dc 1957`..`Dc 1959`): denying an operation capability returns a recoverable `err` (or mock response); denying compute quota or memory growth **pauses/halts the document in place without closing it** so it can be inspected, stepped, or later approved and resumed.

## Host Watchdog vs. Logical Kernel Limits

- `DcWasmWatchdogLimits` exists **strictly** for physical host OS/hardware ceilings (`physical_max_memory_pages`, `physical_max_table_elements`), so physical allocation exhaustion interrupts externally rather than returning WASM `-1`.
- Logical compute and output limits (`max_instructions_per_step`, `max_session_output_bytes`) belong to the supervisor/in-graph kernel policy, not a silent host watchdog override.

## Additional Design Invariants & Historical Context

1. **Two-Phase `[pin_description]` Bootstrap (`initrd -> PID 1` Analogy)**:
   - When resolving a document's leading `[pin_description]`, the outer `HEAD` supervisor acts like an `initrd`: it first locates the System-block `Dc 641 "Global graph system block most recent node ID at time of document creation"` watermark using `HEAD`'s minimal pin scanner, and then hands off full `[pin_description]` and document interpretation to the resolver/kernel at that System-block pin (`PID 1`).
   - Rationale: if multi-block pin syntax (e.g., user/workspace/shared block watermarks alongside the System-block pin) evolves in future graph revisions, older documents continue to have their full `[pin_description]` parsed by the exact era's rules they were authored against.
2. **System Compiler Cold-Start Caching vs. Metered User-Document Compilation**:
   - Cold-starting or caching the system compiler/kernel routines themselves (loading and compiling in-graph compiler infrastructure) is **excluded** from the target document's compute quota.
   - Compiling the *user document itself* (parsing, macro/transformation evaluation, typechecking, lowering) **is** metered under `QuotaLayer::OuterSupervisor` continuously with subsequent session execution (`remaining_outer = outer_limit - N_compile`), so a pathological or non-terminating document cannot freeze the workspace during compilation (analogous to Firefox's slow-script prompt).
   - Keeping `N_compile` in `QuotaLayer::OuterSupervisor` (and never in `QuotaLayer::PinnedDocument` or `WasmReplayLog` `Dc 1951 "Host compute quota grant"` / `Dc 1952 "Host interruption termination"`) guarantees that future `HEAD` supervisor optimizations never shift inner replay prompt ordinals.
   - Similarly, unpinned compilation and replay pass the resolved admission pin via an outer `[Dc 1938 "Resolve to pin", Dc 641 "Global graph system block most recent node ID at time of document creation", l<admission_pin_id>, ...doc]` request envelope unwrapped by `compileDocumentWithNestedKernel` (`l8590058662`), never mutating `doc`'s own token stream.
3. **Bootstrap Transformation Format Dcs vs. Forgiving EM3-Navigator Transformation Format Dcs**:
   - Bootstrap transformation Format Dcs (used in the Stage 0 -> StageL 3 -> StageR 3 -> `Dc f658 "EM3"` bootstrap chain) are permitted to fail early and loudly on malformed inputs as an explicit bootstrap simplification documented on those Format Dcs.
   - Interactive/forgiving `Dc f658 "EM3"` navigator or tag-soup recovery pipelines must use **distinct** Format Dcs rather than silently changing the error/recovery semantics of bootstrap transformation Format Dcs in place.
4. **Long-Term Dc-WASM Assembler Home**:
   - The primary canonical home of the Dc-WASM (`Dc 1927 "Begin WASM program"`..`Dc 1928 "End WASM program"`) assembler is in-graph; any host Rust Dc-WASM assembly path exists strictly as a minimal Stage 0 cold-boot step and must re-verify its cold-boot output bit-for-bit against the in-graph assembler once bootstrapped.

## Related Files
- `notes/skills/execution-and-replay.md` — full operational guide and refactoring risk checklist.
- `notes/memories/in-graph-pin-resolution-and-replay.md` — in-graph `Dc 2608 "Convert Dc string to WASM"` / `Dc 1938 "Resolve to pin"` / `preDc2608BootstrapPin` rules.
- `src/runtime/execution_context.rs` — `QuotaLayer` and `execute_dc_document_default_with_trace` / `replay_dc_document_from_log`.
- `src/runtime/trace_dc_schema.rs` — `WasmReplayLog` (`Dc 1943 "Begin document replay session"`..`Dc 1944 "End document replay session"`) schema v3 (`Dc f923 "Dc mixed mode, version 3 (DcTF, continuation frame tags)"`, with v1/v2 decode compatibility).
