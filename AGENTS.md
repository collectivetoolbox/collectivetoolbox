# AGENTS.md

## Critical Invariants (No Exceptions)
- **Graph is strictly append-only (NO EXCEPTIONS EVER)**:
  - The graph is **unconditionally append-only**, including uncommitted working-tree changes. Once a node ID is written to `.ctbnodes` on disk (committed or uncommitted), **never** attempt to undo, roll back, `git checkout`, `git restore`, `git reset`, `git revert`, `rm`, or `truncate` **any** `.ctbnodes` file or graph file in `assets/data/graph/`, `assets/data/graph-checksums/`, `built/graph/`, or `assets/data/graph-inbox/` (including `graph-journal.jsonl`).
  - Absolutely **never** edit the generated `.ctbnodes` files or `.ctbnbdl` files (unsplit in `assets/data/graph-bundles/` and gitignored live/history splits in `assets/data/graph-bundles/split/`) directly; all edits to them **must** go through the generator, and **must never** alter already-assigned graph IDs or the Dc statements associated with them.
  - If a generator run appends mistaken or broken statements, **only ever fix forward**: fix the CSV/StageL/WAT/generator inputs and re-run `validate-data-tables --write` so the generator appends `Dc 591` (`Supersedes`) or `Dc 592` (`Retracts`) statements on top (and if `graph-journal.jsonl` is interrupted or desynchronized behind `.ctbnodes`, run `ctb-lint recover-graph-journal`). Always run unit tests and `validate-data-tables --dry-run` before running `validate-data-tables --write`.
- **Never allocate new Short Dcs without explicit prior operator approval (NO EXCEPTIONS EVER)**:
  - The Short Dc range (`assets/dcdata/categories/*.csv` and `README.dc-blocks.csv`, excluding `categories/formats/*.csv` Format IDs and Unicode clarifications) is a small, high-importance, space-constrained address space. Every Short Dc assignment is permanent and irrevocable, and allocating into a script carves out a 32–256-ID block via `assign_and_update_dc_categories`. Unlike the 64-bit System block (`l<id>`), where routine, entity, and statement nodes have ample room and are cheap to supersede, Short Dc IDs must **never** be automatically or speculatively assigned.
  - Before adding **any** new Short Dc row to `assets/dcdata/categories/*.csv` (with blank or explicit IDs) or running `validate-data-tables --write` when unassigned Short Dc rows exist, you **must** stop, propose the exact Short Dc(s) to the operator (name, script, syntax, semantic role, and why an existing Dc or System-block `l<id>` entity cannot be used instead), and wait for explicit approval of those specific Short Dcs—even when a high-level prompt suggests adding a DcData tag or Dc construct in general.

## Collaboration, Git, and Reporting

### Workflow, Git, and Commits
- **Inspecting recent changes**: Record the starting commit with `git rev-parse HEAD`. Review committed changes with `git diff <start>..HEAD`, staged/unstaged changes with `git diff HEAD`, and new files with `git status --short`. The operator commits and pushes during work, so neither a working-tree diff nor `origin..HEAD` alone is sufficient.
- **Live operator edits**: If edits from the operator appear while you are working on files, do not revert them—re-read the files and align with the direction of those changes.
- Single giant `write_file` / `edit_file` calls risk tool errors or mid-turn context compaction losing progress. Write and edit files in small, modular chunks (~150–300 lines at a time).
- **Commit early and often**: commit every ~300+ lines or 3+ files, explicitly accepting intermediate non-buildable commits so git records *how* the work evolved and zero progress is lost on compaction.
- **Commits**: Use conventional commits ("refactor:", "fix:", etc). Keep commits small and atomic. Commit your work periodically, and when you complete a task.
  - **Commit more often**: Commit with an explanatory commit message before you start if the tree has uncommitted changes. If you've written 300+ lines or edited 3+ files (or a larger but cohesive batch edit of data files, or similar), commit all changes with an explanatory commit message, even if it doesn't necessarily build yet. It needs a record of *how* the feature evolved, not just the final product. If you've finished your turn, commit all changes with an explanatory commit message. Commit operator edits while working.
  - **No `git` operations that discard uncommitted history**: Never use `git` in a way that can lose changes or history. For ordinary source files, you should just commit any problem edits and then `git revert`, or `git checkout` with a file path, etc. to undo them, so that alternate ideas and dead ends can be considered in review — **except** for the append-only graph and graph files above, which must **never** be rolled back, reverted, or checked out under any circumstances. Make sure all edits are committed and retained in a linear history on the main branch.
- **Scope confirmation**: If a seemingly small request would require large-scale changes or significant refactoring, ask to confirm before editing, or use `/plan` mode.
- **Task continuity**:
  When working on a task, treat new user messages as additional instructions or feedback
  on the current task—not as a request to end the task—unless the user explicitly says
  “stop,” “cancel,” “pause,” or replaces the task.

  If the user asks a question during execution:

  1. Answer it briefly.
  2. Apply its implications to the current work.
  3. Continue working toward completing the original task.
  4. Do not end your turn merely because you answered the question.

  If feedback reveals the current approach is wrong, revise the approach and continue
  implementation. Do not wait for the user to explicitly say “resume.”

  Before concluding, verify that the original requested deliverable is complete.
- **Repository memory**: Write important long-term architectural or debugging notes to the `notes/memories/` folder in the repository; these are reviewed and versioned as part of the codebase.
- **Sub-agents**: When spawning or coordinating sub-agents, follow `notes/skills/subagents.md` (never use Anthropic models).
- **Ask when designing protocols or file formats** Use question tool to confirm proposed design with operator before implementing protocols or file formats, because when a revision is required, it introduces a legacy support burden, so it is important to review first.
- **Context window & compaction survival** (this rule is for Antigravity only, not for Copilot): In Antigravity, the harness compacts context abruptly and without warning, and you have **no** visibility into your current token count or context limit. (Also note: Antigravity truncates `<RULE[.../AGENTS.md]>` in the system prompt; if `<truncated ... bytes>` appears at the bottom of `AGENTS.md` in `<user_rules>`, read the remainder of `AGENTS.md` up front so no rules are missed.) For any multi-file review, audit, planning task, implementation, or refactor spanning more than ~3,000 lines or 6 files, you **must** checkpoint incrementally as you go:
  1. **Create a handoff artifact up front**: Before or immediately after your first batch of reads, create a `handoff-notes.md` artifact in the current conversation folder (not user facing; do not request feedback).
  2. **Cap read batches and append findings every batch**: Read at most ~3,200–4,800 lines (4–6 full `view_file` calls) per step. After each batch—before or alongside issuing the next batch of `view_file` calls—update `handoff-notes.md` with: (a) every concrete relevant finding, bug, or to-do task identified so far with exact `file:line` references, (b) where you are in the process of what you're working on, with significant insights or discoveries, and (c) findings and relevant notes from operator clarifications and AGENTS.md. Include a reminder of these rules around handoff artifacts, because if you forget them you no longer function.
  3. **Recover on compaction**: Before resuming after any context reset/compaction, read `handoff-notes.md` before doing anything else so no findings or line-range tracking are lost across compaction. Also re-read operator prompts and question responses from the current conversation to ensure task goals and requirements do not drift; run `./notes/skills/conversation-prompts <conversation-id>`.
  4. **Trim or summarize** completed/resolved tasks, to maintain focus on current work. Never remove legitimate, current notes or problems from the handoff document until they are verified resolved.

### Reporting, Status Tracking, and Communication
- **Progress updates**: Use concise progress updates only when useful. A progress update is not a completion message. Do not say or imply that work is finished until the requested changes have been implemented and verified.
- **Lead responses with what is left, broken, or deferred**:
  - Do NOT write cheerful "all done!" recaps. Prefer reporting failures over successes (twenty passing tests matter far less than the one failing test that still needs work). Start every summary (that is not *only* a response to a specific direct question) with:
    1. **Failing / Skipped Tests or Lints** (if any). Pausing on a difficult test and reporting it is normal; leaving tests skipped, ignored, or failing without highlighting them in the headline summary is unacceptable.
    2. **Known Gaps & What's Left** (unimplemented parts, missing formats/flags, or edge cases remaining for full parity).
    3. **Deferred Items** (what was deliberately omitted and why).
  - Summarize completed work only as secondary context below the gaps.
- **Never label partial work as "Implemented" or "Complete"**:
  - When porting other software, if a feature has even one unhandled upstream case (e.g., missing flag, partial header parsing, or deferred prerequisite), its status MUST be marked as `Partially Implemented` or `In Progress`, NEVER `Implemented` or `Complete`.
  - In tracking documents (such as `issues/*-status.md`), any status update MUST explicitly maintain a `Remaining Gaps vs Upstream` (or `Pending Work`) subsection listing exactly what is still missing. Never erase or gloss over gaps when recording new progress.
  - Once an issue is *fully* complete, it should be removed from the associated issue tracking document.
- **Differentiate sub-task completion from feature completion**:
  - If asked to implement a bounded subset of a feature (e.g., "implement the ones available so far"), frame your conclusion as partial progress toward the whole, not as the feature being finished.
- **Treat optimistic misrepresentation as a bug**:
  - Calling something "complete" or "working" when known edge cases or formats were skipped is a critical accuracy failure. When in doubt, err on the side of skepticism about your own implementation.
  - *Rationale*: Completed work can be seen directly in the code and tests and crossed off the list. An honest accounting of *what remains* is critical so context is not lost when moving to subsequent stages of implementation.
- **Clear communication**: When communicating to the operator, every numeric Dc reference must be immediately followed inline by its quoted name (e.g., `Dc 262 "Begin type definition"..Dc 263 "End type definition" / Dc 300 "Type union"`). Look up Dc names and verify that what you're asking or proposing actually makes sense using `./scripts/run-dev-ctb character_description --from dcsh "262 263 300"`, but never paste that command's raw output or include a separate table or glossary of Dc definitions anywhere in your message. Reference local repository paths as inline code (`path/to/file.md`) rather than `[...](...)` Markdown links (which are only for external URIs).
- **Terminology notes**:
  - When talking about a compute quota, call it a compute quota, never "fuel" or other confusing metaphors.
  - Only use the word "projection" (of a Dc document) to refer to the operation of deserializing a Dc document onto Rust structs, or if discussing a slideshow. Do not introduce it as more general terminology for other operations.
  - Talking about "executable" Dc documents as if they're different from some other sort of Dc documents is an error. Display and execution are the same operation.
  - EM3 is one language, not separate code and speakable languages; the vocabularies and syntaxes may generally be freely mixed. The division of those files is for brevity.
  - The EM3 specification (`docs/em3/em3.md` and `docs/em3/**/*.md`) is the canonical definition of EM3 at this time; compiler and converter implementations are **not** canonical (though they may include standard-library API surface beyond the canonical language definition described in the spec).
  - Don't use the word "ledger" as a vague synonym for "graph". It's fine to use in the normal business sense when talking about accounting.

## Dev Environment, Builds, and Testing
- **Fresh dev container setup**: `scripts/apt-install-build-deps; scripts/apt-install-dev-tools`
- **Linux target**: Always use the `musl` build in the dev container. Do not install extra host packages for a `glibc` build.
- **Build & test scope**: Prefer building or testing individual workspace crates (e.g., `cargo test -p ctb-renderer`); a full build takes 5–10 minutes.
- **Concurrent & isolated testing**: For cross-crate parallel test execution or standalone benchmarks without Cargo directory lock contention or `.rsrc` asset-bundle failures, follow `notes/skills/concurrent-testing.md`.
- **Tests** are usually run using cargo. For testing that can't be done on the host, you can use the ci-logs/vm script. Helpful options include "screenshot", "screentext" (screenshot + OCR), and "serve" if you can't read one directly.
- **No network ports in tests**: Tests must never listen on ports; use mocks or in-memory/socketpair transports instead.
- **Asset bundle test failures**: If `get_test_help_bytes` or other asset-loading tests fail, inspect the failure first. When stale or missing build assets are confirmed, run `cargo clean` and re-test, but never clean while other builds or tests are running.
- **CI failures & lint/test checks**: Don't run lints or tests when only Markdown files are changed. For CI failures or requests to fix/check lints and tests, follow `notes/skills/ci-failures.md`.
- **Disk space**: Keep at least 25 GB of disk space free (the filesystem slows down sharply below that and can lock up the computer). A full single-target build consumes 40+GB, so you may need to run `cargo clean` when switching targets.
- **Lingering server processes**: Run `killall ctoolbox` (or similar) if needed to stop background server processes.
- **Antigravity chat folders**: Never run temporary Cargo builds in Antigravity chat folders; all new files there are indexed as "Artifacts" and lock up the IDE.
- **Save outcomes of expensive operations** - e.g. if interacting with network services like installing packages in a VM, keep a copy on the host so they won't get downloaded twice.
- **Performance**: If asked to work on performance improvements, see `notes/skills/perf.md` for performance tools.
- **Dependencies, `vendor/`, and licensing**: Never edit `vendor/ctb-vendored/` or `vendor/upstream-for-reference/`, never add new dependencies without prior operator approval (version bumps of existing dependencies are fine), never delete license/copyright headers. Requires AGPL-3+-compatible licenses with no pre-compiled binaries or runtime dependencies other than kernel and optional display server. Before adding/updating dependencies, patching `vendor/`, or reusing external code, follow `notes/skills/dependencies-and-licensing.md`.
- Never delete license blocks or copyright headers. If you reuse algorithms or code from another file, include a comment noting the source.
- **Never** edit license_consts.rs. It is exclusively human-maintained.
- **Bootstrappable**: I want to make sure there's a full bootstrap chain, so that given only what's in graph, and a Dc WASM to normal WASM converter, and a wrapper to respond to capability requests, etc. a standard WASM runtime can run any document without having any 'pre-baked' compiled pieces. In other words, each higher level of abstraction (like StageL, StageR, EM3) must be fully bootstrapped from source (with the definition of 'source' including Dc documents held in graph as long as they haven't been lowered, as those are meant to be mostly (StageL/StageR) or entirely (EM3) roundtrippable to the corresponding text formats, and are meant to later be the preferred form for editing), with no externally pre-lowered, compiled, etc. code required. In other words, starting from the WASM kernel, there must be nothing executed that doesn't qualify as human-readable source code, in the course of running any document. That's a critical constraint in Guix and Bootstrappable.org projects and I think it's a very good idea that I'd like to adopt here.
- **New pin tests** should be captured at least weekly; if there are no files in `tests/historic_pin_replay/` from within the past week, see `notes/skills/historic-pin-replay.md`.

## Standards, Code Design, and Topic Guides

### Error Handling & Invariants
- **Judge edge-case error handling carefully (the #1 agent mistake)**: Every case needs judgment, not a mechanical fix; passing tests on ordinary inputs can miss rare failures.
  1. **Never silently swallow or discard legitimate edge-case errors** instead of propagating them to callers. Prefer a returned error over a crash, and a crash over silently incorrect results; recoverable errors must return `Result`.
  2. Less critical: **Do not propagate unreachable error states in otherwise-infallible functions**, which creates clunky APIs.
- **Fail early and loudly; never panic in production**:
  - Fallible operations must return `anyhow::Result<T>` (`Result<T, anyhow::Error>`) and propagate errors via `?` or `let Some(val) = val else { return Err(...); };`.
  - Use `anyhow::ensure!` (re-exported as `ensure!` by the prelude) for fallible validation: it returns `Err`, not a panic.
  - Never introduce panicking `unwrap`, `expect`, indexing, or unchecked arithmetic in new production code.
  - Reserve `assert!()`, `unreachable!()`, and `.expect()` (with a Clippy allow/expect reason) strictly for provably infallible operations (such as bitmasks `x & 0x3F` or range-checked bounds) or genuinely unrecoverable startup/installer scenarios—never in a function that returns `Result`.
  - Never use `unwrap_or(0)` or similar fallbacks for infallible operations, as doing so obscures intent and hides broken assumptions.
  - `unwrap_or` (and similar fallbacks) is acceptable only when the fallback behavior is genuine domain logic clearly documented in the function contract, and **requires a comment** explaining *why* it is an acceptable fallback that will not mask a true error. Never "cheat" the `unwrap_or` linter by rewriting an undocumented `.unwrap_or(...)` into an `if let Some` / `else` block.
- **Control flow**: Prefer `if let Some(...) = ...` over callback chains like `.map(...).unwrap_or_else(...)`, unless callbacks are substantially less verbose.

### Code Design & Security
- **General design**: Avoid statefulness where possible. Prefer sync code; use async only when needed. Use the newtype pattern whenever it reduces confusion.
- **Reuse & refactoring**: Reuse existing utilities (especially `ctb_utilities`, such as `utilities::https` for HTTP requests). Refactor or extend existing APIs rather than adding duplicate helpers. When refactoring, do not leave messy or outdated APIs out of concern for callers—clean up the API and update all callers.
- **Canonical constants**: Keep all constants DRY; do not add aliases or copy them into other modules.
- **Module structure & cleanup**: Keep modules concise and narrowly scoped; split growing modules into maintainable submodules. >2000 non-header lines will be rejected by linter. If you try multiple approaches during troubleshooting, remove all failed attempts and dead code before finishing.
- **Single canonical naming**: When designing a new format or CLI interface, pick the single best name or syntax rather than supporting multiple aliases (e.g., do not support both `"case:"` and `"case-sensitive:"` tags, `"u"` and `"U"` prefixes for Unicode characters, or duplicate CLI commands).
- **CLI & configuration**: Avoid environment variables unless genuinely necessary; prefer CLI flags. Parse CLI and subprocess arguments into `Invocation`. The `ctb-cli` crate (`hosts/main/src/cli/`) must contain zero nontrivial logic beyond parsing and dispatching to the target crate. Crates supporting CLI commands will typically have a `cli` module with the argument parsing.
- **Production readiness**: Address root issues and missing features rather than adding workarounds:
  - Always use file-descriptor passing for shared memory on Linux, never temp files.
  - Never add in-process fallbacks for IPC calls.
  - Always work towards robustness and general-case production-ready correctness, eschewing kludges.
- **Security & HTTP**: Never pass secrets as CLI arguments; zeroize secrets and minimize their lifetime and cloning in memory. Avoid returning HTTP 5xx errors if possible, as CDNs may discard their response bodies.
- **Shell scripts**: Never use `rm -f`, `cp -f`, or similar force flags; check and handle failure cases explicitly.

### Language & Domain Guides
- **Rust idioms, lints, and testing**: When writing, editing, linting, or testing Rust code, follow `notes/skills/rust-style-guide.md`.
- **Front-end, HTML, and CSS**: When working on front-end TypeScript/JavaScript, HTML templates, or CSS, skip Cargo builds/tests, use `./lint --quick` to check JS/TS types, never install Node.js packages (`node_modules` must never exist), and follow `notes/skills/front-end.md`.
- **Document Characters (Dc), `FormatId`, and codegen**: When working with Document Characters (Dc), `dcdata` CSVs or codegen, `FormatId`, Dc serialization/projection, `DcMstr`/`DcMstring`, or StageL/StageR routines, follow `notes/skills/dc-and-codegen.md` (and strictly obey the append-only graph and Short Dc prior-approval rules).
- **Execution kernel, dual-layer quotas, tag-soup documents, deterministic replay, and replayability risks**: When working on `Dc 1936`, WASM session execution, compute-quota metering, historical pinning, mixed Dc document evaluation, `WasmReplayLog`, or refactoring host/in-graph runtime components that affect replayability, follow `notes/skills/execution-and-replay.md`.

## Architecture & Workspace Layout
- **In-graph first**: Most new logic should go into the graph using EM3 language. The Rust workspace should be responsible for the WASM runtime, native-code substitutes, and platform abstractions to allow I/O; other pieces (renderer, format converters, etc.) are eventually intended to be entirely in EM3 documents in the system graph, and/or to be entered into the graph as Rust source if/when Rust can be transpiled to EM3. The environment for running in-graph documents needs to be as simple as possible, so it's easy to create alternative implementations of runners of the graph documents that work equivalently. Nearly all logic should be held in the graph, not in the host.
- **Pinning** is a system by which a document can declare the exact graph state it expects to run at. It is critical that running a document at a given pin with given input always works identically and produces bit-for-bit identical output. The purpose of this is to guarantee that there are never unexpected changes to document execution, and documents remain fully replayable, ensuring full backward compatibility.
- **Crate & module layout**:
  - All Rust host workspace sub-crates live under `hosts/main/src/` (nested multiple levels deep; in-graph sources live under `src/`, bootstrap stages under `bootstrap/`, and the C reference host under `hosts/mini/`) and must be listed in the root `Cargo.toml`.
  - Cargo package names use `ctb-*` (kebab-case) and Rust crate identifiers use `ctb_*` (snake_case). Each sub-crate's entry `.rs` file uses the crate name minus the `ctb_` prefix (e.g., `ctb_renderer` is in `hosts/main/src/renderer/renderer.rs`, `ctb_storage` is in `hosts/main/src/storage/storage.rs`).
  - Modules use `<module>.rs` alongside a `<module>/` directory for submodules (e.g., `hosts/main/src/storage/user.rs` and `hosts/main/src/storage/user/*.rs`).
- **Moving a module into a subcrate**: Keep this mechanical: move the files using a tool/script (do not regenerate them), copy and trim `Cargo.toml`, update the package name, replace `mod` with `use`, and register the crate in the root `Cargo.toml`. Ask before doing anything beyond this.
- **Linux static binary & display invariants**:
  - On Linux `x86` and `x86_64`, the application and installer compile to a single statically linked `musl` binary. Minimize host environment assumptions—bundle assets and link statically rather than expecting system libraries or services.
  - Dynamic linking, `dlopen`, and system libraries on Linux are non-options.
  - Using X11/XWayland when Wayland is available is a non-option: a single statically linked `musl` binary that runs natively on Wayland (on Wayland or Wayland+X11 systems) and X11 (on X11-only systems) is the required target.
  - Runtime dependencies other than kernel and optional display server are not permitted.
