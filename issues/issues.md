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

- Propose and obtain explicit prior operator approval for the subdocument frame Short Dc pair and any remaining unassigned EM3 Token / semantic Short Dcs before adding rows to `src/formats/dcdata/data-src/categories/*.csv`.
- Implement top-level `#!/usr/bin/env ctoolbox` script-path CLI dispatch in `src/cli/` (`ctb-cli`) when `argv[1]` does not match a registered CLI subcommand and names an existing `.em3`/`.dcmm` file or `#!`-prefixed script.
- Implement Tier 1 EM3 Core (`@EM3Syntax(Strict 3.0)` only) in `src/formats/dcdata/data-src/impls/std/formats/em3/`:
  - Restrict Tier 1 input exclusively to `@EM3Syntax(Strict 3.0)` (moving `Flexible`, `Literate`, `Shell`, `Template`, `Speakable`, `SpeakableOnly`, `Lang_*` modifiers, `_` / `any` `Dc 275 "Built-in type identifier: * (Object or any subtype)"`, `goto`, punctuation mode-switch shorthands, and multi-paradigm surface aliases to Tier 2 so the StageR 3 bootstrap compiler handles only one canonical spelling per concept; keep `` `{ ... } `` and `eval`/`evalWith` snippets header-optional), enforce ASCII-only identifier case-insensitivity (formatting non-ASCII identifier Dcs as `@u...@` / `@...@` shorthands), strip line-1 `#!/usr/bin/env ctoolbox` shebangs, add `Flexible`-only zero-width `\<newline>` (`\n`, `\r`, `\r\n`, `U+0085` NEL -> `Dc 253 "Split source line here"`, excluded inside single-line comments) + single-quoted `\'` / `\\` support in `lexer.sr3` / `lexer_str.sr3`, and extend `std/formats/stager/lint` (`lint.sr3`) for `Strict` subset rules, `Literate` initial block-comment depth, single-quoted `\'` / `\\` in `skipQuotedOnLine`, leading-`(` top-level S-expression declaration docblock detection, and new top-level declaration keywords (`unit`, `indirect`, `linear`, `packed`, `pattern`, `derive`, `test`).
  - Implement canonical `s` chunking normalization (including `$a . $b` seam re-normalization on completed `Dc 203 "Begin encapsulated binary data"`..`Dc 204 "End encapsulated binary data"` runs), contextually typed unsuffixed integer literals (rejecting unconstrained/ambiguous/out-of-range literals), multi-line `A | B` / `A & B` type parsing in unambiguous type contexts (rejecting leading `|`), whole-file routine signature & `: out Seq` / `: out stream/<T>` lowering (requiring explicit `yield` / `yield from` for code-mode expressions in `Strict 3.0`), type-stable 3-way `[]` / `[]?` (`getku`/`sliceku`) / `[]!` (`getsu`/`slicesu`) indexing/slicing, `.take(n)`, `.first()` / `.last()` / `.rest()`, & `&mut` mutation (`[]?`/`[]!`, `.push`, `.pop`, `.shift`, `.unshift`, `.append`) across dynamic lists and `r/` key-value arrays (plus two-axis `seq/<T, E>` indexing and infallible bare `[]` on intrinsic declared-shape types: tuples, closed `r/{...}`, `NonEmpty/<T>`, and fixed-size `T[N]`), compound assignments (`+=?`..`%=?`, `+=!`..`%=!`, `.=`, `+=`..`*=`), exact integer `/` (`/?`, `/!`) alongside truncating `tdiv*`/`rem*` and Euclidean `ediv*`/`%` (`mod*`), strict exhaustive `match` (including sequence/slice patterns `[$first, $second, ...]`), bidirectional UFCS/member collision checking (`use ... as ...`), generics (`Ordinary` default bound with `/<T: Affine>` / `/<T: Linear>` opt-ins accepting less-restricted tiers) & uninhabited-`enum` phantom `brand` monomorphization, function types carrying `[throws E] [impure with ...] [noalloc] [conststack]`, `unit` dimensional checking, `indirect` / `Box/<T>` / `Cons/<T>` (`Cell` with `Zell` alias in `Flexible`/`Speakable`), `l/<Elem, IndexType>` / `NonEmpty/<T>` / `NonZero*`, compile-time proof-checked `+!`/`-!`/`*!`/`/!`/`%!` arithmetic, transitive 3-tier `Ordinary` / `Affine` / `Linear` ownership & all-exit-path obligation checking (`errdefer` disarmed on consumption, CoW containers restricted to `Ordinary`, and `immu _ = ...` + composite propagation bans on `Linear` and `must_use` `result`), per-level shallow CoW `&mut` unsharing + full borrow-duration exclusivity + `.copy()` / `.clone()` / `.deepCopy()`, `impure with ...` capability checking (with `@pin` global-graph reads and pure `&` subprocesses treated as pure, `val :>` (`:>?`) anonymous live-graph node creation requiring `graph`, and `sessionGraphView() -> GraphView` for explicit pure `query (&view)` / `reason (&view)` overlay snapshots), production-only `noalloc` & `conststack` verification, infallible `Drop`, `defer`, & `errdefer` (with post-cleanup tail-call elaboration and post-commit fallible-`errdefer` lints), module-level `test [label] { ... }` blocks, scope-transparent `shell { ... }`, `speakable { ... }`, `codemode { ... }`, & `unscoped { ... }` blocks + `scopush[:label] [use(...)]` / `scopop[:label] [use(...)]` lexical hygiene blocks + `->` / `>>` / `<-` redirections, inline subdocument framing `e($val, [$opts])` + `std` `frame($val, [$opts])` + `{!! ... !!}` unframed splicing + `Node` reference Dc embedding + static `@l123@(...)` & dynamic `$doc(...)` (`s`/`dcs`/`code`/`Node`) callable documents, explicit `~macroName` (`expand`) macro invocation + literal AST expansion + pure `eval/<T>` & capability-bounded `evalWith` (keyed on `(snapshot_pin, target_type, capability_mask, profile_lang, blake3(code_dcs))`), memoized `seq/<T, E>` vs. affine single-pass `stream/<T, E>` + bounded-record `maxRecordLen` `Reader/<Seq>` / staged `Writer/<Seq>`, `parScope` (with left-to-right tree-order logical V2 compute quota & divergence commits) / `Job/<T, E>` / `std/sync` (`OptimisticCell` optimistic snapshot + atomic CAS + `SyncError::Conflict` / `LeaseExpired` on supervisor suspension), and separated lossless `Dc -> .em3` source reconstruction vs. `std/formats/em3::formatTokens` (infallible on non-`Strict` profiles) & `std/formats/em3::formatTokensStrict` (returning `err` on non-`Strict` constructs).
- Implement Tier 2 full multi-profile front-end, self-hosted compiler passes, & domain/stdlib layers (authored in `@EM3Syntax(Strict 3.0)`, compiled by Tier 1): full `@EM3Syntax(Flexible 3.0)` / `Literate 3.0` / `Shell 3.0` / `Template 3.0` / `Speakable 3.0 [Lang_*]` / `SpeakableOnly 3.0 [Lang_*]` desugaring into `Strict 3.0` (including `Ordinary`-restricted `_` / `any` `Dc 275 "Built-in type identifier: * (Object or any subtype)"` & invalidation-safe heterogeneous `l/_` / `r/<K, _>` containers, pervasive Lisp/Scheme S-expression parenthesization, lazy `iif($c, $a, $b)`, `.head()` / `.car()` / `.cdr()` / `get(...)` / `slice(...)` sequence aliases, `,,,`/`'''`/`---` & `verb,` / `verb'` / `verb,'` / `verb,-` mode shorthands, unary `<- src` file slurp, `--` end-of-options & whitespace-preceded `//` Shell comments, Speakable `na`/`ket`/`kel`/`zathe`/`theythe`/`dithe`/`aby <k>`/slot-aware `oneself`/`num <digits>`/initial-capital proper nouns/NATO `spelled ...` literals, VSO/BASIC/shell surface aliases, and `goto` CFG lowering), Value/CoW `class` OOP (with explicit `pure`/infallible `prop` blocks & `private set` / `private(set)`), `.d.ts` shape operators, `pub pattern` active patterns, compile-time-proven `requires`/`ensures`/`invariant`/`decreases` formal verifier (requiring `halts` on transparently unfolded predicates and distinguishing counterexamples from inconclusive proofs) + zero-assumption opt-out `unverified requires` / `unverified ensures` / `unverified invariant` / `unverified decreases` `test`-time instrumentation, `packed struct` bit codecs, `grammar` / `rx`, `sel { ... }` Dc tree selectors & CoW zippers, virtual/intensional Datalog `derive` / `query` / 4-valued `Truth` `reason` (with explicit `$stmt = (...)` joins, `GraphView` overlays, and distributed/cluster pre-indexing vs. on-demand evaluation) & in-graph storage/index/migration engine over minimal host ordered-KV capabilities, dependent-`immu` `validate { ... }`, COBOL `pic` / `.formatPic` / `report` + `std/money` `scaleLines` & `scaleAmount`, `std/table` (ordered-tuple `SortedBy/<Row, (...)>`, `Table/<Row>`, & `~sheet { ... }`), `std/math/sym` (`sym { ... }` & `rules { ... }`), `std/chart` & `std/draw`, `std/float`, Dc-native GUI terminal + `inspectDcs`/`bat`, and out-of-band graph debug symbol metadata.
- Execute validation Experiments `A`–`L` in `src/formats/stagel/docs/em3.md` Section 10.6 (including multi-speaker acoustic dictation Experiment `J` prior to freezing English `Speakable` keywords and independent natural-language corpus Experiment `K`).

## Deferred Extensions

- Direct Rust -> EM3 translation in EM3 (specifically valuable for translating `unsafe` Rust and inline assembly into deterministic, guaranteed-replayable EM3 state transitions -> StageR -> safe Rust / WASM).
- Opt-in specialized `@EM3Syntax(...)` profiles/extensions lowering into ordinary explicit EM3 Core (such as Lisp/Scheme fluid dynamic bindings & condition/restart handlers, or explicit aspect-oriented decorators/interceptors), keeping the `Flexible` profile low on non-local magic.

# Runtime and renderer architecture (`Partially Implemented`)

## Pending Work

- Accept explicit bottom-typed `fault` (`Dc 2454 "Fault trap"`, `Dc f1426 "Never"`) in StageR 3 Token Dcs and `f1681` (`stage_1_impls/std/stager3_to_stagel3` and `impls/std/formats/stager`) for unreachable `match` arms lowered from verified EM3 `!` operations, while enforcing the ban on hand-written `fault` / raw `@2454@` outside `test` blocks across System-block and `std/*` `.sr3`/`.em3` files in `ctb-lint stagel` (and emitting compiler/converter warnings on raw `@2454@` in user `.em3` files).

- Migrate the modular StageR 3 standard-library, runtime, and renderer modules (`impls/std/.../*.sr3`) to `.em3` once EM3 bootstrap lowering is complete, and retire the remaining Rust `ctb-renderer` IPC shim and non-bootstrap `ctb-runtime` wrappers so `ctb-workspace` spawns the graph runtime and renderer documents directly over the WASM/capability host.
- Terminal rendering: Replace the temporary fixed four-space (`U+0020` x 4) tab expansion and unconditional `U+0085` line-break mapping with configurable user/document tab stops and terminal capability negotiation.
- Design and implement GUI drawing primitives, styling/shaping (`Cf` format characters such as ZWJ/BiDi controls are currently rejected with other `C*`/`!C*` controls except `U+0085`), dimensionality-reduction document transformations (e.g. flattening 3D/higher-dimensional coordinates to 2D), and non-teletype render targets (`Videoterminal`, `Web`, `Raster`, `Vector`, `Print`, VR).

- Audit direct uses of generic `Dc 547 "Begin operation session description"`..`Dc 548 "End operation session description"` across the codebase (such as CSC transfer journals in `src/io/csc/journal.rs:208` and `src/io/csc/journal/scanner.rs:148`) and define/migrate each subsystem to a domain-specific session refinement rather than emitting the unspecific base delimiters directly.

- put those long WASM-y things like emitDc203FrameStep into WAT (or StageR lowered to WAT) and then convert them to WASM Dcs - agent writes "there is no deep requirement to hand-assemble dcWasm* tokens line-by-line other than what converters currently exist in-graph vs. on the host"

- Shrink bootstrap root down further. "That’s ~14,600 lines of .wat. For a trust root that is supposed to be auditable, minimal, and frozen across versions (BootstrapKernelVersion::V1), that is a very large and brittle surface"

- ctoolbox -h is much slower than build from b1ccf7faa30ff4af3467e5fdd31e99ae41ddf114
- Dithering
- E2e installer test in VM
- (`Partially Implemented`) Host <-> WASM capability communication (`Dc 2616 "Request host capability"`):
  - **Pending Work**: Define concrete `[atom_dc]` sub-operation vocabularies and sandboxed live host handlers for `Dc 1957 "Host filesystem operation"`, `Dc 1958 "Host network operation"`, and `Dc 1959 "Host clock or timer operation"` once effectful EM3 documents invoke them.
- Surface semantic statements omitted from mixed-document display frames in an inspector / document-properties UI window rather than only omitting them from document content output.
- Real subprocesses for WASM subdocs

- Make sure csc handles compression flag and associated fork/xattrs properly: https://blog.yossarian.net/2026/12/20/a-17-year-old-macos-bug

- Reorganize workspace so the new "main" implementation is no longer buried in src/formats/dcdata/data-src/impls/std/....em3 but instead is src/{std,stage0/std,stage1/std,stage2/std}/....em3 or something like that, and the Rust runtime could be in src/host/...?
  - Better: move hosts to hosts/{main,mini}, maybe, with main being the Rust implementation.
- Determining the closure of a node? (=The node and everything it depends on)

- "Bit-for-bit parity between:

native graph_to_rust substitutes vs. Dc f1680 "StageL 3 Dcs to WASM" execution,
HEAD outer vs. Pinned inner quotas,
exact op_ordinal / step-boundary preemption, and
pure-compute caching keys

is a great guarantee, if it’s mechanically enforced. Right now, there are a lot of ways a seemingly harmless optimization (to CtbList, GraphSubCtx, LEB128 encoding, or linear-memory layout) can silently shift a checkpoint ordinal or poison a cache. You’ll want automated differential fuzz/replay tests in CI that run the exact same pinned documents + replay logs under both native substitutes and unaccelerated WASM and assert byte-identical trace outputs"

- docs search page reloads endlessly
- Don't get too hung up on supporting 'tag-soup' documents in the bootstrap parsers - it's fine if those fail early/loudly on mangled input, probably. Just make sure it is expressly treated as a deliberate simplification for bootstrapping (and e.g. if such a limitation is intentionally present in a document transformation, mark the transformation Format Dc *as* a bootstrap version in its description, with plans to add an equivalent robust document transformation Format Dc that uses a future robust EM3-implemented navigator - the bootstrap transformation and the "real" transformation would get different Dcs. Like given a StageRToStageL transformation that's implemented as a bootstrap stage, it might make sense to define both a BootstrapStageRToStageL transformation that is implemented *in* StageL and doesn't depend on an eventual robust parser/navigator, *and* an as-yet-unimplemented generic StageRToStageL transformation (if not allocated a Dc, then noted in issues.md) that will work on any document you throw at it.

- Look for uses of word "ledger" and consider finding a clearer term (in effect it seems to basically just be used synonymously with "graph"; maybe it can be replaced with "graph" or omitted?)

- spelled comments/docblocks? spelled sections *within* otherwise spoken/word-oriented strings, comments, etc?
- 50000 local per-function cap; 128 MiB single-step output cap - probably it should auto-split during final StageL -> WASM lowering if these limits are intrinsic to WASM or to common WASM runtimes?
- Organize code and bootstrap process such that:
  - All "canonical" stdlib code is implemented in EM3 Strict
  - All "canonical" stdlib code that is compiled using bootstrap/early-tier compilers gets *recompiled* using the completed compiler, so all safety checks have been validated for the stdlib.
  - By "canonical" stdlib, I mean everything importable from user code that's not *explicitly* marked as "bootstrap" in the routine name or document format transformation name.
  - Make sure all capabilities in bootstrap stage are available in the "canonical" stdlib.
  - Keep the bootstrap stages as minimal as possible; prefer moving code into EM3 in the "canonical" stdlib when not required for bootstrapping once EM3 is working.
  - Consider moving all StageL/StageR code currently in src/ into a separate bootstrap/stage4 folder.
  - Consider alternate structures to what I've proposed here that provide the same assurances. (I thought about suggesting recompiling lightly-transformed StageR files using EM3 - which might not be *bad* to do to check them - but it wouldn't provide the same level of checking, because StageR doesn't try to express as much detail in the language.)
- Does EM3 accommodate automated/built-in fuzzing as-is at the language level? Does it need any changes to facilitate that? Should it have configuration facilities built into the language? I think it would be kind of handy to be able to say `ctoolbox em3 fuzz` just like you can say `cargo test` and it'll take care of it itself. Also, there's no `ctoolbox em3 test` runner yet I don't think, or other similar tooling that should be mentioned somewhere like `ctoolbox em3 check` and/or `ctoolbox em3 lint`; I think there already is `ctoolbox em3 fmt`. Also there should be a rust-analyzer equivalent.
- Check if any changes are needed to EM3 implementation for the recent changes to the spec.
- Document somewhere that the spec is canonical, not the compiler, at least for now.
- In-role and except don't seem like opposites. What about not-in-role and ... set-union, maybe? as opposites for those two? What set operations are there? E.g. on l/ or maps - union, intersection, etc. Is there a way to say all natural numbers where (some criterion) holds true, excluding the intersection of two other sets, or that kind of expression? "Seeking" and "instead-of" also don't seem like opposites.
- "oneself" is not varying on number, so it should probably be, maybe, "themself"? So that it doesn't sound too odd regardless of the number of what it's referring to.
- Dcs for licenses - corresponding to SPDX identifiers, and able to have AND, OR, etc. operations applied to them, and able to be accompanied with "Equivalent representations" for a SPDX license header line or "Partially equivalent representations" for a full textual copyright header block?
- Review Clippy lints and add relevant ones to EM3?
- Document that the spec is the canonical document defining EM3

- 2. **Pick one forcing-function workflow** (the one in `notes/mvp-roadmap.md` is already good: open a real document or archive in the workspace, inspect its assertions/history, make an edit, replay it, restart without losing state) and require every new change to directly unblock it.
3. **Invest in automated parity testing** between native substitutes and unaccelerated WASM on pinned replay fixtures, including mid-step quota clamping and blocked-graph-resolution states.

- Ensure the host can tell why a document is blocked. I think this is handled already by the host being able to see that it can't return a capability request. Relevant for workspaces - a workspace should be able to open a subdocument, have *that subdocument* block on something, and let the workspace keep running - how far up the tree of parent documents a blocked document should freeze is an important distinction.

- Consider graph growth and size. Further limiting the bundled graph to only the closure of the workspace itself and the Dc metadata would help somewhat. Potentially a binary format for .ctbnodes, though that introduces the risk of blunders like the ambiguous frame type bytes in earlier DcMM versions.

# Deferred Bootstrappability, Substitute Performance, & Deterministic Replay Roadmap (`Partially Implemented`)

1. **In-Graph `WasmReplayLog` Orchestrator & Remaining `PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID` Host Pin Floor**
   - Move `WasmReplayLog` (`Dc 1943 "Begin Dc document operation session replay description"`..`Dc 1944 "End Dc document operation session replay description"`) replay orchestration (`src/runtime/trace_dc_schema.rs`, including historical `accounting_version == 2` replay dispatch) into Stage 0 `.wat` (`Dc 1936 "Dc document execution kernel"`) + StageR 3 / EM3 in-graph keyed by `Dc 1946 "Execution kernel pin"`, retiring the temporary Rust `accounting_version == 2` `ForceTinyWasm` replay route and the remaining `PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID` fallback reference in `src/formats/dcstring/converters/wasm/stager_and_substitutes.rs` so the host wrapper stays minimal.

2. **Retiring Remaining Host-Side Orchestration & Format-Conversion Bridges into Graph Source**
   - Port the remaining host orchestration logic in `src/formats/dcdata/stagel3/stager_runner.rs` into StageR 3 / EM3 implementations in the graph so `stager_runner.rs` becomes a trivial native filesystem I/O wrapper.
   - Retire the legacy host converter-chain and splice-evaluation bridge (`src/formats/dcstring/converters/wasm/converter_chain.rs` and `src/formats/dcstring/navigator/eval.rs`), routing all document evaluation and converter chains through in-graph `Dc 1936 "Dc document execution kernel"` and `src/formats/dcdata/data-src/impls/std/formats/dcstring/converter_chain.sr3` so the host only retains the minimal Stage 0/Stage 1 cold-boot seed loader (`f1683` / `f1684` + `f1681` + `f1680`) for compiling the entry kernel when running without substitutes.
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
