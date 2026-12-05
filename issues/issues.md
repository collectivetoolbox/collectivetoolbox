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

1. **`#[inline(never)]` threshold on medium helpers ([wasm_to_rust.rs](file:///workspaces/ctoolbox/src/formats/dcstring/converters/wasm_to_rust.rs#L48)):**
   `INLINE_NEVER_BYTECODE_THRESHOLD` is currently `128` WASM bytes to keep compile times fast. In release builds (`opt-level = 3`), `#[inline(never)]` still prevents LLVM from inlining helpers larger than `128` WASM bytes inside tight loops; if profiling shows hot medium helpers, consider raising the threshold or restricting `#[inline(never)]` to `tail_dispatch_*` and genuinely large functions.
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

# EM3 to-do/TBD

## TBD features

- Selecting parts of a document like jQuery? Blocks of code and graphical document regions are both tree-ish structures. Doesn't necessarily need to be restricted to graphical elements.
- Graph queries.
- Spreadsheet-style table operations?
- Math, maybe something like Wolfram Language.
- Note that in Dc native gui terminal, cat of a document would show it rendered/interactive like in Mathematica, since everything is a string. To inspect a file… maybe bat?
- Notebook syntax - special kind of comment maybe, like the template mode but it’s documentation/notes instead of template content?
- Chart definitions; drawings.

- Maybe the EM3 parser should warn or error if it can’t roundtrip a source file perfectly.
- Encoding for EM3 files is DcTF (in other words, literal Dcs in their native encoding can be used in place of @123@). Since DcTF is a superset of UTF-8, ordinary UTF-8 files are the most typical form of EM3 files.
- Note that any Dcs can be used by Dc shorthand @123@ in identifiers, module names, file names, etc. That way, even if they wouldn't be syntactically valid EM3 in that position, they can still be used.


- > 1116724,2612,Convert mixed-mode string to Dc string,0,BN,,!Cx,.EM Builtins,"@ident(""DcsFromSOp""), : ~ [el_expr]","Validates that an s (DcMst) value contains no encapsulated binary runs, returning result/dcs (err invalidEncoding if binary segments are present)."
??? There's nothing special about binary segments in DcMM that would make them invalid strings. This should be changed to validate only the encoding and convert properly, since there's no legitimate use case for the documented behavior and it could only ever lead to weird and confusing bugs. Also check calls/references to it, e.g. I found this because the incorrect behavior had been copied into a docblock somewhere in the EM3 implementation.

- EM3: Looks like parseTypeAt does not implement parentheses to group union/intersection expressions, possibly. Should check that.


# Runtime and renderer architecture

- This needs to be moved into EM3/StageR code. Rendering logic also needs some work - most notably it relies on semantic-to-text transformation *in* the renderer, instead of constructing the UI in the runtime and then rendering that. It should reject Dcs in frames coming out of the runtime that are not actually drawable objects - at the moment, that means graphical characters and relevant control sequences, and later, drawing primitives, etc for GUI.
- It should be refactored to organize the code. Currently, impls/std has "teletype.sr3" (which also happens to include an implementation of semanticToText transformation according to the docblock) and "convert_dc_string_to_wasm.sr3". It should use a neat structure, probably something like: impls/std/formats/transformations/dc_to_wasm.em3, impls/std/formats/transformations/semantic_to_text.em3, impls/std/formats/encoding/{unicode,ascii,etc}/from_dcs.em3, impls/std/formats/terminal/teletype.em3, impls/std/runtime/runtime.em3 (runs the document and emits frames in Dc-document format - applying any needed transformations for display like semanticToText - though running semanticToText unconditionally over the entire document does not seem right - in a viewer, for instance, unless a document is *only* consisting of semantic statements, I'd expect the semantic statements to be in an "inspector" or "document properties" type of window, like in LibreOffice or iWork, rather than output as if they're part of the document), impls/std/renderer/renderer.em3 (renders frames to output format - teletype, videoterminal, raster, Web, VR, etc - this is where validation that they're actually rendered documents would live. This would I imagine call out to document transformations to reduce dimensionality, like flattening 3D or higher-dimensional coordinates to 2D for display on screen).
- convert_dc_string_to_wasm.sr3 should be smaller. It should be implemented as document transformations: Dc string -> StageR 3 (which I assume is most of what's in there now), StageR 3 -> StageL 3, StageL 3 -> WASM. In other words, I'd expect its implementation to be basically just a few lines, and the bulk of it to be in impls/std/formats/transformations/.
- The function load_executable_dc_document in runtime.rs is a reinvented wheel. In the short term, it should get rid of the word "executable" as all Dc documents are executable and so it makes no sense. Also, since it converts documents to the native Dc format but doesn't require them to start that way, the word "dc" in its name should also go away. It should just be called "load_document", and be, I think, a trivial wrapper around the existing conversion API in src/formats/conversion. It also looks like it doesn't use the standard CLI operations for document format handling, though I may be overlooking it. In the longer term, (a) it should be in StageR 3; (b) it should be using impls/std/formats/conversion/conversion.em3, which should be the same intent as src/formats/conversion/conversion.rs.
