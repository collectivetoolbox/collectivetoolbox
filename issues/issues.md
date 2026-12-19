# Issue Inbox

Execution priorities and MVP scope:
[Dc-Native Personal MVP Roadmap](../docs/mvp-roadmap.md). This is a categorized
inbox, not an implementation order. Historical reports need reproduction before
assuming the current code still has the reported fault.

## Topical Backlogs

- Save fixtures for all pre-DcTF format versions

- A way to prevent inserting duplicate nodes (e.g. by checksum; I don't mean conceptually) into the graph would be important. Or more precisely I guess it should potentially be possible to insert them, but it shouldn't *store* something more than once (outside of deliberate/systematic redundancy to be able to recover from corruption etc.)

- Audit the codebase for bogus "Unicode-only string" assumptions on Dc documents (e.g. legacy helpers treating `DcShorthand::Unicode(...)` runs as special strings outside actual Unicode format converters instead of operating uniformly over 128-bit Dc `[string]` literals `Dc 260..Dc 261`).
- [CSC and archives](csc.md): preservation, streams, recovery, file API policy,
  native-platform qualification, and metadata privacy.
- [Dc parser](dc-parser.md): syntax validation, semantic roles, projection,
  derives, diagnostics, and streaming parser work.
- [Dc language and execution compatibility](language.md): graph snapshot pinning,
  minimal trusted kernel, bounded WASM execution, vertical migration gates, and
  future VSO language design.
- [EITE](eite.md): encodings, runtime integration, and editor RPC reproduction.
- [Format detection](format-detection.md): detection parity, source/OS priors,
  and MIME metadata.
- [Installer](installation.md): installer bugs, updates, repair, and release
  manifests. The installer exists; qualify it rather than start it again.
- [Fuzzing](fuzzing.md): harness work for detection, Kaitai, compression, and
  other untrusted-input surfaces.
- [Longer-term projects](projects.md): workspace/graph, collaboration, security
  proposals, and additional tools.

- Unframed .dctf (f641, 2228865 : DcTF [document] {.dctf}) vs .dcutf (f89, 2228313 : DcUtf [document] {.dcutf}) content sniffing: As noted by the reviewer, raw .dctf has no magic header and overlaps UTF-8 and DcUtf on byte prefixes, so format detection relies on extension/explicit format selection rather than magic bytes.

## Interface and Diagnostics

- [ ] Manually verify the previously marked fixes: consistent Restart/Reload
  icon sizes, a visible debug-build badge, and the warning against using real
  accounts in debug builds. The old checkmarks did not establish verification.
- [ ] Make debug logging safer and support configurable request logging.
- [ ] Distinguish restart-required failures from normal errors such as an
  incorrect password in the Web UI.
- [ ] Include service/method and argument sizes in IPC deserialization errors
  without exposing argument contents or secrets.
- [ ] Fix iOS scrolling by tapping the top bar.
- [ ] Give missing routes a useful 404 rather than an unhelpful SPA redirect.
- [ ] Recheck directory-relative links on SPA subpages (for example
  `newsletters.rss` versus `/newsletters/newsletters.rss`); possibly already fixed.
- [ ] Correct gzip output-size estimates on the home page and show progress
  while waiting for a dynamic result.
- [ ] On failed/cancelled downloads, remove the loading overlay and show a
  `ctb.warn` that the download did not start successfully and can be retried.
- [ ] Replace button-styled non-buttons in Handlebars templates with semantic
  `<button>` elements without changing their appearance.
- [ ] Expand existing JS/frontend tests around these workflows.
- [ ] Add test for getting help function (from `5e3a561bb:issues/issues.md.backup:6`, distinct from existing `get_test_help_bytes` asset bundle test if referring to CLI/UI help retrieval).
- [ ] `1114370 : <Dc> Begin parameter {syntax: `:~ [value] 259`}` character description output should use <Dc 123> or <Dc f521> etc. to show the shorthand too.

## Build, Deployment, and Packaging

- [ ] Offer a Linux build without a bundled browser if bundle size still
  warrants it; the old report estimated roughly 700 MB.
- [ ] Confirm a stable build identifier is exposed in version output and use a
  sortable numeric build date in artifact names where useful. Version/JSON
  output already exists; do not implement a second version-reporting path.
- [ ] Generate remaining IPC service boilerplate in the existing build pipeline;
  decide whether generated provenance needs a date/timestamp.
- [ ] Add native Windows CI coverage rather than relying only on cross-builds
  or local VM runs.
- [ ] Update Guix packaging and regenerate it in CI. Retain/export the oldest
  supported container image for compatibility reproduction.
- [ ] Confirm Homebrew packaging works.
- [ ] Address cross-platform full-suite test blockers:
  - Headless Linux doctest failure in the software-renderer GUI example when `WAYLAND_DISPLAY`, `WAYLAND_SOCKET`, and `DISPLAY` are unset.
  - WINE `build-support` `initrd` test failure attempting to execute uninstalled guest `rustc`.
  - Native Windows 7 full-workspace test suite 1,800-second timeout during JavaScript tests.
- [ ] Decide how to lint JavaScript licensing for LibreJS, including vendor
  files, and report newer versions of vendored dependencies.
- [ ] Add cache-busting to asset URLs.
- [ ] [Priority: low] Evaluate output minification without introducing unapproved dependencies:
  [HTML](https://crates.io/crates/swc_html_minifier),
  [JavaScript](https://crates.io/crates/oxc_minifier),
  [CSS](https://crates.io/crates/lightningcss), and
  [SVG](https://github.com/noahbald/oxvg) or
  [svag](https://github.com/bearcove/svag).

## Formats and Utilities

- [ ] Revisit whether `BaseAlphabet` (`f359`, `2228583` in `formats/number.csv`: "A set of characters used in a positional number system") and `BaseAlphabetVariant` (`f613`, `2228837` in `formats/format_variant.csv`: "Base alphabet variation") are duplicates or should remain distinct.
- [ ] Restore the removed semantic coordinate types in `formats/math`, using
  current Dc/derive conventions rather than blindly restoring old code.
- [ ] HQX archive support
- [ ] Implement magic-square for parity
- [ ] [Priority: low] Evaluate multi-file szip support; the format allows more than the current
  single-file workflow. Verify current support before designing an extension.
- [ ] [Priority: low] Represent arbitrary-bit FNV folding (`fnv_xor_fold`)
  through a suitable typed format/parameter API; the old report found no corresponding variant.
- [ ] Cherry-pick `30f41d4a5` or implement from scratch

## Storage and Accounts

- [ ] Separate unrelated responsibilities accumulated in `db_impl` without
  replacing the existing storage backend merely to follow an old proposal.
- [ ] Define node types canonically in database metadata and a matching backed
  enum rather than maintaining inconsistent numeric meanings.
- [ ] Implement authenticated HTTPS fetch for Cloudflare through shared HTTPS
  utilities.
- [ ] Allow the local client to authenticate to a registered remote account;
  remote account registration is not currently enabled. This remains outside
  the personal MVP.

# Installer:

- Option to associate ctoolbox with filetypes (ctoolbox-specific ones defaulted to on; others defaulted to off)
- Option to install shell completion helpers

# Theme, probably won't fix:

The glass theme has broken for some reason. I haven't changed anything related to that recently that I recall. I guess it doesn't matter that much since it only ever worked in Firefox anyway.

- Change src/formats/dcdata/data-src/README.dc-blocks.csv to be auto updated and add decimal columns (to the left of the existing hexadecimal columns, which should be secondary).

- I'd also like to make it do content-defined chunking of nodes that exceed a certain size - adding a node that contains say, >16KB? of data would slice it into sections by content (using some algorithm that is hopefully tuned to have a fairly low proportion that hit the 16KB or whatever cap - there are various algorithms for this; I think one is already used in the installer, but it's possible it's not optimal) and thus uploading a large node would actually save several smaller nodes and then one that ties them together.

# Possible further performance tuning for WASM substitutes:

1. **`#[inline(never)]` threshold on medium helpers ([wasm_to_rust.rs](file:///workspaces/ctoolbox/src/formats/dcstring/converters/wasm_to_rust.rs#L54)):**
   `INLINE_NEVER_BYTECODE_THRESHOLD` is currently `512` WASM bytes to keep Stage 0 `.WASM` substitute compile times bounded. In release builds (`opt-level = 3`), `#[inline(never)]` still prevents LLVM from inlining helpers larger than `512` WASM bytes inside tight loops; if profiling shows hot medium helpers in `f1680` / `f1683` / `Dc 1936`, consider raising the threshold or restricting `#[inline(never)]` to `tail_dispatch_*` and genuinely large functions.
2. **Per-checkpoint `deduct` struct traffic ([vm.rs](file:///workspaces/ctoolbox/src/formats/wasm_substitute_rt/vm.rs#L559-L574)):**
   `self.vm.deduct(host, 1)` reads/writes three `u64` fields (`op_ordinal`, `quota_remaining`, `quota_consumed`) through `&mut self.vm` on every loop/call/stride checkpoint, and checks `op_ordinal < resume_target_op`. Still vastly faster than `tinywasm`, and likely secondary to memory-access overhead, so only worth tuning (while preserving deterministic V2 checkpoint-ordinal metering) if profiling shows it's hot.

# Output caching

Proposal: temporarily instrument all Dc routine invocations (maybe some special runner so it can be updated periodically?). Run some sample documents, etc, recording function call counts, parameter values, execution times, and return values. Create a bundle of the most frequently occurring and most expensive calls and their return values, and ship that with the application as part of the runtime (maybe in a separate .ctbnbdl file so it can be omitted as an optional installation component to save disk space).

- v86 .rsrc bundle should be hardlinked into ctb_release/input

- Confirm that bundled certificates are default for TLS and OS certificate store is only as an option? (pros and cons: Pro - will work properly on old systems and avoids certificate stores that have sketchy certificates added; Con - if ctoolbox is outdated, it could accept certs that are disallowed by the OS store). Maybe it could strictly accept the *intersection* of OS and bundled certificates by default, and have both all-bundled-certs or all-OS-certs as options?


CSC:

```
a@pc:~$ rsync -av --checksum --progress ./ct
./ctb-deploy.address            ./ctb-deploy.check-username     ./ctb-deploy.port               ./ctb-deploy.server-username    ./ctb-deploy.username           ./ctb_release/                  ./ctb-vendored/                 ./ctoolbox/
./ctb-deploy.branding-enabled   ./ctb-deploy.ip                 ./ctb-deploys/                  ./ctb-deploy.sudoer-username    ./ctb-graph-baseline/           ./ctb-server-backup2026nov25/   ./cteboeotum
a@pc:~$ csc ./ctoolbox/.git ./ctb-git-rsync-csced-2026nov29/
WARNING: Running without root / CAP_SYS_ADMIN privileges.
         Global kernel drop_caches (/proc/sys/vm/drop_caches) is unavailable.
         csc will use per-file POSIX_FADV_DONTNEED for cache eviction.
State journal: /home/a/csc_state_1795933332_200234346_2724999.cscjournal
Notice: Special files (FIFOs, device nodes, sockets) will be skipped by default. Pass --copy-specials-as-specials to preserve them.
[Copying] 852 files, 6.5 MB | elapsed: 18s
Error: copying './ctoolbox/.git/objects/pack/pack-39a39b13eb58e04b9ce7dca61971584d4b079123.idx' -> './ctb-git-rsync-csced-2026nov29/.git/objects/pack/pack-39a39b13eb58e04b9ce7dca61971584d4b079123.idx'

Caused by:
    Failed to set file flags via ioctl for /home/a/ctb-git-rsync-csced-2026nov29/.git/objects/pack/pack-39a39b13eb58e04b9ce7dca61971584d4b079123.idx: Operation not permitted (os error 1)
a@pc:~$ sudo rsync -av --progress --cecksum ./ctoolbox/.git ./ctb-git-rsync-csced-2026nov29/
[sudo] password for a:
sudo: a password is required
a@pc:~$ sudo csc ./ctoolbox/.git ./ctb-git-rsync-csced-2026nov29/
[sudo] password for a:
sudo: csc: command not found
a@pc:~$ sudo ~/.local/bin/ct ./ctoolbox/.git ./ctb-git-rsync-csced-2026nov29/
ctb                        ctoolbox                   ctoolbox.moved-2026m10d29  ctoolbox.moved2026m10d30   ctoolbox.moved2026m11d2    ctoolbox.moved2026nov25
a@pc:~$ sudo ~/.local/bin/ctoolbox csc ./ctoolbox/.git ./ctb-git-rsync-csced-2026nov29/
State journal: /root/csc_state_1795933391_981623295_2725683.cscjournal
Notice: Special files (FIFOs, device nodes, sockets) will be skipped by default. Pass --copy-specials-as-specials to preserve them.
[Copying] 0 files | elapsed: 0s
Error: Restoring directory metadata requires --overwrite for existing destination ./ctb-git-rsync-csced-2026nov29/.git/; resume does not grant permission
a@pc:~$ sudo ~/.local/bin/ctoolbox csc --overwrite ./ctoolbox/.git ./ctb-git-rsync-csced-2026nov29/
State journal: /root/csc_state_1795933414_467702716_2725905.cscjournal
Notice: Special files (FIFOs, device nodes, sockets) will be skipped by default. Pass --copy-specials-as-specials to preserve them.
[Copying] 3428 files, 1.5 GB | elapsed: 1m 59s^C
a@pc:~$ sudo rsync -av --checksum ./ctoolbox/.git ./ctb-git-rsync-csced-2026nov29/
sending incremental file list
.git/
.git/branches/


- No progress indication of specific files
- Progress refresh seems faster than expected (is it not using the progress API we just were working on?)
- Small files copy very slowly; no multithreading option
- No estimated end times (e.g. based on breadth-first progress, or based on optionally counting files in a second thread which should be opt-in only)
- "Restoring directory metadata requires --overwrite for existing destination ./ctb-git-rsync-csced-2026nov29/.git/; resume does not grant permission" is LLM-speak and took me about 30 seconds to parse. Suggest something like: "The directory /whatever/ already exists. If you want to update its metadata, pass --overwrite. Note that resuming a transfer does not automatically overwrite directory metadata."
- If it can't set file flags because its not running as root, maybe it should show a warning and allow it to continue? Like put it in big bold letters, at least. Not sure about that though. It's probably fine the way it is already. A clearer note like "It appears to be impossible to replicate this file without root permissions. Error: 'Failed to set file flags...'"
- Keep a json or text file in ctoolbox user local data folder with a list of csc transfer journal paths, and ther CLI flags and paths. When starting a csc, if there is a matching transfer in that list and its journal was *not* cleanly closed and `--no-resume` was not passed, ask the user "Would you like to resume the previous transfer from [DATE] of this/these file/files, with options [command-line]? Y/N" or something ilke that.

```

Installer: icon should be set for exe; test should also confirm OS language and keyboard layout is used for localization.


ctb file could probably refine this to Alpine package (.apk) by the .apk extension. (Android also uses .apk; but as long as those aren't a TarGz it would avoid ambiguity)

Outcome:          Matched (3 candidates) | Bytes Evaluated: 123409

Top Detection:
  Format:         TarGz [f291]
  Dc ID:          2228515
  MIME Type:      application/x-gtar
  Confidence:     HighestConfidence (Score: 95/100)
  Description:    TAR, Gzip

Candidates Ranked by Likelihood:
  1. TarGz (f291) (Confidence: HighestConfidence, Score: 95/100, MIME: application/x-gtar)
     Evidence:
       • ContainerStructure: Decompressed payload identified as compound format TarGz [f291] (score: 95)
  2. @chain(f161 > f35) (Confidence: Strong, Score: 94/100, MIME: application/x-gtar compressed-encoding=application/gzip)
     Evidence:
       • ContainerStructure: Decompressed format chain @chain(f161 > f35) validated (score: 94)
  3. Gzip (f35) (Confidence: Weak, Score: 55/100, MIME: application/gzip)
     Evidence:
       • Pronom (DROID): x-fmt/266 (score: 90)
       • DualAnchored: BOF=0, EOF=None (score: 90)
       • FileMagic (upstream Magdir): gzip compressed data, last modified: Tue Mar 17 07:33:36 2015, max compression, from Unix, original size modulo 2^32 303616 (score: 105)

- **macOS HiDPI / Retina backing scale**: [macos_backend.rs](file:///workspaces/ctoolbox/src/installer/gui/macos_backend.rs#L1450-L1458) currently renders at `1.0` point-to-pixel scale for compatibility back to Mac OS X 10.4 Tiger (`Darwin 8`, prior to 10.7's `backingScaleFactor`), so Retina displays on modern macOS scale the buffered `NSImage` at 1x rather than 2x physical pixels.

- "panic-strategy": "abort" is used some places but probably shouldn't be.

- Packaging conventions: .app; .exe; .desktop; icons work

- Fix BiDi markers around Collective Toolbox name in window title causing glitches (maybe? May be overcomplicated as I suspect they serve a useful purpose on OS that support them, so it would need detection that may not be worth it)

- Panorama procedures extraction can fail with error about character in procedure name not being valid UTF-8

- Mir display server is not tested

- Panorama apparently spurious(?) dates stored as 65 AE DA (blank = 64 AE DA)? Pan exports as 01/03/00; ctb exports as 12/23/91. Bug, probably?

- :Zone.Identifier I'm looking at from Windows is basically an INI file but uses CRLF between lines, and after the last line there's no CRLF, but there is a null byte.

- Remove unused cooldown & supply-chain dependencies? Rust 100 will provide cooldown when it is available.

- ctoolbox on Mac OS X Public Beta doesn't have a solid entropy source at the moment

- Make source code & dependency source code bundles an installation option

- Installer e2e testing (gui and cli), testable offline

- Test that panic, segfault, etc? don't dump core/write secrets to disk on any platform?

- Current approach to node deduplication is not currently suitable for cases outside of the system block, I think, as it is in-band. If the Dc used to declare a node definition in a ctbnbdl is changed to a new Dc that says "This is a compressed node; unpack it first" that would make it out-of-band I think and be better. That way it could allow packing by interpolation of other nodes, delta chain packing, and maybe other approaches, while still having the canonical Dc sequence of the node be the unpacked version.

- should PPC mac binary re-launch itself automatically on startup with ulimit -n 4096 set?

- Error message could be more helpful in finding the problem:

```Error: Invalid Dc shorthand token 'l' in Dcsh input

Caused by:
    Invalid long Dc shorthand 'l': prefix 'l' must be followed by decimal digits [0-9]+
```

Maybe it could print the surrounding area, like Rust does.

- `README.dc-blocks.csv` and `README.format-blocks.csv` are weird. I keep seeing agents edit them but they are just documentation; they should be managed by the same script that assigns and allocates Dcs into blocks. Confirm that's working as intended and makes sense.

# EM3 Specification & Implementation (`In Progress`)

## Pending Work

- Implement Tier 1 EM3 Core (`@EM3Syntax(Strict 3.0)` only) in `src/formats/dcdata/data-src/impls/std/formats/em3/`:
  - Restrict Tier 1 input exclusively to `@EM3Syntax(Strict 3.0)` (moving `Default`, `Literate`, `Shell`, `Template`, `Speakable`, `_` `Dc 275 "Built-in type identifier: * (Object or any subtype)"` dynamic `any`, `goto`, and multi-paradigm surface aliases to Tier 2 so the StageR 3 bootstrap compiler handles only one canonical spelling per concept; keep `` `{ ... } `` and `eval`/`evalWith` snippets header-optional), add zero-width `\<newline>` (`\n`, `\r`, `\r\n`, `U+0085` NEL -> `Dc 253 "Split source line here"`, excluded inside single-line comments) + single-quoted `\'` / `\\` / `\<newline>` support in `lexer.sr3` / `lexer_str.sr3`, and extend `std/formats/stager/lint` (`lint.sr3`) for `Strict` subset rules, `Literate` initial block-comment depth, single-quoted `\'` / `\\` in `skipQuotedOnLine`, leading-`(` top-level S-expression declaration docblock detection, and new top-level declaration keywords (`unit`, `indirect`, `linear`, `packed`, `pattern`, `derive`, `test`).
  - Implement contextually typed unsuffixed integer literals (rejecting unconstrained/ambiguous/out-of-range literals), multi-line `A | B` / `A & B` type parsing in unambiguous type contexts (rejecting leading `|`), whole-file routine signature & `: out s` atomic return-stream lowering (separate from ordinary `: s` value return), type-stable 3-way `[]` / `[]?` / `[]!` indexing/slicing, `.take(n)`, `.first()` / `.last()` / `.rest()`, & `&mut` mutation (`[]?`/`[]!`, `.push`, `.pop`, `.shift`, `.unshift`, `.append`) across dynamic lists and `r/` key-value arrays (plus two-axis `seq/<T, E>` indexing and infallible bare `[]` on intrinsic declared-shape types: tuples, closed `r/{...}`, `NonEmpty/<T>`, and fixed-size `T[N]`), strict exhaustive `match` (including sequence/slice patterns `[$first, $second, ...]`), bidirectional UFCS/member collision checking (`use ... as ...`), generics (`Ordinary` default bound with `/<T: Affine>` / `/<T: Linear>` opt-ins) & uninhabited-`enum` phantom `brand` monomorphization, function types carrying `[throws E] [impure with ...] [noalloc]`, `unit` dimensional checking, `indirect` / `Box/<T>` / `Cons/<T>`, `l/<Elem, IndexType>` / `NonEmpty/<T>` / `NonZero*`, compile-time proof-checked `+!`/`-!`/`*!`/`/!`/`%!` arithmetic, transitive 3-tier `Ordinary` / `Affine` / `Linear` ownership & all-exit-path obligation checking (`errdefer` disarmed on consumption, CoW containers restricted to `Ordinary`, and `const _ = ...` bans on `Linear` and `result`), per-level shallow CoW `&mut` unsharing + full borrow-duration exclusivity + `.copy()` / `.deepCopy()`, `impure with ...` capability checking (with pinned global-graph reads and pure `&` subprocesses treated as pure, and `val ->` anonymous live-graph node creation requiring `graph`), production-only `noalloc` verification, infallible `Drop`, `defer`, & `errdefer` (with post-cleanup tail-call elaboration), module-level `test [label] { ... }` blocks, hygienic `macro` expansion + pure `eval/<T>` & capability-bounded `evalWith`, memoized `seq/<T, E>` vs. affine single-pass `stream/<T, E>`, `parScope` / `Job/<T, E>` / `std/sync` (`HostLock.transaction` / `withLock` / `withLockPersistOnError` + `SyncError`), and separated lossless `Dc -> .em3` source reconstruction vs. canonical `Strict` presentation (`ctb fmt --strict` refusing non-`Strict` semantic constructs with a diagnostic).
- Implement Tier 2 full multi-profile front-end, self-hosted compiler passes, & domain/stdlib layers (authored in `@EM3Syntax(Strict 3.0)`, compiled by Tier 1): full `@EM3Syntax(Default 3.0)` / `Literate 3.0` / `Shell 3.0` / `Template 3.0` / reserved `Speakable 3.0` desugaring into `Strict 3.0` (including `Ordinary`-restricted `_` `Dc 275 "Built-in type identifier: * (Object or any subtype)"` dynamic `any` & invalidation-safe heterogeneous `l/_` / `r/<K, _>` containers, pervasive Lisp/Scheme S-expression parenthesization, `.head()` / `.car()` / `.cdr()` / `get(...)` / `slice(...)` sequence aliases, VSO/BASIC/shell surface aliases, and `goto` CFG lowering), Value/CoW `class` OOP (with explicit `pure`/infallible `prop` blocks & `private set` / `private(set)`), `.d.ts` shape operators, `pub pattern` active patterns, compile-time-proven `requires`/`ensures`/`invariant`/`decreases` formal verifier (distinguishing counterexamples from inconclusive proofs) + zero-assumption opt-out `unchecked requires` / `unchecked ensures` / `unchecked invariant` / `unchecked decreases` `test`-time instrumentation, `packed struct` bit codecs, `grammar` / `rx`, `sel { ... }` Dc tree selectors & CoW zippers, virtual/intensional Datalog `derive` / `query` (with explicit `$stmt = (...)` joins and distributed/cluster pre-indexing vs. on-demand evaluation) & in-graph storage/index/migration engine over minimal host ordered-KV capabilities, COBOL `pic` / `.formatPic` / `report`, `std/table` (`Table/<Row>` & `sheet { ... }`), `std/math/sym` (`sym { ... }` & `rules { ... }`), `std/chart` & `std/draw`, `std/float`, Dc-native GUI terminal + `inspectDcs`/`bat`, and out-of-band graph debug symbol metadata.

## Deferred Extensions

- Direct Rust -> EM3 translation in EM3 (specifically valuable for translating `unsafe` Rust and inline assembly into deterministic, guaranteed-replayable EM3 state transitions -> StageR -> safe Rust / WASM).
- Opt-in specialized `@EM3Syntax(...)` profiles/extensions lowering into ordinary explicit EM3 Core (such as Lisp/Scheme fluid dynamic bindings & condition/restart handlers, or explicit aspect-oriented decorators/interceptors), keeping the `Default` profile low on non-local magic.


# Runtime and renderer architecture (`Partially Implemented`)

## Pending Work

- Migrate the modular StageR 3 standard-library, runtime, and renderer modules (`impls/std/.../*.sr3`) to `.em3` once EM3 bootstrap lowering is complete, and retire the remaining Rust `ctb-renderer` IPC shim and non-bootstrap `ctb-runtime` wrappers so `ctb-workspace` spawns the graph runtime and renderer documents directly over the WASM/capability host.
- Terminal rendering: Replace the temporary fixed four-space (`U+0020` x 4) tab expansion and unconditional `U+0085` line-break mapping with configurable user/document tab stops and terminal capability negotiation.
- Design and implement GUI drawing primitives, styling/shaping (`Cf` format characters such as ZWJ/BiDi controls are currently rejected with other `C*`/`!C*` controls except `U+0085`), dimensionality-reduction document transformations (e.g. flattening 3D/higher-dimensional coordinates to 2D), and non-teletype render targets (`Videoterminal`, `Web`, `Raster`, `Vector`, `Print`, VR).

- Audit direct uses of generic `Dc 547 "Begin operation session description"`..`Dc 548 "End operation session description"` across the codebase (such as CSC transfer journals in `src/io/csc/journal.rs:208` and `src/io/csc/journal/scanner.rs:148`) and define/migrate each subsystem to a domain-specific session refinement rather than emitting the unspecific base delimiters directly.

- ctoolbox -h is much slower than build from b1ccf7faa30ff4af3467e5fdd31e99ae41ddf114
- Dithering
- E2e installer test in VM
- (`Partially Implemented`) Host <-> WASM capability communication (`Dc 2616 "Request host capability"`):
  - **Pending Work**: Define concrete `[atom_dc]` sub-operation vocabularies and sandboxed live host handlers for `Dc 1957 "Host filesystem operation"`, `Dc 1958 "Host network operation"`, and `Dc 1959 "Host clock or timer operation"` once effectful EM3 documents invoke them.
- Surface semantic statements omitted from mixed-document display frames in an inspector / document-properties UI window rather than only omitting them from document content output.
- Real subprocesses for WASM subdocs

- Reorganize workspace so the new "main" implementation is no longer buried in src/formats/dcdata/data-src/impls/std/....em3 but instead is src/{std,stage0/std,stage1/std,stage2/std}/....em3 or something like that, and the Rust runtime could be in src/host/...?
- Determining the closure of a node? (=The node and everything it depends on)
- CTBNBDL file format update: for first system graph block, start with a Markdown instruction block outlining the general idea and how to build/bootstrap/run Collective Toolbox given a WASM interpreter immediately after binary header; 'nestable' region checksums like Git; maybe a newline after each set of statements so it's semi-readable as text? (ctbnbdl is a DcMM document which is a fairly loose format so these changes should just require new Dc for "checksum of region plus preceding region's checksum+date" sort of thing and then dropping the text in, I think.)


- Look for uses of word "ledger" and consider finding a clearer term (in effect it seems to basically just be used synonymously with "graph"; maybe it can be replaced with "graph" or omitted?)
- docs search page reloads endlessly
- Don't get too hung up on supporting 'tag-soup' documents in the bootstrap parsers - it's fine if those fail early/loudly on mangled input, probably. Just make sure it is expressly treated as a deliberate simplification for bootstrapping (and e.g. if such a limitation is intentionally present in a document transformation, mark the transformation Format Dc *as* a bootstrap version in its description, with plans to add an equivalent robust document transformation Format Dc that uses a future robust EM3-implemented navigator - the bootstrap transformation and the "real" transformation would get different Dcs. Like given a StageRToStageL transformation that's implemented as a bootstrap stage, it might make sense to define both a BootstrapStageRToStageL transformation that is implemented *in* StageL and doesn't depend on an eventual robust parser/navigator, *and* an as-yet-unimplemented generic StageRToStageL transformation (if not allocated a Dc, then noted in issues.md) that will work on any document you throw at it.


- Allow impure in shell profile. Array prepend, shift, unshift.
Only allow impure in shell when it is actually an interactive repl/terminal I guess.

Rename Default profile to Flexible
Use /usr/bin/env ctoolbox as shebang? Possible without breaking other uses of ctoolbox binary?

“ku” pronounced coo for ? in operators? Like +=add +?=addku or sumku *?=mulku -?=subku /?=divku
The etymology is I was thinking of some other one syllable suffix ideas (ti or ki) and this one seemed easiest to say I guess.
And phonetically distinctive
Maybe ku by itself as a verb to unwrap and propagate (? equivalent, but maybe prefix?) like foo.bar()? = call foo bar par ku
Or Ku call foo bar par

Alpha tango whiskey type words for reading strings, optionally? Maybe like: ‘spelled string zulu romeo strend' for “ZR”.
Or “spelled plainst zulu romeo disi three two zero strend” for ‘ZR@320@‘
Optionally write plainst’ or string” etc, with the normal punctuation (which is not required and not spoken) to make it visually easier to read.

SpeakableEn, SpeakableFr

Since there is no ternary operator , offer IIf ,oriented to expressions rather than blocks?
(As a built in, not evaluating the non selected branch)

How does streaming work in em3? Like if you want to process a really big file through several functions, it should be simple and non-syntaxy.

Like std::io::Write in Rust. Elegant ways to allow functions that take string, data, etc. parameters to operate on FIFO type of basis, without needing to use | pipe syntax.`

- Non-lexical blocks? Like the opposite of how () make a subshell in Bash, an equivalent to {} that doesn't open a new scope.
- Expand Speakable natural-language proposition, assertion-vs-mention, and clause-structure grammar coverage (e.g. transitive/aspectual sentences such as `"Alice opened the door."` and systematic gap/collision analysis against test-sentence corpora).
- Declare that Every s value has a canonical representation.
- Dcs inside identifiers while specifying ASCII case-insensitivity - yes, case-insensitive only for ASCII I think. Would encourage formatting using Dc shorthand for anything that's not ASCII.
- cet -> ket
- cel -> kel
- cell -> zell
- ignore for/four collision, can say four with two syllables to make it clearer
- not sure about to/two
- agree that ,- vs -, distinction is hard to remember and spot. maybe ,' vs ,- so they're more different looking? and forbid them in Strict.
- -- end-of-argument separator is not yet handled
- "The interaction between // comments and URLs." - I guess maybe you can't open a // in a string, might fix that?
- document clearly that presentation is (typically) independent of storage, since usually you wouldn't save an em3 file to disk and would just use it as a DcMM etc.
- Let's add "zathe" for one slot back before "zapre". (might also imply dithe?) (etym: from za + "third")
- Let's add n-back backreferences like daun: the back-one words (daun, za, maybe others? *not* "that") can be modified with "aby" (pronounced similar to name "Abby" [I'd previously said similar to "a bye" but I think this is easier to pronounce], etym: from "[go/look b]a[ck] by"), so daun aby 1 would be synonymous with daun, daun aby 2 would be synonymous with dipre, etc. Previous agent said this would make inserting a noun previously in the text would cause all indices to shift implying it's disadvantageous, but I'm not clear how that works or if it's a problem. I suspect it was thinking to count the indices forward like regex captures, not back.
- "did meet I noun Ronald." and similar - FWIW, I think in ordinary speech you'd elide "noun" as long as it was implicit based on context, but in formal writing or computers, you'd include it (or maybe capitalization could imply it? Probably messy compared to requiring "noun"). Maybe that's OK in informal speech, but not in formal writing? Or maybe capitalization can denote a noun? Though it's otherwise case-insensitive, so that might be tricky. Maybe an initial capital indicates a contextually resolved noun, and looks for either in scope to try to reference `$ronald` or if there is no `$ronald` in scope, allows it as undetermined? So you could do `let $ronald = quote noun Ronald McDonald. did leave Ronald.` and the `Ronald` would resolve to `noun Ronald McDonald`, *or* you could just write `did leave Ronald.` and it would be left undetermined. (Eliding "noun" and using that syntactic capitalization would not be permitted in Strict language profile.) Ideally, I'd like precision to be convenient enough that the informal register is *naturally* clear.


# Deferred Bootstrappability, Substitute Performance, & Deterministic Replay Roadmap (`Partially Implemented`)

1. **In-Graph `WasmReplayLog` Orchestrator & Remaining `PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID` Host Pin Floor**
   - Move `WasmReplayLog` (`Dc 1943 "Begin Dc document operation session replay description"`..`Dc 1944 "End Dc document operation session replay description"`) replay orchestration (`src/runtime/trace_dc_schema.rs`, including historical `accounting_version == 2` replay dispatch) into Stage 0 `.wat` (`Dc 1936 "Dc document execution kernel"`) + StageR 3 / EM3 in-graph keyed by `Dc 1946 "Execution kernel pin"`, retiring the temporary Rust `accounting_version == 2` `ForceTinyWasm` replay route and the remaining `PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID` fallback reference in `src/formats/dcstring/converters/wasm/stager_and_substitutes.rs` so the host wrapper stays minimal.

2. **Retiring Remaining Host-Side Orchestration & Format-Conversion Bridges into Graph Source**
   - Port the remaining host orchestration logic in `src/formats/dcdata/stagel3/stager_runner.rs` into StageR 3 / EM3 implementations in the graph so `stager_runner.rs` becomes a trivial native filesystem I/O wrapper.
   - Migrate the remaining non-bootstrap container/archive and non-Latin-1 encoding converters out of `ctb_formats_conversion` (`src/formats/conversion/conversion.rs`) into `impls/std/formats/conversion/conversion.em3` and `impls/std/formats/encoding/.../*.em3` so `load_document` no longer needs a host `ctb_formats_conversion` fallback.
   - Reject bare unframed WebAssembly instruction tokens `Dc 647 "WASM unreachable"`..`Dc 1926 "WASM Reserved 0xFD 0xFF 0x03"` fail-closed in `src/formats/dcdata/data-src/impls/std/formats/transformations/dc_to_stager3.sr3` (`f1682 "Dc string to StageR 3 Dcs"`).

3. **Eliminating Remaining 21-Byte `DcMM` File-Header Wrapping on `DcMstring`-Based `DcWasmSession` Callers**
   - Headerless `provide_input_bytes` / `provide_capability_response_bytes` / `step_bytes` and `WasmReplayLog` schema v2 exist, but `DcWasmSession::provide_input`, `DcWasmSession::provide_capability_response`, and `decode_output_bytes_to_dcmstring` in `src/formats/dcstring/converters/wasm/{session.rs,worker.rs}` still slice off or prepend `DCMM_HEADER_LEN` (21 bytes) when bridging `DcMstring` callers across the WASM mailbox.

4. **EM3 Compiler Hash-Indexed Lookups & StageR 3 / EM3 `O(1)` In-Place `&mut` Buffer Mutation**
   - Switch the remaining linear name scans in `src/formats/dcdata/data-src/impls/std/formats/em3/` (`parser_types.sr3`, `lower_env.sr3`) to `std/map` hash indexes.
   - Add per-level shallow `refcount == 1` CoW uniqueness tracking + deterministic backing-buffer reclamation (free-list / region reuse when `refcount` drops to `0`, across WASM and `graph_to_rust`) so mutating large sequences via `&mut` across StageR 3 / EM3 call boundaries is `O(1)` in place with bounded memory.

5. **Strictly Monotonic Global Graph Pinning, Parent-Hash Chaining, & Distributed History Availability**
   - Rather than per-block watermarks for Wikidata or other datasets, global graph node allocation should be strictly monotonic in-order with Git-like parent-hash chaining on each subsequent node (so a `git-fsck` equivalent can verify the entire append-only graph up to any node ID from that node alone). Given the System-block pin (`Dc 641 "Global graph system block most recent node ID at time of document creation"`), the global graph pin, and an optional local/team overlay graph pin when a document exists inside a local or team graph, the complete graph state is uniquely and verifiably determined.
   - Because superseded historical nodes are split into `system_graph_history.rsrc`, deployments without local history bundles (or with future distributed graph shards) will need deterministic on-demand fetching of verified append-only history chunks.

6. **Darwin (`mac-arm64` & Big-Endian `mac-ppc`) Cross-Architecture Deterministic Replay CI**
   - Extend cross-architecture deterministic replay verification beyond the 4 Linux targets (`x86_64`, `i586`, `aarch64`, and big-endian `powerpc-unknown-linux-gnu` in `scripts/test-cross-arch-replay`) to native/emulated `mac-arm64` and `mac-ppc` (`powerpc-apple-darwin8`).
