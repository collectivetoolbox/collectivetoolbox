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
- [ ] Remove duplicate exclude-path configuration in Deno.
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

# Add elif?

What do you think of adding `elif` to StageR 3? It was included in the original StageL:

```stagel
                if ne 0 n/dcBasenbUuidMonitorReprocessNeededCount
                    # Reprocessing non-UUID chars that could have been a UUID. Again, FIXME same as for the start UUID reprocessing bug mentioned in the earlier FIXME.
                    set n/dcBasenbUuidMonitorReprocessNeededCount sub n/dcBasenbUuidMonitorReprocessNeededCount 1
                else
                    # Look for a dcbasenb region end UUID.
                    if eq n/dcBasenbUuidMonitorState 0
                        if arrEq an/latestChar ( 243 188 133 185 )
                            set n/dcBasenbUuidMonitorState 1
                    elif eq n/dcBasenbUuidMonitorState 1
                        if arrEq an/latestChar ( 243 180 182 175 )
                            set n/dcBasenbUuidMonitorState 2
                        else
                            set n/dcBasenbUuidMonitorReprocessNeededCount n/dcBasenbUuidMonitorState
                            set n/dcBasenbUuidMonitorState 0
                    elif eq n/dcBasenbUuidMonitorState 2
                        if arrEq an/latestChar ( 244 136 161 186 )
```

I feel like it might make certain patterns more elegant:

```sl3
    if isWideningConv /srcTy /dstTy
        do
            if and le /sk u8:7 le /dk u8:7
                do
                    emitShort /out u32:2541.
                    lowerExpr /out /env /mScope /fctx /selfNsKey /uses /stdImports /crossDcs /synths /gensym /srcExpr.
                    emitFormat /out scalarFormatId /dk.
                    return.
                ::
                nop.
            if eq /dk u8:8
                do
                    const u64/lid if eq /sk u8:3 u64:8589980697 if eq /sk u8:4 u64:8589980694 if eq /sk u8:5 u64:8589980696 if eq /sk u8:6 u64:8589980693 u64:8589980695.
                    emitStdCall1 /out /stdImports /selfNsKey /uses u8:1 /lid /env /mScope /fctx /crossDcs /synths /gensym /srcExpr.
                    return.
                ::
                nop.
            if eq /dk u8:9
                do
                    const u64/lid if eq /sk u8:3 u64:8589980751 if eq /sk u8:5 u64:8589980750 u64:8589980749.
                    emitStdCall1 /out /stdImports /selfNsKey /uses u8:2 /lid /env /mScope /fctx /crossDcs /synths /gensym /srcExpr.
                    return.
                ::
                nop.
```
I think this is basically an elif chain, but it had to be written as a series of ifs with nop else parameters. (That particular sample is StageL 3 rather than StageR 3 so it wouldn't help that particular case, but it seemed like a good example of what I mean.)

Basically:

```sr3
if gt /i u64:0
    nop.
elif gt /i u64:0
    set /i 2.
    nop.
```

would desugar to

```sr3
if gt /i u64:0
    nop.
    if gt /i u64:0
        set /i 2.
        nop.
```

or something like that. Does that seem like a good idea?

# Possible further performance tuning for WASM substitutes:

*(Note: Inline `mem0` fast-path access on `SubstituteVm`, `opt-level = 2` in dev/test, auto-discovery of runnable System-block snapshots, and Merkle-deduplicated shared-function codegen across snapshots are now implemented in `src/formats/wasm_substitute_rt/vm.rs` and `src/formats/dcstring/converters/wasm_to_rust.rs`.)*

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


- scan_first_pin_description and prepare_display_frame_with_resolver rely on FIRST_GRAPH_RUNTIME_DISPLAY_NODE_ID and PIN_DESCRIPTION_INTRODUCED_NODE_ID. Seems like something isn't in the graph that should be, since if the logic for running documents were all properly in the graph, this would all be handled by the underlying document's original pin. I guess it should be a high priority to get all of this logic migrated into the graph, because the longer it stays outside, the more hacks like that will need to accumulate, probably.

# EM3 Specification & Implementation (`In Progress`)

Spec design questions reviewed and incorporated into `src/formats/stagel/docs/em3.md` and `src/formats/stagel/fixtures/em3/input.em3` (two-tier self-hosted compiler architecture—Tier 1 EM3 Core in StageR 3 + Tier 2 passes/DSLs in EM3 Core without a separate intermediate language; mandatory `@EM3Syntax(...)` on full `.em3` files with `Literate` == `Default` + `/*`, `Shell` == `Default` + `,,,`, `Template` == `Default` + `?>`, and reserved `Speakable`; strict `match` retiring `if (let ...)` and leading `|`; pure-by-default routines/files with `impure with ...` and pure pinned global-graph reads; `noalloc` with `refcount == 1` CoW `&mut` unsharing; `.copy()` vs. `.deepCopy()`; `indirect enum` + optional `Box/<T>` + persistent `Cons/<T>`; phantom `brand` type parameters; graph-backed Units of Measure `unit` + `Num/<UnitExpr>`; `linear` must-consume types; `l/<Elem, IndexType>` typed indexing + `NonEmpty/<T>`; F# Active Patterns `pub pattern`; bit-level `packed struct` layouts; Ada/SPARK `requires`/`ensures`/`invariant`/`decreases` + `verified` formal proofs; `sel { ... }` Dc tree selectors & CoW zippers; virtual/intensional Datalog `derive`/`query` + in-graph storage/index/migration layer; Tier 2 `std/table`, `std/math/sym`, and `std/chart`/`std/draw`; module-level `test { ... }` blocks; emergent Dc GUI terminal rendering vs. `inspectDcs`/`bat`; and out-of-band graph debug symbols).

## Pending Work

- Implement Tier 1 EM3 Core in `src/formats/dcdata/data-src/impls/std/formats/em3/`:
  - Enforce mandatory `@EM3Syntax(<Profile> <Version>)` on full `.em3` document compilation (while keeping `` `{ ... } `` and `eval` snippets header-optional), add `Literate` and `Template` profile support in `lexer.sr3`, and extend `std/formats/stager/lint` (`lint.sr3`) for `Literate` initial block-comment depth and new top-level declaration keywords (`unit`, `indirect`, `linear`, `packed`, `pattern`, `derive`, `test`). (`lint_em3_file` in `src/build_support/lint/headers/file_linters.rs` already enforces line-1 `#!/usr/bin/env em3`, line-2 `@EM3Syntax(...)`, and `DEFAULT_AGPL_HEADER` across repository `.em3` files.)
  - Enforce mandatory `@EM3Syntax(<Profile> <Version>)` on full `.em3` document compilation (while keeping `` `{ ... } `` and `eval` snippets header-optional), add `Literate` and `Template` profile support and zero-width `\<newline>` (`\n`, `\r`, `\r\n`, `U+0085` NEL -> `Dc 253 "Split source line here"`, excluded inside single-line comments) + single-quoted `\'` / `\\` / `\<newline>` support in `lexer.sr3` / `lexer_str.sr3`, and extend `std/formats/stager/lint` (`lint.sr3`) for `Literate` initial block-comment depth, single-quoted `\'` / `\\` in `skipQuotedOnLine`, and new top-level declaration keywords (`unit`, `indirect`, `linear`, `packed`, `pattern`, `derive`, `test`). (`lint_em3_file` in `src/build_support/lint/headers/file_linters.rs` already enforces line-1 `#!/usr/bin/env em3`, line-2 `@EM3Syntax(...)`, and `DEFAULT_AGPL_HEADER` across repository `.em3` files.)
  - Implement multi-line `A | B` / `A & B` type parsing in unambiguous type contexts (rejecting leading `|`), whole-file routine signature lowering, strict `match`, generics & phantom `brand` monomorphization, `unit` dimensional checking, `indirect` / `Box/<T>` / `Cons/<T>`, `l/<Elem, IndexType>` & `NonEmpty/<T>`, `linear` obligation checking, `refcount == 1` CoW `&mut` unsharing + `.copy()` / `.deepCopy()`, `impure with ...` capability checking, `noalloc` verification, module-level `test [label] { ... }` blocks (and migrate `.em3` modules to include block tests where useful), hygienic `macro` expansion, `parScope` / `Job/<T>`, and `Dc -> .em3` round-trip formatting.
- Implement Tier 2 self-hosted EM3 compiler passes & domain/stdlib layers (in EM3 Core): Value/CoW `class` OOP, `.d.ts` shape operators, `pub pattern` active patterns, `requires`/`ensures`/`invariant`/`decreases` test instrumentation & `verified` formal proof checker, `packed struct` bit codecs, `grammar` / `rx`, `sel { ... }` Dc tree selectors & CoW zippers, virtual/intensional Datalog `derive` / `query` (with distributed/cluster pre-indexing vs. on-demand evaluation) & in-graph storage/index/migration engine over minimal host ordered-KV capabilities, COBOL `pic` / `.formatPic` / `report`, `std/table` (`Table/<Row>` & `sheet { ... }`), `std/math/sym` (`sym { ... }` & `rules { ... }`), `std/chart` & `std/draw`, `std/float`, Dc-native GUI terminal + `inspectDcs`/`bat`, and out-of-band graph debug symbol metadata.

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
- (`Partially Implemented`) Host <-> WASM capability communication stability (`Dc 2616 "Request host capability"`): capability domain classification in `src/runtime/runtime.rs` now uses typed semantic Short Dcs (`Dc 1939 "Minimal query of system graph"`, `Dc 1940 "Execute pure WASM program"`, `Dc 1957 "Host filesystem operation"`, `Dc 1958 "Host network operation"`, `Dc 1959 "Host clock or timer operation"`, `Dc 1960 "Request additional compute quota"`, and `Dc 1961 "Direct raw query of System block of global graph"`) with graph syntax rules, `Dc 552 "Begin error record"`..`Dc 553 "End error record"` denial records, and ASCII scraping retired.
  - **Pending Work**: Define concrete `[atom_dc]` sub-operation vocabularies and sandboxed live host handlers for `Dc 1957 "Host filesystem operation"`, `Dc 1958 "Host network operation"`, and `Dc 1959 "Host clock or timer operation"` once effectful EM3 documents invoke them.
- Surface semantic statements omitted from mixed-document display frames in an inspector / document-properties UI window rather than only omitting them from document content output.
- Real subprocesses for WASM subdocs

Maybe already addressed - CLI help should use branding switch for name.

- Reorganize workspace so the new "main" implementation is no longer buried in src/formats/dcdata/data-src/impls/std/....em3 but instead is src/{std,stage0/std,stage1/std,stage2/std}/....em3 or something like that, and the Rust runtime could be in src/host/...?
- Determining the closure of a node? (=The node and everything it depends on)
- CTBNBDL file format update: for first system graph block, start with a Markdown instruction block outlining the general idea and how to build/bootstrap/run Collective Toolbox given a WASM interpreter immediately after binary header; 'nestable' region checksums like Git; maybe a newline after each set of statements so it's semi-readable as text? (ctbnbdl is a DcMM document which is a fairly loose format so these changes should just require new Dc for "checksum of region plus preceding region's checksum+date" sort of thing and then dropping the text in, I think.)


- Look for uses of word "ledger" and consider finding a clearer term (in effect it seems to basically just be used synonymously with "graph"; maybe it can be replaced with "graph" or omitted?)
- docs search page reloads endlessly
- Don't get too hung up on supporting 'tag-soup' documents in the bootstrap parsers - it's fine if those fail early/loudly on mangled input, probably. Just make sure it is expressly treated as a deliberate simplification for bootstrapping (and e.g. if such a limitation is intentionally present in a document transformation, mark the transformation Format Dc *as* a bootstrap version in its description, with plans to add an equivalent robust document transformation Format Dc that uses a future robust EM3-implemented navigator - the bootstrap transformation and the "real" transformation would get different Dcs. Like given a StageRToStageL transformation that's implemented as a bootstrap stage, it might make sense to define both a BootstrapStageRToStageL transformation that is implemented *in* StageL and doesn't depend on an eventual robust parser/navigator, *and* an as-yet-unimplemented generic StageRToStageL transformation (if not allocated a Dc, then noted in issues.md) that will work on any document you throw at it.

# Deferred Bootstrappability, Substitute Performance, & Deterministic Replay Roadmap (Next Plan)

Moving the compiler, bundler, `Dc 1938 "Resolve to pin"` / `Dc 641 "Global graph system block most recent node ID at time of document creation"` delegation, and `Dc 1939 "Minimal query of system graph"` active-statement folding (`Dc 591 "Supersedes"`, `Dc 592 "Retracts"`, cascading `Dc 610 "Has value"` / `Dc 570 "Preferred"` inactivation, `Dc 638 "Distribute statement over each element"` + `Dc 643 "Range"` expansion, dynamic `.Semantic:Relationship` verb classification, `Unicode-17.0.0` `Dc 583 "Unicode general category"` `Dc 638 "Distribute statement over each element"` / `Dc 646 "In context of"` graph nodes, and historical pin-floor compatibility over `Dc 1961 "Direct raw query of System block of global graph"`) into the graph—plus prohibiting floating-point, GC, and relaxed-SIMD WebAssembly instructions and floating-point value-type formats fail-closed via `Dc 2736 "Is deterministic"` (`DcRole::DeterministicWasmToken` / `DcRole::AllowedWasmDocumentToken`), replacing ad-hoc capability scraping and output-storing traces with typed capability verbs (`Dc 1957 "Host filesystem operation"`..`Dc 1961 "Direct raw query of System block of global graph"`) and the minimal output-free `WasmReplayLog` (`Dc 1943 "Begin Dc document operation session replay description"`..`Dc 1944 "End Dc document operation session replay description"` in `src/runtime/trace_dc_schema.rs`, `WASM_REPLAY_LOG_SCHEMA_VERSION = 1`), fixing `Dc 1940 "Execute pure WASM program"` result-cache backend/resource-ceiling isolation and V2/V3 `WasmReplayLog` quota-grant replay parity, isolating per-job `ForceTinyWasm` / `stager_host_bridge` worker guards, deriving `graph_to_rust` crate/module buckets directly from `Dc 1963 "EM3 Module Path"` (with unnamespaced items under `other`), and switching `CtbBuf<T>` to `Rc<RefCell<...>>` with cross-call `BufRef<'_, T>` stack-buffer borrowing—leaves the following noticeably non-trivial items grouped together for the next plan:

1. **Always-Latest Stage 0 `.wat` `Dc 1936 "Dc document execution kernel"` Entry, Stage 0 Compute-Quota Instrumenter, & In-Graph `WasmReplayLog` Orchestrator**
   - **Full-source document-startup bootstrap ladder (resolved)**: Cold-boot document startup executes 100% from unlowered human-readable source in the System graph without executing any pre-baked Rust-transpiled `stager_host_bridge` pieces: Stage 0 `.wat` `f1683 "Bundle Stage 1 Dcs for WASM"` + `f1680 "StageL 3 Dcs to WASM"` over `Dc 1961 "Direct raw query of System block of global graph"` compile Stage 1 `f1681 "StageR 3 Dcs to StageL 3 Dcs"` and `f1684 "Bundle StageR bootstrap Dcs"`, which in turn compile `Dc 1939 "Minimal query of system graph"` and `std/formats/dcstring/bundler_entry` (and `.sl3`/`.sr3`/`.em3` loaders in `std/formats/stager/compile_sl3_doc`, `std/formats/stager/compile_sr3_doc`, and `std/formats/em3`) before handing off to `Dc 2608 "Convert Dc string to WASM"`, `runtime.sr3`, and `renderer.sr3`. Native `ctb-wasm-substitutes` remain strictly optional Guix-style bit-identical accelerators in `Auto` mode (`ForceTinyWasm` runs purely through the WASM runtime).
   - **Remaining gaps**:
     - Live System-block nodes ship in the signed `.ctbrsrc` resource bundle verified at startup to match the binary version, giving them the same trust level as native code. Live execution should enter through the unpinned latest Stage 0 `.wat` `Dc 1936 "Dc document execution kernel"` (acting like an `initrd` outer supervisor layer that boots and hands off to the target document like `PID 1`), enforcing the latest compute-quota metering rules (so pinning to an older graph snapshot cannot bypass resource-exhaustion fixes while functional document execution at the document's pin remains bit-for-bit identical) and resolving document pins in-graph (retiring host-side pin-floor constants `FIRST_GRAPH_RUNTIME_DISPLAY_NODE_ID` and `PIN_DESCRIPTION_INTRODUCED_NODE_ID` in `src/runtime/runtime.rs`, `FIRST_GRAPH_RENDERER_NODE_ID` in `src/renderer/renderer.rs`, and `PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID` and `FIRST_STABLE_BOOTSTRAP_BUNDLER_PIN_NODE_ID` in `src/formats/dcstring/converters/wasm/limits.rs`). During `WasmReplayLog` replay (`Dc 1943 "Begin Dc document operation session replay description"`..`Dc 1944 "End Dc document operation session replay description"`), `Dc 1946 "Execution kernel pin"` records the kernel pin at trace capture time when exact interruption-checkpoint replay across kernel metering revisions is needed.
     - Per Bootstrappable.org constraints, mechanical WASM-Dc (`Dc 1927 "Begin WASM program"`..`Dc 1928 "End WASM program"`) -> binary `\0asm` lowering belongs in the minimal host wrapper (since a standard unmodified WASM runtime consumes `\0asm` binary bytecode), whereas V2/V3 compute-quota checkpoint instrumentation on WASM-Dc token streams (`src/formats/dcstring/converters/wasm_quota.rs`) and `WasmReplayLog` (`Dc 1943 "Begin Dc document operation session replay description"`..`Dc 1944 "End Dc document operation session replay description"`) replay orchestration (`src/runtime/trace_dc_schema.rs`, including historical `accounting_version == 2` replay dispatch) must move into Stage 0 `.wat` (`Dc 1936 "Dc document execution kernel"`) + StageR 3 / EM3 in-graph keyed by `Dc 1946 "Execution kernel pin"`, retiring `wasm_quota.rs` and the temporary Rust `accounting_version == 2` `ForceTinyWasm` replay route so the host wrapper stays minimal.

2. **Retiring Remaining Host-Side Bootstrap, Inline Test, & Format-Conversion Bridges into Graph Source (+ Seed-Graph Reconciliation of Split `.sl3` Modules)**
   - Reconcile the newly split `src/formats/dcdata/data-src/stage_1_impls/std/{formats,stager3_to_stagel3}/*.sl3` modules into the seed graph via `validate-data-tables --dry-run` / `validate-data-tables --write` and regenerate `ctb-wasm-substitutes`.
   - Replace the remaining host-side StageL 3 -> Dc-WASM compiler (`src/formats/stagel/stagel3/wasm_codegen.rs` and `src/formats/stagel/stagel3/wasm_codegen/`, ~7.6k LoC, used only for host-side `Dc 1942 "Routine test suite"` / `Dc 2206 "Begin routine test block"`..`Dc 2207 "End routine test block"` inline test execution and `self_hosted_tests.rs` parity checks) with an in-graph test runner executing directly over `f1680 "StageL 3 Dcs to WASM"` and `Dc 1936 "Dc document execution kernel"`.
   - Port the remaining host orchestration logic in `src/formats/dcdata/stager_runner.rs` into StageR 3 / EM3 implementations in the graph so `stager_runner.rs` becomes a trivial native filesystem I/O wrapper.
   - Move `load_document` into StageR 3 / EM3 backed by `impls/std/formats/conversion/conversion.em3` (mirroring `src/formats/conversion/conversion.rs`), and add non-Unicode `impls/std/formats/encoding/{ascii,...}/from_dcs.em3` encoders.
   - Tighten mixed-WASM stream handling in `src/formats/dcdata/data-src/impls/std/formats/transformations/dc_to_stager3.sr3` (`f1682 "Dc string to StageR 3 Dcs"`): support top-level stream-position `Dc 1927 "Begin WASM program"`..`Dc 1928 "End WASM program"` execution in `checkStreamExprRole`, and reject bare unframed WebAssembly instruction tokens `Dc 647 "WASM unreachable"`..`Dc 1926 "WASM Reserved 0xFD 0xFF 0x03"` fail-closed in `isUncompiledCodeToken`.

3. **Eliminating Redundant 21-Byte `DcMM` File Headers Across Host <-> WASM IPC & `WasmReplayLog` Serialization**
   - In `src/formats/dcstring/converters/wasm/session.rs` (and `wasm.rs`), `DcWasmSession::provide_input` and `DcWasmSession::provide_capability_response` currently slice off `DCMM_HEADER_LEN` (21 bytes) before writing raw DcTF bytes into WASM linear memory, while `decode_output_bytes_to_dcmstring` allocates and prepends `DCMM_MAGIC` + `DCMM_UUID` on every guest output / capability request to construct a `DcMstring`.
   - In `src/runtime/trace_dc_schema.rs`, `WasmReplayLog::to_dc_document` / `HostInterruptionResponseDcV1::try_from_response` store `Dc 1948 "Execution session initial input"` and `Dc 1950 "Host capability response"` via `BinaryPayload` (`Dc 203 "Begin encapsulated binary data"`..`Dc 204 "End encapsulated binary data"`) calling `.as_bytes()` (which includes each inner `DcMstring`'s 21-byte `DcMM` header) instead of embedding the Dc stream directly. [Operator note: The `DcMM` header is mostly relevant for writing files to disk; it is redundant in IPC and embedded Dc replay streams where both ends already speak DcTF.]

4. **In-Graph StageL 3 Hash Tables (`map/<K, V>`) & StageR 3 / EM3 Linear/CoW Buffer Mutation**
   - Replace linear `l/entry` symbol-table scans in the StageR 3 / EM3 compiler (`4.22x` `parse+validate` gap on large modules like `u128.sl3`) with an in-graph StageL 3 open-addressing hash table (`map/<K, V>` / `r/<K, V>`) built directly over `buf/T` (`Dc 2577 "StageL buffer type"`), requiring zero changes to Stage 0 `.wat` `f1680 "StageL 3 Dcs to WASM"`.
   - In the current StageR 3 -> StageL 3 lowering, `&mut` does not lower to mutable linear `buf/T` parameters or CoW uniqueness-checked buffers—so mutating large `l/u8` sequences across StageR 3 / EM3 call boundaries is not `O(1)` in-place yet unless either linear `buf/T` parameter lowering or runtime CoW uniqueness tracking (`Arc::make_mut` / `Rc::make_mut` parity across WASM and `graph_to_rust`) is added.

5. **Strictly Monotonic Global Graph Pinning, Parent-Hash Chaining, & Distributed History Availability**
   - Rather than per-block watermarks for Wikidata or other datasets, global graph node allocation should be strictly monotonic in-order with Git-like parent-hash chaining on each subsequent node (so a `git-fsck` equivalent can verify the entire append-only graph up to any node ID from that node alone). Given the System-block pin (`Dc 641 "Global graph system block most recent node ID at time of document creation"`), the global graph pin, and an optional local/team overlay graph pin when a document exists inside a local or team graph, the complete graph state is uniquely and verifiably determined.
   - Because superseded historical nodes are split into `system_graph_history.rsrc`, deployments without local history bundles (or with future distributed graph shards) will need deterministic on-demand fetching of verified append-only history chunks.

6. **Cross-Architecture Deterministic Replay CI (`i586`, `arm64`, Big-Endian `powerpc`)**
   - Running `src/formats/dcstring/tests/validated_pin_replay.rs` and end-to-end document replay suites across `linux-x86` (`i586`), `mac-arm64`, and big-endian `mac-ppc` (`powerpc-apple-darwin8`) will mechanically verify endianness, 32-bit vs. 64-bit host `usize` handling, and bit-identical document byte output across architectures (covering all document outputs uniformly, without any special distinction between raster pixels and other deterministic byte outputs).
