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
  - Implement canonical `s` chunking normalization (including `$a . $b` seam re-normalization on completed `Dc 203 "Begin encapsulated binary data"`..`Dc 204 "End encapsulated binary data"` runs), contextually typed unsuffixed integer literals (rejecting unconstrained/ambiguous/out-of-range literals), multi-line `A | B` / `A & B` type parsing in unambiguous type contexts (rejecting leading `|`), whole-file routine signature & `: out Seq` / `: out stream/<T>` lowering (requiring explicit `yield` / `yield from` for code-mode expressions in `Strict 3.0`), type-stable 3-way `[]` / `[]?` (`getku`/`sliceku`) / `[]!` (`getsu`/`slicesu`) indexing/slicing, `.take(n)`, `.first()` / `.last()` / `.rest()`, & `&mut` mutation (`[]?`/`[]!`, `.push`, `.pop`, `.shift`, `.unshift`, `.append`) across dynamic lists and `r/` key-value arrays (plus two-axis `seq/<T, E>` indexing and infallible bare `[]` on intrinsic declared-shape types: tuples, closed `r/{...}`, `NonEmpty/<T>`, and fixed-size `T[N]`), compound assignments (`+=?`..`%=?`, `+=!`..`%=!`, `.=`, `+=`..`*=`), exact integer `/` (`/?`, `/!`) alongside truncating `tdiv*`/`rem*` and Euclidean `ediv*`/`%` (`mod*`), strict exhaustive `match` (including sequence/slice patterns `[$first, $second, ...]`), bidirectional UFCS/member collision checking (`use ... as ...`), generics (`Ordinary` default bound with `/<T: Affine>` / `/<T: Linear>` opt-ins accepting less-restricted tiers) & uninhabited-`enum` phantom `brand` monomorphization, function types carrying `[throws E] [impure with ...] [noalloc] [conststack]`, `unit` dimensional checking, `indirect` / `Box/<T>` / `Cons/<T>` (`Cell` with `Zell` alias in `Flexible`/`Speakable`), `l/<Elem, IndexType>` / `NonEmpty/<T>` / `NonZero*`, compile-time proof-checked `+!`/`-!`/`*!`/`/!`/`%!` arithmetic, transitive 3-tier `Ordinary` / `Affine` / `Linear` ownership & all-exit-path obligation checking (`errdefer` disarmed on consumption, CoW containers restricted to `Ordinary`, and `const _ = ...` + composite propagation bans on `Linear` and `must_use` `result`), per-level shallow CoW `&mut` unsharing + full borrow-duration exclusivity + `.copy()` / `.clone()` / `.deepCopy()`, `impure with ...` capability checking (with `@pin` global-graph reads and pure `&` subprocesses treated as pure, `val :>` (`:>?`) anonymous live-graph node creation requiring `graph`, and `sessionGraphView() -> GraphView` for explicit pure `query (&view)` / `reason (&view)` overlay snapshots), production-only `noalloc` & `conststack` verification, infallible `Drop`, `defer`, & `errdefer` (with post-cleanup tail-call elaboration and post-commit fallible-`errdefer` lints), module-level `test [label] { ... }` blocks, scope-transparent `shell { ... }`, `speakable { ... }`, `codemode { ... }`, & `unscoped { ... }` blocks + `->` / `>>` / `<-` redirections, inline subdocument framing `e($val, [$opts])` + `std` `frame($val, [$opts])` + `{!! ... !!}` unframed splicing + `Node` reference Dc embedding + static `@l123@(...)` & dynamic `$doc(...)` (`s`/`dcs`/`code`/`Node`) callable documents, deterministic `(macro_dc, binder_ordinal, nesting_depth)` hygienic `macro` expansion + pure `eval/<T>` & capability-bounded `evalWith` (keyed on `(snapshot_pin, target_type, capability_mask, profile_lang, blake3(code_dcs))`), memoized `seq/<T, E>` vs. affine single-pass `stream/<T, E>` + bounded-record `maxRecordLen` `Reader/<Seq>` / staged `Writer/<Seq>`, `parScope` (with left-to-right tree-order logical V2 compute quota & divergence commits) / `Job/<T, E>` / `std/sync` (`HostLock` optimistic snapshot + atomic CAS + `SyncError::Conflict` / `LeaseExpired` on supervisor suspension), and separated lossless `Dc -> .em3` source reconstruction vs. canonical `Strict` presentation (`ctb fmt --strict` refusing non-`Strict` semantic constructs with a diagnostic).
- Implement Tier 2 full multi-profile front-end, self-hosted compiler passes, & domain/stdlib layers (authored in `@EM3Syntax(Strict 3.0)`, compiled by Tier 1): full `@EM3Syntax(Flexible 3.0)` / `Literate 3.0` / `Shell 3.0` / `Template 3.0` / `Speakable 3.0 [Lang_*]` / `SpeakableOnly 3.0 [Lang_*]` desugaring into `Strict 3.0` (including `Ordinary`-restricted `_` / `any` `Dc 275 "Built-in type identifier: * (Object or any subtype)"` & invalidation-safe heterogeneous `l/_` / `r/<K, _>` containers, pervasive Lisp/Scheme S-expression parenthesization, lazy `iif($c, $a, $b)`, `.head()` / `.car()` / `.cdr()` / `get(...)` / `slice(...)` sequence aliases, `,,,`/`'''`/`---` & `verb,` / `verb'` / `verb,'` / `verb,-` mode shorthands, unary `<- src` file slurp, `--` end-of-options & whitespace-preceded `//` Shell comments, Speakable `na`/`ket`/`kel`/`zathe`/`theythe`/`dithe`/`aby <k>`/slot-aware `oneself`/`num <digits>`/initial-capital proper nouns/NATO `spelled ...` literals, VSO/BASIC/shell surface aliases, and `goto` CFG lowering), Value/CoW `class` OOP (with explicit `pure`/infallible `prop` blocks & `private set` / `private(set)`), `.d.ts` shape operators, `pub pattern` active patterns, compile-time-proven `requires`/`ensures`/`invariant`/`decreases` formal verifier (requiring `halts` on transparently unfolded predicates and distinguishing counterexamples from inconclusive proofs) + zero-assumption opt-out `unverified requires` / `unverified ensures` / `unverified invariant` / `unverified decreases` `test`-time instrumentation, `packed struct` bit codecs, `grammar` / `rx`, `sel { ... }` Dc tree selectors & CoW zippers, virtual/intensional Datalog `derive` / `query` / 4-valued `Truth` `reason` (with explicit `$stmt = (...)` joins, `GraphView` overlays, and distributed/cluster pre-indexing vs. on-demand evaluation) & in-graph storage/index/migration engine over minimal host ordered-KV capabilities, dependent-`const` `validate { ... }`, COBOL `pic` / `.formatPic` / `report` + `std/money` `scaleAmount`, `std/table` (ordered-tuple `SortedBy/<Row, (...)>`, `Table/<Row>`, & `sheet { ... }`), `std/math/sym` (`sym { ... }` & `rules { ... }`), `std/chart` & `std/draw`, `std/float`, Dc-native GUI terminal + `inspectDcs`/`bat`, and out-of-band graph debug symbol metadata.
- Execute validation Experiments `A`–`L` in `src/formats/stagel/docs/em3.md` Section 10.6 (including multi-speaker acoustic dictation Experiment `J` prior to freezing English `Speakable` keywords and independent natural-language corpus Experiment `K`).

## Deferred Extensions

- Direct Rust -> EM3 translation in EM3 (specifically valuable for translating `unsafe` Rust and inline assembly into deterministic, guaranteed-replayable EM3 state transitions -> StageR -> safe Rust / WASM).
- Opt-in specialized `@EM3Syntax(...)` profiles/extensions lowering into ordinary explicit EM3 Core (such as Lisp/Scheme fluid dynamic bindings & condition/restart handlers, or explicit aspect-oriented decorators/interceptors), keeping the `Flexible` profile low on non-local magic.

- How to reference enclosing scope or function, versus parent class? super (scope) and parent (class)? Relevant for tests - e.g. enterprise.em3 yields in outer-level function. Test by super()?

A potential contradiction between syntax profiles and semantic round-tripping

This may be the most important compiler-design issue.

The specification says all of the following:

    The semantic Token Dc representation is shared across profiles.
    Every valid Strict file is valid Flexible with identical semantics.
    Flexible implicitly emits matching expression statements.
    Strict requires explicit yield.
    The semantic round-trip gate precedes semantic validation.
    Determining which Flexible statements emit depends on their types.

Consider:
em3

fn render(): out s {
    prepare();
    "Hello";
}

In Flexible, the semantic meaning of the first statement depends on whether prepare() returns void, s, or another type.

Likewise:
em3

$gauge.bump(5);

requires method resolution before the compiler knows whether this is an ordinary call or an implicit mutable borrow.

And:
Text

did leave Ronald.

requires lexical binding resolution before the compiler knows whether Ronald is a variable or an undetermined proper name.

Consequently, not every surface alias can be normalized into the same semantic tree purely syntactically.

I'd explicitly distinguish three representations:
Representation	Contains
Surface Token Dcs	Original spelling, syntactic choices, profile, formatting
Resolved semantic Token Dcs	Binding identities, resolved calls, explicit emissions, borrows, type-directed constructs
Lowered execution representation	Ownership elaboration, proof elimination, StageR operations

The first round-trip can verify syntactic preservation. A subsequent resolved-semantic comparison can verify profile-independent meaning after elaboration.

This doesn't require abandoning your Dc-first architecture at all. It just avoids asking the parser to establish properties that require a typechecker.
A particularly important collaboration case

Suppose Alice writes a Flexible routine containing:
em3

preparePage();

where preparePage returns void.

Bob views it in Strict, then changes preparePage to return s.

Does Alice's existing statement:

    Begin emitting automatically?
    Become a compile-time error?
    Remain an explicit discard in the semantic document?

For text-source Flexible programs, the first answer follows naturally from the current specification. For persistent semantic documents, I'd strongly prefer the third, or at least a diagnostic requiring confirmation.

Otherwise, a dependency update can silently change the output of an unchanged semantic document.
5. Ownership and memory: much improved, but a few holes remain
5.1 The generic ownership hierarchy is elegant

I particularly like your interpretation:
em3

fn identity/<T: Linear>(T $x): T {
    return $x;
}

accepts any ownership tier, because it respects the strongest consumption obligation.

That's a much more useful model than requiring a generic argument to belong to exactly one category.

I'd retain it.
5.2 &mut uniqueness needs to survive indirect sharing

The three-step copy ladder is a very good improvement.

However, consider:
em3

fn snapshot(u32[] &xs): u32[] {
    return &xs.copy();
}

fn modify(u32[] &mut xs): void {
    const $before = snapshot(&xs);
    &mut xs[0]? = 42;
}

Ignoring the missing throws annotation for illustration, the important issue is that snapshot receives a perfectly ordinary read-only borrow.

But it creates a new alias of a buffer whose exclusive mutable borrow is still active.

The direct prohibition on:
em3

&xs.copy()

inside modify is insufficient if a helper can perform the same operation indirectly.

This also applies to:

    Returning slices.
    Returning a containing aggregate.
    Capturing a shared snapshot in a closure.
    Passing through generic helpers.
    Constructing a Selection that shares the root backing.

There are several possible resolutions:

    Track whether read-only borrows originate from exclusive mutable borrows.
    Make sharing through such a borrow perform physical detachment.
    Re-establish uniqueness at every write, rejecting potentially allocating writes in noalloc.
    Give helper routines a statically checked non-sharing contract.

I think the third is probably the simplest general semantic model, with the compiler optimizing away unnecessary uniqueness checks.

The distinction is important: exclusive access to a logical variable is a language property; a physical refcount of one is a runtime optimization invariant.

Trying to make the latter hold throughout every possible read-only helper call may complicate the borrow checker considerably.
5.3 Moving individual fields needs specification

The updated streaming fixture contains:
em3

const (Reader/<s>, MockReaderHandle) $trackedValid = ...;

const StreamRunOutcome $okRun = runAtomicStreamingReport(
    $trackedValid[0],
    ...
)?;

assertEq($trackedValid[1].closedCleanly(), true);

This is a perfectly reasonable thing to write, but requires partial moves.

The tuple is Affine because its first element is Affine. Moving element zero cannot invalidate element one if this example is to work.

What about:
em3

struct Resources {
    Reader/<s> $input;
    Writer/<s> $output;
}

After moving $resources.input:

    Can I still borrow $resources.output?
    Can I reinitialize $resources.input?
    Can I pass the entire structure anywhere?
    What if Resources itself implements Drop?
    Can different control-flow paths move different fields?

I'd settle this before implementing ownership validation. Partial moves interact with destructuring, Drop, Linear obligations and errdefer in nontrivial ways.

A conservative first version could permit partial moves only from statically identified fields of aggregates without custom Drop.
5.4 errdefer needs a precise guard model

Your revised runLinearTxStep is much better.

However, what happens here?
em3

errdefer {
    rollbackTx($tx);
    releaseReservation($reservation);
}

If $tx is subsequently consumed but $reservation is still live, does the entire errdefer become disarmed?

Similarly:
em3

errdefer {
    logFailure();
    rollbackTx($tx);
}

Should successful consumption of $tx suppress logFailure() on a later error?

I'd recommend distinguishing general error-exit actions from resource-guarded cleanup, perhaps through an explicit guarded form or a rule requiring each automatically disarmed cleanup block to govern exactly one ownership obligation.
5.5 noalloc conststack halts still isn't a real-time guarantee

Adding conststack was exactly right.

But:
em3

fn audioStep(...): void noalloc conststack halts

can still:

    Execute a billion iterations.
    Perform an expensive structural equality comparison.
    Traverse a large tree iteratively.
    Release a large reference-counted structure.
    Call sleep.
    Wait for pinned graph data.

In particular, destruction cost is easy to overlook in a reference-counted language.

Dropping the last reference to a million-element Cons chain must not secretly consume a million stack frames inside a conststack routine.

I'm not suggesting you immediately add another general-purpose language modifier. But for audio, I'd define a separate real-time-safe subset or certification policy that also accounts for:

    Maximum work.
    Blocking and suspension.
    Destruction and reclamation.
    Page availability.
    Argument preparation.

The current guarantees are valuable building blocks, not sufficient conditions for avoiding audio underruns.

Arithmetic and proofs
6.1 Exact integer division is an excellent choice

I like this considerably more than silently truncating:
em3

6_u32 /! 2     // 3
1_u32 /? 2     // error
tdiv(1_u32, 2)? // 0

Especially in a language intended for finance, mathematics, business logic and scientific work.

The Euclidean/truncating distinction is now also very clear.

My one criticism is the error category.
em3

1_u32 /? 2

returning error:overflow is semantically odd. The result is not too large; it's non-integral.

I understand this is inherited from StageR's closed error representation, but I'd consider an EM3-level arithmetic error distinction such as:
em3

enum ArithmeticError {
    Overflow,
    DivisionByZero,
    Inexact,
    InvalidDomain
}

Even if the lower-level representation remains unchanged, users should receive diagnostics that distinguish these cases.

+! over generic types needs more than Ord

A particularly interesting example is:
em3

fn clampVal/<T: Ord>(
    T $x,
    T $lo,
    T $hi
): T noalloc conststack halts
    requires { $lo <= $hi }
    ensures ($ret) { $ret >= $lo && $ret <= $hi }

For this to be definition-checked, Ord must guarantee more than the existence of comparison operators.

It needs, at minimum:

    Totality.
    Transitivity.
    Consistency between comparisons.
    Termination.
    No allocation, if that guarantee is to hold for arbitrary T.
    Constant stack, likewise.

What happens when someone implements Ord for a recursively structured value requiring recursive comparison?

There are really two categories of interface obligations:

    Operational contracts: method types, effects, termination and resource guarantees.
    Algebraic laws: transitivity, reflexivity, antisymmetry, etc.

If the proof checker assumes algebraic laws without verifying them, user-defined implementations can invalidate otherwise sound proofs.

I'd explicitly specify whether built-in Ord is sealed, compiler-derived, law-verified, or split into weaker and stronger interfaces.

This matters more in EM3 than in most languages because a false law can ultimately justify eliminating a bounds check or emitting an otherwise faulting instruction.
6.3 The proof fragment is better specified, but the trusted boundary matters

The independent differential reference evaluator is an excellent addition.

I would also make the provenance of Tier-2-verified output explicit.

The design now allows f1681 to accept certain operations that ordinary StageR code cannot express safely. That means there must be a robust distinction between:

    Ordinary StageR Token Dcs.
    Compiler-originated, verified intermediate operations.

Since arbitrary Token Dcs are themselves documents and can be constructed programmatically, this distinction cannot just be an assertion inside the input document that it has been verified.

It should be established by the trusted compilation pipeline or independently checked proof evidence.

This is worth designing early rather than retrofitting.
6.4 A remaining subtlety with seq indexing

The new compound-operator definition largely resolves my previous criticism.

However, there is still an inconsistency in the spoken correspondence.

The general mapping says:
Text

getku -> []?

But the fallible-sequence table says:
Text

$seq[$i]?   -> option/<T>
$seq[$i]??  -> T             (getku)

Which means getku does not always correspond to []?.

I would prefer literal structural correspondence:
Symbolic	Spoken
$seq[$i]	get var seq var i par
$seq[$i]?	getku var seq var i par
$seq[$i]??	ku getku var seq var i par
$seq[$i]!	getsu var seq var i par
$seq[$i]!?	ku getsu var seq var i par

That seems more consistent with the rest of the language.

There's also an interesting unresolved question about bounds proofs on fallible sequences.

Suppose a sequence fails during generation of element two. What does a proof that element ten exists actually establish?

Presumably something like:

    If generation reaches this index without an error, the sequence cannot terminate normally before producing the requested element.

That's a useful conditional guarantee, but different from proving the element exists unconditionally. I'd state it explicitly.

 Pronouns can currently escape hypothetical worlds

This is a deeper semantic issue.

Consider:
Text

want noun Alice act own oneself na dog par.
is za brown.

The backward scan appears to resolve za to the dog.

But does the second sentence mean:

    The hypothetical dog Alice wants is brown?
    Alice wants a brown dog?
    There is an actual brown dog?
    The discourse is invalid because the dog was introduced only in an unrealized goal?

Likewise:
Text

not did see noun Alice na dog.
is za brown.

The dog is grammatically available, but its existence hasn't been established.

And:
Text

see every person na dog.
is za brown.

Which dog? The first sentence permits a different dog per person.

This is where I'd separate:

    Syntactic antecedent identification.
    Semantic accessibility of the introduced referent.
    Entailment of that referent's existence.

These can be separate checks. A discourse reference may have an identifiable antecedent while remaining inaccessible as an ordinary asserted entity in reason.

This is one of the more important remaining problems for the natural-language side.
7.4 Four-valued truth needs an inference policy

I strongly support:
em3

enum Truth {
    Supported,
    Refuted,
    Unknown,
    Conflicting
}

But the enum alone doesn't determine how reasoning works.

For example:
Text

did open noun Bob the door.
not did open noun Bob the door.

imply hyp did open noun Bob the door par
      hyp did sound the alarm par.

What is the answer to:
Text

quest did sound the alarm.

Possible answers include Supported, Unknown, and Conflicting, depending on how rules consume conflicting evidence.

My recommendation would be to model truth internally as two independent evidence bits:
Truth	Positive evidence	Negative evidence
Unknown	0	0
Supported	1	0
Refuted	0	1
Conflicting	1	1

Then specify separately:

    How explicit negation transforms evidence.
    Whether conflicting premises fire rules.
    Whether contradiction propagates.
    Whether contraposition is permitted.
    Whether explicit negation differs from Datalog negation-as-failure.

I'd also distinguish:
em3

$answer.hasSupport()

from:
em3

$answer.isUncontested()

because .isSupported() is ambiguous for Conflicting.

For business workflows especially, those are very different questions.

7.5 An important unresolved proper-name issue in reason

You've correctly specified that two people called Ronald are not automatically the same entity.

But this creates a practical question:
em3

reason {
    did open noun Bob the door.
    const Truth $answer = quest did open noun Bob the door par;
}

Is $answer necessarily Supported?

If both occurrences of noun Bob introduce independent undetermined proper-name descriptions, how do they unify?

Is the question asking:

    Whether someone named Bob opened the door?
    Whether a particular contextually salient Bob did?
    Whether the Bob introduced in the first sentence did?

A structural match between the two proper-name descriptions can establish the first interpretation without asserting that all Bobs are identical.

I'd define that distinction precisely, including how repeated definite descriptions such as the door behave.

- there is an unresolved interpretation for assignments:
em3

let $x = 5_u32;
add($x, that)

Does that represent the value of the binding at the moment it was established, or another read of $x when evaluated?

The distinction becomes relevant when an earlier argument of the next statement mutates the binding.

The current wording suggests a read of the binding after assignment, whereas expression statements use a captured temporary.

I'd standardize on one interpretation where practical, or state this distinction explicitly.

One likely spoken-fixture inconsistency

In speakable.em3:
Text

errdefer do
    callon var w abort par stop
end

and:
Text

call swapentryfirsttwo mutfield mut sample counts stop

appear to use different closing conventions for otherwise outermost calls.

Likewise, the natural-language specification illustrates active invocation with:
Text

call logout par.

while the outermost statement rule generally says that stop or . closes the outermost call.

Is an explicit par permitted redundantly on an outermost call? If so, specify it. If not, some examples appear to need adjustment.

streaming_resilience.em3 still has a record-length bug

This code:
em3

const s $combined = $carry . $chunk;
const (s[], s) $split = splitCompleteLines($combined);
const s[] $completeLines = $split[0];
$carry = $split[1];

if (byteLen(&carry) > 65536) {
    ...
}

checks only the unfinished suffix.

Suppose:

    The first chunk contains 60 KiB of one record.
    The second chunk contains another 20 KiB of that record followed by a newline.

The now-complete 80 KiB record goes into $completeLines. $carry may be empty, so the record-length check never fires.

There is also an ordering issue: the carry error is checked before previously completed lines in the same chunk are yielded. Depending on the reader's chunk semantics, this can cause a later error to become visible before an earlier requested element.

I'd use the newly specified:
em3

(&mut r).readRecord(..., maxRecordLen: 65536)?

for this fixture, and separately test the low-level chunk splitter implementation.

The line-number calculation on an oversized carry should also take preceding complete lines into account.

9.3 Telemetry is improved, but clarify what is counted

The revised telemetry correctly sees both active and filtered records.

However, linesRead currently excludes:

    Blank lines.
    The malformed line that triggered recovery.

That's a perfectly defensible definition, but I'd call it recordsParsed or explicitly distinguish physical lines read from valid records parsed.

I'd add a mixed-input example with inactive rows, excluded regions, blank lines, and a malformed final row. The current successful fixture still processes 25,000 identical retained rows.
9.4 The early-drop tests should observe more than output length

The new MockReaderHandle is a substantial improvement.

For .take(0), though:
em3

assertEq(len(&zeroRows), 0);

doesn't independently demonstrate zero body execution or zero chunk pulls.

I'd have the mock record:

    Number of read requests.
    Number of bytes fetched.
    Number of records decoded.
    Number and kind of close operations.

Similarly, the fixture describes quota suspension and resumption, but the supplied test body does not itself demonstrate the suspension boundary. That may be provided by the external harness, but I'd make its required observations explicit.

The same applies to atomic rollback: ideally the test should independently inspect the staged destination or transaction trace, not just the returned RecoveredFromError variant.
9.5 HostLock is no longer really a lock

Your optimistic implementation is much safer and more appropriate for this environment.

However, this:
em3

$sharedCounter.withLock(...)?;

suggests that a lock is held and that the callback executes exactly once.

Neither is necessarily true.

I'd consider names such as:
em3

SharedValue/<T>
VersionedCell/<T>
HostCell/<T>

with operations like:
em3

$counter.update(...)?;
$counter.transaction(...)?;

The callback retry semantics are important even for pure computations:

    It might run an expensive calculation repeatedly.
    It might consume substantial quota.
    It might return a different result on a retry because the input snapshot changed.

I'd explicitly specify that only the result of the successfully committed attempt is returned, and define how callback errors interact with concurrent revision changes.
9.6 sleep being pure is still questionable

I understand and accept the argument that:
em3

sleep(10);

doesn't expose time to the program.

But consider:
em3

fn delayedGreeting(): s {
    sleep(10);
    return "Hello";
}

Can the compiler:

    Constant-fold this?
    Memoize its result?
    Eliminate the sleep?
    Execute the sleep during compile-time evaluation?
    Evaluate it speculatively in parallel?
    Skip it under : out Seq early-stop fusion?

If yes, the user-visible pacing isn't reliable.

If no, sleep is observably different from an ordinary pure expression.

I'd separate deterministic result purity from scheduling behavior. It needn't necessarily require the clock capability, but a scheduling primitive deserves explicit optimization semantics.

This also matters for halts: a sleep completes under suitable host assumptions, but shouldn't be admissible in real-time computation or casually unfolded in proof evaluation.
10. Generic programming and language consistency
10.1 Automatic forwarding of halts, conststack, and noalloc

I like the ergonomics, but this needs a precise contract.

For example:
em3

fn apply/<T>(
    fn(T): T $op,
    T $value
): T {
    return $op($value);
}

If I pass a noalloc conststack halts function, apply should acquire those properties for that instantiation.

But what happens if the callback is passed through an intermediate binding?
em3

const fn(u32): u32 $f = myGuaranteedFunction;

Does this erase the guarantees?

I'd expect it to, unless the type explicitly retains them.

More importantly, since you promise generic definition checking, the compiler should distinguish:

    Generic correctness, established once at definition.
    Conditional resource guarantees, established from declared or inferred requirements.
    Concrete specialization optimizations.

Otherwise, users may encounter surprising differences between nearly identical higher-order calls.
10.2 Infinite generic specialization

Monomorphization requires a policy for expanding recursive type arguments.

For example, conceptually:
em3

fn recurse/<T>(T $value): void {
    recurse([$value]);
}

Each specialization requires another:
Text

T
T[]
T[][]
T[][][]
...

Even though every individual generic body is straightforward to typecheck, the compiler cannot finish monomorphizing it.

I'd explicitly reject unbounded polymorphic recursion or place a decidable restriction on recursive specialization cycles.

This is particularly relevant to a self-hosted compiler, where compilation itself must remain predictable and replayable.
10.3 Module-level const should probably require termination

The new distinction between module constants and script-body locals resolves a real issue in the showcase.

However, the criterion is currently:

    Pure.
    Infallible.
    References only module declarations/constants.

A pure, infallible function can still diverge indefinitely.
em3

const $x = neverFinishes();

Is this a valid module constant? Does importing it start evaluating it?

I'd require compile-time-evaluated module constants to be demonstrably terminating, and define whether initialization is eager, lazy, or dependency-driven.

I'd also address cycles between constant definitions.
11. Enterprise programming: excellent abstractions, but several fixture footguns

This is worth examining closely because example programs often become the de facto language tutorial.
11.1 The migration isn't actually approved

At the end of enterprise.em3:
em3

yield $plan.exceptionReport;
yield $plan.changePreview;

if (
    len(&plan.validationIssues) == 0
    && len(&plan.changeSet.conflicts) == 0
    && len(&plan.reviewQueue) == 0
) {
    applyChanges(...)?;
}

This automatically applies changes when the checks pass.

More importantly, because this is an atomic : out s routine, the caller may not even receive the preview until after the changes have been applied successfully.

That contradicts the stated Plan → Preview → Approve → Commit workflow.

I'd make approval a separate explicit operation, potentially represented by a typed value:
em3

ApprovedChangeSet/<ErpCustomerLedgerRow>

bound to the exact change set, revision and relevant policy versions.

This would be an excellent demonstration of the language's opaque types and graph-backed identity model.
11.2 Linkage and reconciliation use different identities

The migration matches customers by fuzzy evidence:
em3

CustomerEntityLink.scoreAll(&validRows, &erpRows)

but reconciles by:
em3

key: "id"

and updates via:
em3

Update::fromPatch(
    &inc.id,
    buildBalanceUpdatePatch(&inc)
)

Suppose a legacy customer has ID 123, the equivalent ERP customer has ID 456, and linkage confidently establishes that they are the same customer.

The current logic appears capable of:

    Reporting 123 as a new customer.
    Reporting 456 as missing.
    Preparing an insert for 123.
    Preparing an update using 123 rather than the confirmed ERP target.

I'd make the confirmed match itself carry both authoritative identities and require updates to target its right-hand entity explicitly.

This is an excellent example of where brand types could prevent real-world data corruption:
em3

brand LegacyCustomerNumber = pic"X(10)";
brand ErpCustomerNumber = pic"X(10)";

Even when two systems use the same apparent identifier format, their identity domains may differ.
11.3 Missing addresses can overwrite real addresses

The validation function currently contains:
em3

const s $normAddr = match (&raw.streetAddress) {
    Cell::Value($a) => normalizeAddress($a),
    else => ""
};

The patch subsequently does:
em3

address: Patch::Set(&incoming.address.copy()),

So a missing, blank or invalid source address can overwrite an existing address with an empty string.

This is exactly what your otherwise excellent Cell, FieldPresence and Patch distinctions are designed to prevent.

The validated representation needs to retain enough information to determine whether the original source actually authorized a change.

For example:
Incoming cell	Possible patch policy
Missing	Unchanged
Blank	Clear or Set(""), according to schema
Invalid	Validation issue
Value	Set(normalizedValue)

The same criticism applies, to a lesser extent, to converting invalid VAT cells to FieldPresence::Unknown and missing/invalid external statuses to ExternalValue::Unknown("").
11.4 Dynamic currency can lose its currency identity

In computeBitemporalInvoiceAdjustment:
em3

const Usd $usdSurcharge = $usdSurchargeMoney.amount.to/<Usd>()?;

This extracts the numeric amount and converts it to a nominal US-dollar type without visibly checking the currency ID.

The variable name $eurToUsdRate isn't a type guarantee.

Unless convertCurrency statically establishes the destination currency, a wrongly supplied exchange rate could cause an amount denominated in another currency to be branded as USD.

I'd prefer something like:
em3

const Usd $usdSurcharge = $usdSurchargeMoney.to/<Usd>()?;

where converting the whole Money value checks its currency identity as well as its numeric representation.

This is precisely the boundary at which dynamic currency information should become a static guarantee.
11.5 RoundingStage may currently be metadata rather than behavior

Consider:
em3

scaleAmount($amount, $rate, &policy)?

where the policy specifies PerInvoice.

A scalar function receiving only one amount cannot tell whether that amount represents a unit, line, group, or invoice.

For example, three five-cent items taxed at 10%, with half-even rounding:

    Per line: each 0.005 rounds to 0.00; total 0.00.
    Per invoice: 0.015 rounds to 0.02.

Passing PerInvoice to a scalar operation three times doesn't produce invoice-level rounding.

I'd specify whether RoundingStage is:

    A checked assertion about the calling context.
    Descriptive provenance supplied by the caller.
    An instruction interpreted by a higher-level financial aggregation API.

The third would be especially useful. The first two can also be valuable, but shouldn't be mistaken for automatically enforcing the business rule.
11.6 Report display masks need overflow semantics

For example:
em3

brand Usd = pic"S9(7)V99";

can represent 9,999,999.99, but several examples use:
em3

.formatPic("$$$,$$9.99CR")

which appears to provide fewer integral display positions.

Similarly, widened accumulators can exceed any fixed display mask.

What does .formatPic(...) do in that case?

    Return an error?
    Emit an explicit overflow indicator?
    Expand the field?
    Produce an interactive semantic value with an alternate presentation?

The specification prohibits silent computational truncation, which is excellent. I'd extend that commitment explicitly to presentation.

Also, the report specification should distinguish constant-scale from constant-space arithmetic. An arbitrary-precision accumulator can require logarithmically increasing storage as the number of rows rises.
12. Macro hygiene, quoted code and presentation independence
12.1 Deterministic hygiene needs expansion-instance scoping

The proposed binder identity is:
Text

(macro_identity_dc, lexical_binder_ordinal, deterministic_nesting_depth)

This produces identical identities for two expansions of the same macro at the same nesting depth.

That is desirable for content-addressed equality, but potentially problematic when the two expansions introduce bindings into the same enclosing lexical scope.

For example:
em3

declareTemporary(...);
declareTemporary(...);

If each macro produces an unscoped local declaration, do the generated bindings collide?

I would distinguish:

    A canonical binder identity local to the generated syntax fragment.
    Its resolved identity in the containing syntax tree.

An approach based on local binder slots or relative lexical references can preserve identical quoted data while keeping separately inserted occurrences distinct.

This matters especially because the language also supports unscoped blocks and general AST splicing.
12.2 code well-formedness and partial fragments

The specification now requires code to be syntactically valid rather than merely balanced. That's good.

But the macro API also wants to support splicing:

    Arguments.
    Statements.
    Potentially declarations.
    DSL fragments.
    Expressions.

These are not necessarily interchangeable.

For instance, a syntactically valid statement is not necessarily a valid expression operand.

I'd consider an internal syntactic-category model, perhaps eventually exposing types such as:
em3

code/<Expr>
code/<Stmt>
code/<Decl>

This needn't be mandatory for ordinary users. A general code value could still exist.

But it would allow the compiler to reject many invalid macro compositions at the definition site rather than only after expansion.
12.3 Formatting inside code conflicts with hard line limits

You correctly prohibit semantic rewriting inside observable quoted ASTs.

But a code literal can contain an expression or literal whose original syntax exceeds 79 columns.

If syntax itself is observable, some transformations normally performed by the formatter may no longer be semantics-preserving.

I'd establish an explicit precedence:

    Semantic preservation outranks canonical formatting and line-length enforcement.

This also applies to sufficiently deeply nested code, unusually long literal contents, and any profile-specific syntax that cannot be expressed identically in Strict.

The formatter should diagnose genuinely unformattable cases rather than changing data.
13. Smaller inconsistencies and specification details

These aren't all major design flaws, but I'd resolve them before treating the examples as normative conformance inputs.
input.em3: &mut read spelling
em3

const u32[] $beforeSwapSnap = (&mut inPlaceNums).clone();

The specification otherwise emphasizes reading through &x and using &mut x for mutating access.

This might be intentional to demonstrate cloning through an exclusive borrow, but I'd explicitly document whether a temporary &mut receiver can invoke read-only methods.
streaming_resilience.em3: cancellation effects

runBoundedPrefixAndCancelProbe declares:
em3

throws StreamParseError|error impure with fs, sync

but calls:
em3

$bgProbe.cancel();

The synchronization section broadly describes operations as throwing SyncError. Is cancellation an infallible consuming operation, a fallible operation, or a request that might race with completion?

The fixture implies the first. I'd make that normative.
streaming_resilience.em3: missing supporting declarations

Several helpers and types are referenced without definitions or explicit imports, including MockReaderHandle, ReportStreamer, splitCompleteLines, and the synthetic-reader helpers.

Likewise, enterprise.em3 relies on application-specific helpers such as balanceHistory and loadErpCustomers.

These are fine in illustrative pseudocode, but actual standalone conformance fixtures should specify their harness-provided environment or import everything needed explicitly.
em3-all.md: exact division and rem terminology

One early implementation-status sentence describes Euclidean % as equivalent to mod and rem, whereas the detailed arithmetic section correctly defines rem as truncating.

I'd remove that ambiguity in favor of the detailed definitions.
em3-all.md: getku correspondence

As discussed earlier, the fallible-sequence table and the universal correspondence table need to agree.
em3-all.md: signed remainder lowering

The -1 guard prevents StageL's MIN % -1 trap, but Euclidean modulus on negative dividends additionally requires correcting the truncating remainder.

The lowering rules should explicitly distinguish that correction from the handling needed for remsu.
em3-all.md: s normalization complexity

The new unconditional canonical encoding law is excellent:
Text

dcsFromS(sFromDcs(d)) == d
sFromDcs(dcsFromS(s)) == s

But completing an arbitrarily large previously unfinished binary frame across a concatenation seam could require substantial rescanning or rewriting.

I'd specify the complexity expectations of concat, particularly repeated .= operations on partial frames. A naïve implementation could become quadratic.
em3-all.md: shift overflow

You define an error when the shift count exceeds the word width.

What about:
em3

shl(128_u8, 1)

Does this return 0, or an overflow error because a significant bit is lost?

Either can be justified. The name and ku/su forms should make it unambiguous whether shifting means bit manipulation or checked multiplication by a power of two.
em3-all.md: fixed-width sequence endpoint proofs

The specification now correctly says that unbounded fixed-width progressions terminate at their representable boundary.

Consequently:
em3

const $xs = from 254_u8, 255_u8 ...;

cannot automatically justify:
em3

$xs[2]!

The proof section should qualify its use of unbounded recurrences as evidence of index existence.
em3-all.md: canonical identifier spelling

ASCII-only case folding combined with explicit shorthand rendering for non-ASCII Dcs is a good decision.

However, the CLI normalization rule strips hyphens while EM3 identifiers can contain arbitrary escaped Dcs, including hyphens. I'd reject exported CLI parameter sets whose names collide after CLI normalization.

- I'd explicitly specify that reified clauses do not themselves enter the NP antecedent stack, though, since your second interpretation is a reasonable question given that fact makes propositions usable in noun slots.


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
