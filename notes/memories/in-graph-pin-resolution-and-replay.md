# In-Graph Pin Resolution, Unified Bundling, and Validated Replay

## Architectural Invariants

1. **Everything above the WASM runtime + semantics-free `Dc 1939` queries lives in-graph**:
   - All Token-Dc dependency bundling, StageL/StageR dialect detection, routine entry-module generation, Stage 0 `.WASM` KV-map prepending, converter-chain discovery, `Dc 2608` ("Convert Dc string to WASM"), `Dc 1938` ("Resolve to pin"), and `Dc 641` ("Global graph system block most recent node ID at time of document creation") pin narrowing live in the StageR 3 standard library (`std/formats/dcstring/framing.sr3`, `bundler.sr3`, `bundler_entry.sr3`, `converter_chain.sr3`, `std/formats/dcdata/graph_client.sr3`, `std/formats/transformations/stagel3_to_wasm.sr3`, `dc_to_stager3.sr3`, and `dc_to_wasm.sr3`).
   - Rust build/lint/test support (`ctb-formats-dcdata`) invokes the exact same `bundler.sr3` + `bundler_entry.sr3` implementation via `stager_host_bridge` and `sl3_rt::with_capability_handler` backed by `ctb_formats_dcdata::minimal_query::eval_minimal_system_graph_query_tokens`. Never re-implement Token-Dc bundling or dialect scanning in Rust.

2. **Frozen Pin Resolution Semantics (Zero Unpinned Fallback)**:
   - **Outermost unpinned entry**: Starts at the active graph snapshot (`HEAD` when unpinned).
   - **Pins `>= l8589993123`**: Any document pinned at `P >= l8589993123` (via leading `Dc 641` or `Dc 1938`) delegates compilation and evaluation to **pin `P`'s own StageR `Dc 2608` WASM** (lowered by pin `P`'s own `f1681` -> pin `P`'s own `f1680` over `Dc 1939` / `Dc 1940` scoped to `<= P`).
   - **Nested `Dc 1938`**: A nested `Dc 1938` inside an outer document pinned at `P_1` executes under **`P_1`'s own pinned resolver and `Dc 2608` implementation** (not `HEAD`), enforcing monotonic narrowing `P_2 <= P_1`.
   - **Historical pins `< l8589993123` (predating StageR `Dc 2608` in the graph; at `l8589979098..l8589993122` `Dc 2608` had only a Stage 0 literal-unescaper `.WASM`)**: Never fall back to unpinned `HEAD` (which can change in future revisions) or custom Rust compilers. Both `wasm.rs` (`PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID = 8_590_029_592`, `l8590029592`) and `dc_to_stager3.sr3` (`preDc2608BootstrapPinNodeId = u128:8590029592` / `delegateCallToPinnedOrBootstrapDc2608`) delegate pre-`l8589993123` snapshots strictly to the frozen floor pin `l8590029592`, executing its `Dc 1939` / `Dc 1940` capabilities against the target snapshot `P`.

3. **Capability Pin-Scoping Envelope**:
   - `graph_client.sr3` (`wrapReqWithClientPin`) scopes capability calls to an active client pin override as `[Dc 1938 [Dc 641 <pinDc>] <inner_req>]` before hashing in `capCallCached`, matching `semantic.csv`'s `: ~ [pin_description] ([value] | [atom_dc])` grammar without extra CSV schema churn and preventing cross-pin cache collisions.
   - `wasm_capabilities.rs` validates monotonic narrowing (`target_pin <= active_pin`) on every `Dc 1938`-wrapped `Dc 1939` / `Dc 1940` capability call and threads the parent session's `DcWasmExecutionBackend` (`Auto` vs `ForceTinyWasm`) into child `Dc 1940` executions.

4. **Anti-Regression Lock & Validated Replay**:
   - `wasm_substitutes_gen` enforces `enforce_no_substitute_regressions` across `--check`, incremental sync, and `--force`/full regeneration: no previously `ok:<sha256>` `@rev` entry in `src/formats/wasm_substitutes/registry.generated.rs` may ever regress to `skip` or disappear, and every StageR `Dc 2608` snapshot (`>= l8589993123`) must compile (`ok:<sha256>`, with only the single pre-StageR `_start`-ABI Stage 0 `.WASM` literal-unescaper `l8589979096` skipped by the `"step"`/`"main"` substitute ABI).
   - `src/formats/dcstring/tests/validated_pin_replay.rs` enforces bit-for-bit replay of recorded historical input/output vectors across System-graph epochs (`Stage 0 .WASM`, `Stage 1 .sl3`, pre-`Dc 2240` `Dc 2203` StageR `l8589993361..l8589998125`, post-`Dc 2240` StageR, nested `Dc 1938` `P_1 -> P_2`, and monotonic `P_2 > P_1` rejection) under both `DcWasmExecutionBackend::Auto` and `DcWasmExecutionBackend::ForceTinyWasm`.

5. **Full Source Bootstrap Chain Retained in Live Graph Nodes (Zero History `.rsrc` Dependency)**:
   - Every stage of the language bootstrap chain (`Stage 0 .WASM -> Stage 1 StageL 3 -> StageR 3 -> Tier 1 StageR 3 EM3 lowerer -> Tier 2 EM3 compiler`, plus any intermediate EM3 stage if a higher compiler pass ever uses `Core C`/`Core D` constructs beyond Tier 1's `Strict 3.0` `Core A` + `Core B` subset) **must remain permanently active in live graph nodes** (never retired into superseded history nodes or bootstrapped from an older historical compiler snapshot). A runtime with **only** the live graph bundle (without the history `.rsrc`) must always be able to bootstrap 100% of StageL, StageR, and EM3 directly from human-readable source.

## Future Design Considerations

- **Distributed graph indexing beyond single-machine triple scans**:
  - Currently `Dc 1939` ("Minimal query of system graph") answers raw node/triple queries bounded by `max_node_id` against an in-memory `SeedGraphIndex`. Graphs too large to fit on a single machine will require revisiting `Dc 1939` / capability indexing protocols to support sharded or distributed index lookups without requiring full local materialization.
- **Multi-graph & non-System global graph blocks**:
  - Current `Dc 641` and `Dc 1938` pinning exercises only the System block (`l8589934592..=l17179869183`) of the global graph. Extending pin resolution and replay across later global graph blocks (such as Wikidata imports, team/organization graphs, or federated graphs with independent watermarks/clocks) will require multi-block pin descriptors and cross-block snapshot consistency rules.

*(See `notes/skills/execution-and-replay.md` Section 5 for the full checklist of host and in-graph replayability risks during refactoring.)*
