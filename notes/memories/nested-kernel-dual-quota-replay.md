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

## Related Files
- `notes/skills/execution-and-replay.md` — full operational guide and refactoring risk checklist.
- `notes/memories/in-graph-pin-resolution-and-replay.md` — in-graph `Dc 2608` / `Dc 1938` / `preDc2608BootstrapPin` rules.
- `src/runtime/execution_context.rs` — `QuotaLayer` and `execute_dc_document_default_with_trace` / `replay_dc_document_from_log`.
- `src/runtime/trace_dc_schema.rs` — `WasmReplayLog` (`Dc 1943`..`Dc 1944`) schema v3 (`DcMixed3`, with v1/v2 decode compatibility).
