# EM3 Specification (`f658` `.em3`)

**Note**: Unlike StageL 3 and StageR 3 which wrap (mandatory!) at **70** columns, EM3 style is to wrap at **79** (optional at the language level, but good style! should generally be enforced by autoformatting) columns.
**Note**: The EM3 parser should warn (or possibly later on, error) if it can’t roundtrip a source file perfectly.

**Implementation Status**: `In Progress` (Design Specification, Linter Rules, Showcase Fixture, & Phase 1 `std/formats/em3` StageR 3 Foundation)
- **Partially Implemented**:
  - Format registration (`FormatId::Em3` `f658` `.em3`, `@based_on(f641)` `DcTF` source encoding).
  - `elif` + `else` support down to StageL 3 and StageR 3 (`parser`, `dc_tokens` 70-column formatter, and inline test runner).
  - Source linter support in [`src/build_support/lint/stagel.rs`](../../../build_support/lint/stagel.rs) for unified EM3 comments (`:`, `//`, `/* ... */`, `#` docblock attachment) and `//!` inner file docblock validation.
  - Design showcase fixture ([`src/formats/stagel/fixtures/em3/input.em3`](../fixtures/em3/input.em3)).
  - Phase 1 Dc-first pure-StageR 3 compiler foundation in [`src/formats/dcdata/data-src/impls/std/formats/em3.sr3`](../../dcdata/data-src/impls/std/formats/em3.sr3) and [`src/formats/dcdata/data-src/impls/std/formats/em3/`](../../dcdata/data-src/impls/std/formats/em3):
    - Whitespace-aware DcTF lexer (`chars.sr3`, `token.sr3`, `lexer_lit.sr3`, `lexer_str.sr3`, `lexer_ops.sr3`, `lexer.sr3`) supporting `DcTF` (`f641`) byte streams (`lexEm3Bytes`, a superset of UTF-8 allowing literal Dcs in their native encoding directly in place of `@123@`), `@EM3Syntax(...)`, shebangs, `: ` / `//` / `/* ... */` / `#` comments, `//!` inner file docblock placement validation, case-insensitive ASCII identifiers/keywords, arbitrary `@shorthand@` (and native DcTF) Document Characters in identifiers, `$x` / `&x` / `&mut x` / `&!x` / `&!mut x` / `/x` sigils, module names, and file/path segments, `verb,` / `verb'` / `,,,`..`'''` shell-mode tokens, typed numeric literals (`17_u32`, `0xFF_u8`, `u32:17`), `'...'` / `dcs'...'` / `b"..."` / `dc'...'` / `dc:<shorthand>` literals, `"..."` / `dcs"..."` interpolation (`$var`, `{$expr}`, `$(expr)`), `?>...<?` templates (`{{expr}}`), and `@>...<?` raw Dc passthrough.
    - Stage A VSO Token-Dc parser (`dc_emit.sr3`, `parser_types.sr3`, `parser_ops.sr3`, `parser_expr.sr3`, `parser_decl.sr3`) normalizing `ns`, `use` (`as` aliases, comma/dot and StageR `::.` forms), `fn` and `v/` routines, inline `test ... in ... out ...` blocks, `throws` clauses, `struct`, `enum`, `brand`/`opaque`, parenthesized composite types (`(A|B)&C`, `A|(B&C)`, `(A|B)[]`, `l/(A|B)`), precedence-climbing infix expressions (including `+?`/`-?`/`*?`/`/?`/`%?` and `~'`/`&'`/`^'`/`|'`), tight `.` UFCS calls and `.to/<T>()` conversions, postfix `?`, `if`/`elif`/`else`, `while`, `foreach`, Speakable `Let var ...` / `var ...`, string/template interpolation, and `@>...<?` raw Dc passthrough into canonical Polish-prefix VSO Token Dcs (`Dc 2221`..`Dc 2222`).
    - Stage B StageR 3 Token-Dc lowering (`lower_env.sr3`, `lower_expr.sr3`, `lower_sr3.sr3`) stripping cosmetic surface hints (`Dc 252`, `Dc 254`), converting EM3 block comments (`Dc 249`..`Dc 251`) into StageR single-line comments (`Dc 246`/`Dc 247`..`Dc 248`), unwrapping single-expression non-binding braced blocks, and inferring concrete StageR 3 types for `Dc 275` (`*`) local/list/foreach placeholders.
- **Pending Work**:
  - **Tier 1 — EM3 Core (implemented in StageR 3 in `src/formats/dcdata/data-src/impls/std/formats/em3/`)**:
    - Whole-file routine header (`(params): Ret [throws E] [impure with ...] [noalloc]`) & top-level streaming output lowering, mandatory `@EM3Syntax(<Profile> <Version>)` validation on full `.em3` files across all six profiles (`Default`, `Strict`, `Literate`, `Shell`, `Template`, and reserved `Speakable`), zero-width `\<newline>` (`\n`, `\r`, `\r\n`, `U+0085` NEL) line-continuation elision outside single-line comments (`Dc 253 "Split source line here"` round-tripping) plus `\'` / `\\` / `\<newline>` in single-quoted strings, contextually typed unsuffixed integer literals, and multi-line `A | B` / `A & B` type wrapping in unambiguous type contexts (disallowing leading `|`).
    - Module-level fault-allowed `test [label] { ... }` blocks, generic `/<T: Bound>` declarations & monomorphization (including uninhabited-`enum` phantom type parameters on `brand`/`opaque`/`struct`), graph-backed Units of Measure (`unit` + `Num/<UnitExpr>`), `impl` blocks & bidirectional UFCS/member collision checking (`use ... as ...`), arrow closures & function types carrying `[throws E] [impure with ...] [noalloc]`, declaration-only `indirect` recursive `enum`s + optional `Box/<T>` + persistent `Cons/<T>`, `l/<Elem, IndexType>` strongly-typed sequence indexing + `NonEmpty/<T>` + `NonZero*` types, compile-time proof-checked `+!`/`-!`/`*!`/`/!`/`%!` & `$xs[$i]!` operations, must-consume `linear` types, owning non-copyable `Secret/<T>` + scoped `&` / `&mut` (per-level shallow CoW + full borrow-duration exclusivity) / `&!` / `&!mut` checking + `.copy()` / `.deepCopy()` + StageL/WASM refcount/reclamation support, `$~x` deferred background bindings, `impure with ...` capability checking (with pinned global-graph reads and pure `&` subprocesses treated as pure), `noalloc` static allocation checking, `try` / `catch` / `throw`, infallible scoped `Drop` & `defer` (with post-cleanup tail-call elaboration), strict exhaustive `match` (including sequence/slice patterns `[$first, $second, ...]`, with `if (let ...)` retired), `goto` / `label:` / `breakTo` / `continueTo` CFG lowering, shell bareword statement execution & `->` / `<-` redirections, first-class `code` quasi-quoting / hygienic `macro` expansion / pure `eval/<T>` & capability-bounded `evalWith`, `Range/<T>` (`..` / `..=`), memoized `seq/<T, E>` vs. bounded-memory `stream/<T, E>`, `parScope` / `spawn` / `join` / `Job/<T>` & `std/sync` (`HostLock.transaction` / `withLock` / `withLockPersistOnError` + `SyncError`), and canonical `Strict` `Dc -> .em3` round-trip formatting (plus extending `std/formats/stager/lint`).
  - **Tier 2 — Self-Hosted EM3 Compiler Passes & Domain/Stdlib Layers (implemented in EM3 Core)**:
    - Closed-world Value/CoW OOP `class` / `interface` / `extends` / `implements` lowering (with explicit `pure`/infallible `prop` blocks & `private set` / `private(set)`), structural `alias` / `.d.ts` literal-union & record-shape operators / `where` refinements, F# Active Patterns (`pub pattern ... for OpaqueType`), Ada/SPARK contracts (`requires`, `ensures`, `invariant`, `decreases` proven at compile time by default + opt-out `unchecked requires` / `unchecked ensures` / `unchecked invariant` / `unchecked decreases` checked in `test` runs), bit-level `packed struct` binary codecs, Raku-style `grammar` / `rx` compiler, `sel { ... }` Dc tree selectors & CoW zippers, virtual/intensional Datalog (`derive` / `query`) & in-graph storage/index/migration engine, COBOL `pic` / `.formatPic` & declarative `report` compiler, `std/table` (`Table/<Row>` & `sheet { ... }` DAG formulas), `std/math/sym` (`sym { ... }` & `rules { ... }` symbolic rewriting), `std/chart` & `std/draw` semantic Dc builders, deterministic software `std/float`, and out-of-band graph debug symbol metadata emission.
  - Propose and allocate (with explicit prior operator approval per Short Dc) any remaining EM3-specific Token Dcs in [`categories/em.csv`](../../dcdata/data-src/categories/em.csv) not already covered by StageR 3 / `.EM` / `.Semantic` Dcs or System-block `l<id>` entities.
  - Add cross-backend conformance tests (`EM3 -> StageR 3 -> StageL 3 -> WASM`, `StageR 3 -> Rust`, and `StageR 3 -> JS`).

---

## 1. Role in the Language Stack & Lowering Architecture

EM3 (`f658` `.em3`) is the full daily-use programming, scripting, UI-authoring, and semantic VSO language built atop [StageR 3 (`sr3.md`)](./sr3.md) and [StageL 3 (`sl3.md`)](./sl3.md):

0. **It's a Dc transformation format**, and should be round-trippable to Dcs and back (guaranteed same round-trip for a given graph pin, and generally should try to keep the round-trip stable, but that may not always be possible). In other words, any Dc document can be represented as an EM3 source file, and an EM3 source file can in principle be losslessly represented as a Dc document (again, may not be lossless across revisions of the implementation, as more features are implemented). (Note: There's not a requirement to losslessly roundtrip syntactically invalid EM3 source files into Dcs and back, or those using unimplemented features - it's the formatting and code style of valid EM3 documents that should stay stable.)
   - **Verbatim `@>...<?` raw Dc passthrough**: Whenever an input Dc document contains non-EM3 regions (e.g. `.ctbnodes` graph definitions `Dc 617 "Begin graph node definition"`..`Dc 618 "End graph node definition"`, `.WASM` `Dc 1927 "Begin WASM program"`..`Dc 1928 "End WASM program"`, raw `Dc 203 "Begin encapsulated binary data"`..`Dc 204 "End encapsulated binary data"` binary frames, or unrecognized/unimplemented/malformed Dcs), `Dc -> .em3` emits `@>...<?` using the **exact same inner Dcts + `{{expr}}` syntax and single `<?` closer** as `?>...<?` templates—continuing in `@>...<?` until the next clean syntactic boundary with **zero** injected type or wrapper Dcs (and omitting any module/routine wrapper when the file consists solely of `@>...<?`), so `.em3 -> Dc` reproduces the original Dc stream verbatim.
1. **Transpiled to Fault-Free StageR 3 & Four Distinct Safety Properties**:
   - Every production EM3 construct lowers deterministically to fault-free StageR 3 routines, monomorphized nominal `struct`/`enum` value types, and explicit `result`/`option` control flow. Resolved high-level semantic Dc constructs are preserved until target selection so native backends (Rust, JS) can emit idiomatic target constructs directly when semantics match, while always having a complete StageR 3 fallback path.
   - EM3 distinguishes four orthogonal properties rather than conflating them under "total":
     - **Fault-free** (mandatory for all production code outside `test` blocks): No language-level unrecoverable traps (`Dc 2454 "Fault trap"`).
     - **Fallible**: May return a typed error (`throws E` == `result/<T, E>`).
     - **Terminating**: Statically proven via a well-founded `decreases (...)` measure to complete given sufficient compute quota (general `while` / `loop` / recursion / infinite `seq`/`stream` values need not terminate unless `decreases` is specified).
     - **Verified**: Statically proven at compile time to satisfy declared `requires` / `ensures` / `invariant` / `decreases` specifications and any `+!` / `-!` / `*!` / `/!` / `%!` / `$xs[$i]!` proof obligations.
2. **Whole-File Routine & CLI Argument Mapping**:
   - An `.em3` file declares a routine named after the file (rather than only passive declarations), with a mandatory leading `@EM3Syntax(<Profile> <Version>)` header (after optional line-1 `#!...` shebang), optional `//!` inner file docblock, optional leading parameter list, return type, and optional `throws E`, `impure with ...`, `noalloc`, and `requires`/`ensures` clauses before `use` imports and body statements:
     ```text
     #!/usr/bin/env em3
     @EM3Syntax(Default 3.0)
     // License comment...
     //! Inner docblock describing the whole-file routine/module.

     (
         s $wholeFileParameter = "baz"
         s $fooBarParameter = "qux"
         ...s $multipleStrings = ["a", "b"]
     ): s throws Throwable|error impure with fs, sync, clock
     ```
   - Because EM3 identifiers are ASCII case-insensitive, CLI flags such as `--foo-bar-parameter=123` normalize by stripping `-` (`foobarparameter`) to match `$fooBarParameter` directly with zero ambiguity; boolean flags (`--upper`) pass `true`, and remaining positional arguments bind in order (feeding `...T $rest` slurpy parameters when declared).
3. **Pure Module Imports & Importable Whole-File Verbs (`use`)**:
   - **Named `pub` imports never run top-level statements**: `use path/to/mod: Foo, clampVal.` loads `pub` declarations purely at compile time with zero import-time side effects (never executing the target file's top-level routine body).
   - **Importing a whole-file routine as a verb**: `use templates/greeting.` binds the target file's whole-file routine as a callable verb (`greeting(...)`), still without running it at import time. A template or notebook file (`@EM3Syntax(Template 3.0)` or `@EM3Syntax(Literate 3.0)`) can thus render rich prose and live results when displayed/run directly while also exporting reusable `pub fn` helpers to callers.
4. **Two-Tier Self-Hosted Compiler Architecture (No Separate Intermediate Language)**:
   - Rather than maintaining a separate fourth permanent language between `f657` StageR 3 and `f658` EM3, EM3 self-hosts in two internal tiers:
     1. **Tier 1 (EM3 Core in StageR 3)**: Implements the lexer, parser, core static type/unit/borrow/purity/`noalloc`/`linear` validator, hygienic `macro` expander, and StageR 3 monomorphizer directly in StageR 3.
     2. **Tier 2 (Full EM3 & Domain Passes in EM3 Core)**: Implements higher-level lowering passes (`class` OOP & `prop`, `.d.ts` shape operators, `pub pattern` active patterns, `requires`/`ensures` static proof & `unchecked` test instrumentation, `packed struct` bit codecs, `grammar`/`rx`, `sel { ... }`, Datalog `derive`/`query`, `report`/`pic`) and rich domain DSLs (`std/table`, `std/math/sym`, `std/chart`, `std/draw`, `std/float`) in EM3 Core itself.
   - **Low-magic `Default` profile & future profile/translator extensibility**: The `Default` profile deliberately avoids implicit type conversions, unbounded implicit search, non-local dynamic/fluid variable scoping, Common Lisp condition restarts, and implicit aspect-oriented pointcut weaving. Future specialized profiles (e.g. a Scheme-oriented fluid/condition profile, opt-in AOP decorators, or a deterministic Rust-including-`unsafe`/inline-asm -> EM3 translator modeling raw memory/registers deterministically) can layer cleanly by lowering into ordinary explicit EM3 Core.
5. **Unified Dc `[string]` / `[document]` Model & Native Terminal Consequence**:
   - Because Dc makes no distinction between a character `[string]` and a structured/graphical `[document]`, streaming a file's contents (e.g. `cat`) in a future Dc-native GUI terminal naturally renders interactive widgets, tables, charts, and formatted regions inline (analogous to Mathematica notebooks). Inspecting raw unrendered Token Dcs or shorthands uses an explicit inert inspection verb (such as `bat` / `inspectDcs`).

---

## 2. Unified Lexical & Grammatical Disambiguation Rules

EM3 unifies C/PHP/Rust-style expressions, shell-style pipelines/calls, StageR 3 Polish-prefix VSO, and Speakable natural-language VSO inside a **single unambiguous grammar** without modal block wrappers:

### 2.1 DcTF File Encoding, `@EM3Syntax(...)` Profiles, `@shorthand@` Identifiers, & Case-Insensitivity
- **DcTF (`f641`) source file encoding**: `.em3` files are encoded in **DcTF (`f641`)**, so literal Document Characters in their native DcTF encoding can be used directly in `.em3` files in place of `@123@`. Because DcTF is a strict superset of UTF-8, ordinary UTF-8 files are valid DcTF and are the most typical form of `.em3` files.
- **Mandatory `@EM3Syntax(<Profile> <Version>)` file header & the six syntax profiles**:
  - **Parser enforcement**: Full `.em3` document compilation strictly requires `@EM3Syntax(<Profile> <Version>)` at the top of the file (on line 2 immediately after `#!/usr/bin/env em3`, or line 1 in shebang-free non-file streams; `.em3` files in the repository must start with `#!/usr/bin/env em3` on line 1, `@EM3Syntax(...)` on line 2, and `DEFAULT_AGPL_HEADER`). By contrast, inline `` `{ ... } `` quasi-quotes and runtime `eval/<T>` snippets default to `Default` without requiring a header.
  - **General multi-paradigm profile, three delimiter-equivalent modal profiles, and two restricted syntactic subsets**:
    1. **`@EM3Syntax(Default 3.0)`**: Full multi-paradigm code-first grammar (`/* ... */` block comments, `,,,`..`'''` shell blocks, `?>`..`<?` template blocks, plus StageR/Speakable/shell compatibility forms).
    2. **`@EM3Syntax(Strict 3.0)`**: Opinionated idiomatic **syntactic subset** of `Default 3.0` (used as the canonical target of `Dc -> .em3` autoformatting and the standard style for repository `std/*` `.em3` modules), enforcing **one canonical spelling per concept** to minimize cross-codebase reading load: `fn` (no `v/`), explicit `const` / `let` (no `dim` or bare `name = expr` declarations), `$` / `&` / `&mut` / `&!` / `&!mut` / `$~` sigils (no `/x` or `var x`), parenthesized calls in code mode (reserving bare prefix calls for `,,,`..`'''` shell blocks and trailing `f { ... }` `code` blocks), `;` statement terminators (no trailing `.`), `//` and `//!` comments (plus the opening `/* ... */` license header; no `:` or `#` comments), `bool` (no `b`), `T[]` for `u64`-indexed lists (`l/<Elem, IndexType>` when custom-indexed), `key: val` in map/record literals (keeping `=>` strictly for `match` arms and closures), `_u32` suffixes when explicit numeric typing is needed (no `u32:17`), and structured loops/`match` only (no `goto` or numeric `10:` labels). Every valid `Strict 3.0` file is a valid `Default 3.0` file with identical semantics.
    3. **`@EM3Syntax(Literate 3.0)`**: **100% lexically and semantically identical** to `@EM3Syntax(Default 3.0)/*` (starts at block-comment depth `1`, implicitly closing depth `1` at EOF). Writing `*/` closes the initial prose comment into ordinary `Default` code mode—where inline `/* ... */` comments nest and close normally—and writing `/*` re-enters inert prose until the next `*/` or EOF.
    4. **`@EM3Syntax(Shell 3.0)`**: **100% identical** to `@EM3Syntax(Default 3.0),,,` (starts in multi-line shell bareword mode, implicitly closing open shell mode at EOF; `'''` switches to code mode and `,,,` returns to shell mode). Like `Default`, whole-file execution remains **pure by default** unless an explicit file signature declares `impure with ...`.
    5. **`@EM3Syntax(Template 3.0)`**: **100% identical** to `@EM3Syntax(Default 3.0)?>` (starts in literal template output mode, implicitly closing open template mode at EOF; `<?` switches to code mode and `?>` returns to template output). Notebook-style displayed documents naturally use `Template` (or `Literate`), since `use` imports of `pub` declarations never run the file's top-level body.
    6. **`@EM3Syntax(Speakable 3.0)`**: Strict speakable **syntactic subset** of `Default 3.0` disallowing non-speakable symbolic tokens (reserved in the specification; implementation deferred).
- **Arbitrary Dcs via `@123@` shorthands in identifiers, module names, and file names**: Any Document Character can be written by Dc shorthand (`@123@`, `@l8589934593@`, `@u20@`, `@u2f@`, `@u2e@`, etc., plus `@@` for literal `@`) inside identifiers, `$`/`&`/`/` variable sigils, `ns` module names, `use` module path segments, and member names—allowing characters that would not be syntactically valid bare EM3 in that position (such as spaces, `/`, `.`, leading digits, or non-Unicode Dcs) to be used losslessly. Stage A preserves the exact unmangled `Dc` sequence inside `Dc 270 "Begin identifier"`..`Dc 271 "End identifier"` and `Dc 1963 "EM3 Module Path"` (`list` of `Dc 1962 "EM3 Module Name"`), while Stage B lowers non-StageR-3 characters deterministically for `f657` StageR 3 compatibility.
- **All keywords, built-in types, numeric suffixes, and user-defined identifiers are ASCII case-insensitive** (`Let` == `let`, `CONST U32 FIVE = 5_U32` == `const u32 five = 5_U32`, `Foo` == `foo`). String/character literal payloads and `@...@` Dcts shorthands remain case-preserving (`@l123@` is `Dc 308 "Next number is a long (global graph) Dc"`, whereas `@L123@` is `Dc 296 "Next number is a Dc-equivalent reference to a local node/document"`).
- This matches human speech (where capitalization is unpronounced in `@EM3Syntax(Speakable)` / inline spoken VSO) as well as StageL 3 / StageR 3, while original authored display casing is preserved on `Dc 574 "Programmatic identifier"` graph metadata.
- **Single-letter built-ins vs. generic type parameters**:
  - `l/`, `r/`, and `v/` are recognized strictly with a trailing `/`, leaving bare `K`, `V`, `R`, and `L` free as generic type parameters (`r/<K, V>`, `fn map/<T, R>(...)`).
  - Generic type parameters live in the type namespace, so `/<T>` never collides with or shadows verb calls such as `t { ... }`.
  - Shadowing standalone built-in types (`s`, `b`) with a generic type parameter is a compile-time error (use descriptive names like `Elem`, `Item`, or `Str`).

### 2.2 Noun Sigils vs. Bare Verbs, Types, and Shell Bareword Mode (`cmd,`, `,,,`..`'''`)
- **Strict mandatory noun sigils on every variable read**: Referencing any variable, `const`, or parameter **always** uses a noun sigil—even for `const`, `&`, and `&mut` bindings:
  - `$x`: value / copy-on-write reference (for `let` and `const` bindings)
  - `$~x`: deferred blocking-on-read value reference (for `let T $~res = expr &` backgrounded bindings, visually flagging that reading `$~x` blocks until the background job finishes)
  - `&x`: read-only access to a `&x` or `&mut x` scoped borrow (e.g. `&target.val`, `&n +? 1`)
  - `&mut x`: mutating assignment or mutable sub-place pass of a `&mut` borrow (`&mut target = ...`, `&mut obj.inner`)
  - `&!x` / `&!mut x`: scoped read-only / mutating secret borrow of an owning `Secret/<T>` value
  - `/x` or `TYPE/x`: StageR-style value reference
  - `var x` or `var TYPE var x`: Speakable noun sigil (`var` is exclusively a sigil word, never an alias for `let`)
- **Bare words are never implicit variables or implicit bareword strings**: Every unsigiled identifier (`formatGreeting`, `truncRem`, `ls`, `Foo`, `VBox`, `let`, `if`, `elif`) resolves statically as a verb/routine, type/constructor, or keyword:
  - `ls` or `readCaptured` invokes a 0-arg routine; `$ls` or `/ls` references that routine as a first-class function value without calling it.
  - Parenthesized calls (`formatGreeting("Some Name", false)`, `formatGreeting(name: "x", upper: false)`), prefix/shell calls (`formatGreeting $wholeFileParameter true`, `formatGreeting --name="x" --upper`), StageR VSO calls (`truncRem i32/a i32/b`), and Speakable VSO (`Let var i32 var a 0_i32.`) coexist without ambiguity.
- **Explicit shell bare-string mode (`cmd,`, `cmd'`, `->,`, and `,,,`..`'''` blocks)**:
  - General unquoted bareword strings are omitted so `v/s/foo ...; mkdir foo bar` is never ambiguous.
  - **Tightly attached single-statement mode flips (`verb,` and `verb'`, plus `->,`)**: Attaching `,` **immediately** after a command verb (`mkdir, subdir` or `mkdir,subdir`, with no space before `,`) or output redirection operator (`->, example.txt`) switches **that single command's arguments** (or redirect path) into shell bare-string mode up to the end of the line or the next unquoted shell operator (`;`, `|`, `&&`, `||`, `&`, `->`, `<-`), treating `.` as an ordinary filename character (`example.txt`). Conversely, inside shell mode, attaching `'` **immediately** after a verb (`echo' ($a +? 1_u32)`, with no space before `'`) flips that single statement's arguments back into code mode—keeping spaced `echo 'hello'` unambiguous as a single-quoted raw string argument.
  - **Multi-line shell bareword blocks (`,,,`..`'''`)**: `,,,` switches from code mode into multi-line shell bareword mode and `'''` switches back to code mode—flipping symmetrically in a `@EM3Syntax(Shell)` profile where files/terminals start in shell mode and `'''` opens a code block, mirroring `?>`..`<?` for templates. By maximal munch, `'''` (three quotes) is always the shell-block delimiter while `''` (two quotes) is the empty single-quoted string literal (write `"'"` or `'\''` for a 1-character single-quote string). Inside shell mode: (1) an unescaped newline always terminates a statement (escape with `\<newline>` to elide the line break), (2) bareword argument parsing applies without `,` after verbs, (3) `"$(...)"` command substitutions inherit the enclosing shell/code mode, and (4) fallible (`result`-returning) shell commands auto-propagate errors via `?` (`set -e` in static types) unless explicitly caught or handled, while all other EM3 language features (`let`/`const`, `wait`, comments, `&`/`|`) work identically.

### 2.3 Whitespace-Delimited Binary Operators vs. Tight Tokens
Requiring whitespace around binary symbolic operators separates expression operators from tight type, generic, sigil, member, range, and terminator tokens at the lexer level:

| Spelling | Spacing | Meaning |
| :--- | :--- | :--- |
| `"a" . "b"` | Spaced ` . ` | String concatenation (`(s, s) -> s` / `(dcs, dcs) -> dcs`) |
| `$obj.field`, `$obj.method()`, `$x.freeFn(...)`, `Type::item` | Tight `.`, `::` (+ ident) | Member/method access, Uniform Function Call Syntax (UFCS, `.` followed immediately by `[A-Za-z_]` + `(...)`), and static/associated item access (`a->b` member syntax is retired so `->` is exclusively redirection / `Node` creation) |
| `$x.to()`, `$x.to()?`, `$x.to/<T>()` | Tight UFCS `.to` | Explicit type conversion (`Dc 2562 "Convert value"`): infers target type from context (`.to()` infallible widening; `"EAST".to()?` fallible conversion + `?`) or takes explicit `/<T>` |
| `?>...<?`, `@>...<?` | Delimited blocks (single `<?` closer) | Literal template output (`?>...<?`, quoted `s` stream) vs. verbatim raw Dc passthrough (`@>...<?`, unquoted Dcs with identical Dcts/`{{expr}}` inner syntax) |
| `expr.` | Trailing `.` | Sentence / statement terminator (followed by whitespace, newline, comment, `}`, `)`, `]`, or EOF; equivalent to `;`) |
| `0..10`, `0..=10`, `0..` | Tight (or spaced) `..`, `..=` | Half-open (`[start, end)`), inclusive (`[start, end]`), and unbounded `Range/<T>` constructors |
| `from seeds, step ... [end]` | Spaced `...`, `...^` | Lazy Raku-style `seq/<T>` sequence generator (unbounded trailing `...`, inclusive `... $end`, exclusive `...^ $end`, or stop predicate) |
| `$in =~ $pat`, `$in !~ $pat` | Spaced `=~`, `!~` | Typed pattern / grammar matching (without loose `~~` smartmatch coercions) |
| `Foo\|Bar`, `Foo&Bar` | Tight in `Foo\|Bar $x`; spaces/newlines allowed in type-only contexts | Alternative type (`Dc 516 "Type intersection"` — either `Foo` or `Bar`) and conjoined-constraint type (`Dc 300 "Type union"` — satisfies both `Foo` and `Bar`); leading `\|` is disallowed |
| `Box/<T>`, `fn/<T, U>(...)` | Tight `/<...>` | Generic type parameters and turbofish-free explicit generic arguments (never collides with spaced `<` / `>`) |
| `a \| b` | Spaced ` \| ` | Stream pipe (feeds `a`'s return value into `b`) |
| `a && b`, `a \|\| b` | Spaced | Short-circuit boolean AND / OR (`b`/`bool` operands **only**) |
| `a \|' b`, `a ^' b`, `a &' b`, `~' a` | `'`-suffixed | Bitwise OR (`bitOr`), XOR (`bitXor`), AND (`bitAnd`), and unary NOT (`bitNot`) |
| `a ^ b` | Spaced ` ^ ` | Exponentiation |
| `a + b`, `a - b`, `a * b`, `a / b`, `a % b` | Spaced | Arithmetic (`int` `+`/`-`/`*` -> `int`; fixed-width -> `result/T`) |
| `a +? b`, `a -? b`, `a *? b`, `a /? b`, `a %? b` | Spaced, `?`-suffixed | Checked arithmetic unwrapping `ok` and propagating `err` (`Dc 2459 "Propagate error or absence operator"`) |
| `a +! b`, `a -! b`, `a *! b`, `a /! b`, `a %! b`, `$xs[$i]!` | Spaced op / postfix `!` | **Compile-time proof-checked** arithmetic & indexing: unwraps `T` **only** when statically provable from constants, branch guards, or `requires`/`invariant` (compile-time error if unproven; **never** a runtime trap) |
| `-$x`, `!$cond` | Tight prefix | Unary negation (`neg`), boolean NOT (`not`) |
| `a < b`, `a > b`, `a <= b`, `a >= b`, `a == b`, `a != b` | Spaced | Relational and equality comparisons |
| `` `{ ... } ``, `~$x`, `~...$xs` | Tight `` `{ ``, `~`, `~...` | Homoiconic `code` literal (Lisp backquote), typed unquote, and `l/code` splice |
| `cmd <- src`, `val -> dst` | Spaced ` <- `, ` -> ` | Input and output file/node redirection (`->, path` for bareword path) |
| `val ->` | Trailing spaced ` ->` | Anonymous graph `Node` creation (before `.`, `;`, `}`, or `\n`) |
| `stmt &`, `(expr &)` | Trailing spaced ` &` | Statement-level background job returning `Job/<T>` (`let s $~res = cmd &` parses as `(let s $~res = cmd) &`, requiring the `$~` deferred sigil at declaration and read sites; parenthesize `(expr &)` to bind the `Job/<T>` handle itself) |

### 2.4 Statement Terminators, Zero-Width `\<newline>` Elision, Delimiter Newlines, & Comments
- **Zero-width `\<newline>` physical line continuation (`Dc 253 "Split source line here"`)**:
  - Outside single-line comments, an unescaped `\` immediately followed by a physical newline (`\n` `U+000A`, `\r\n`, `\r` `U+000D`, or `U+0085` NEL) is **completely ignored in parsing as zero characters** (not converted into horizontal whitespace)—allowing any unbreakable >79-column token, URL, string (`"a\<newline>b"` == `"ab"`, `'a\<newline>b'` == `'ab'`), identifier, tight type (`Foo|\<newline>Bar` == `Foo|Bar`), or spaced call (`cmd \<newline>    $arg`) to split across physical lines to satisfy 79-column formatting conventions while round-tripping physical line splits via `Dc 253 "Split source line here"`.
  - **Two deliberate exclusions**: (1) `\\` before a newline escapes the backslash itself (`\\` -> literal `\`, leaving the newline unescaped), and (2) single-line comments (`:`, `//`, `//!`, `#`, `#!`) **never** elide a trailing `\<newline>`, so a comment ending in `\` (such as `// C:\`) can never swallow the following line of code.
- **Statement boundaries**: `.`, `;`, or an unescaped newline (once all open `(`, `[`, `{` delimiters and pending prefix/infix operand arities are satisfied) terminates a statement. As in StageL/StageR, `.` and `;` do **not** suppress a block's final value.
- **Newlines inside `(...)` and `[...]`**: Inside parameter lists, call argument lists, list literals, and map literals, a newline after a complete item is equivalent to `,` (because binary `-` requires spaces `$a - $b` while unary negation is tight `-$b`, `f(\n $a \n -$b \n)` is unambiguously two arguments).
- **Unified equivalent comments & docblock attachment**:
  - Line 1 `#!/usr/bin/env em3` shebang is ignored.
  - All four comment syntaxes—`: ...` (start-of-line colon + whitespace/EOL), `// ...` (excluding `//!`), `# ...` (excluding line-1 `#!`), and nestable `/* ... */`—are **semantically equivalent**.
  - Whenever one or more non-empty comment lines in **any** of those four syntaxes occur contiguously on the line(s) immediately preceding a declaration (with no blank line in between, ignoring `: @dc` / `// @dc` / `# @dc` directive lines), they attach to that declaration as its `Dc 573 "Description"` docblock; when separated from the next declaration by a blank line, they are ordinary detached comments.
- **`//!` inner file docblock**:
  - `//! ...` attaches as the whole-file routine/module's docblock (`Dc 573 "Description"`).
  - `//!` is permitted **strictly** after `@EM3Syntax(...)`, with **only** normal comments (such as license headers) and blank lines allowed between `@EM3Syntax(...)` and `//!`. Placing `//!` before `@EM3Syntax(...)`, in a file without `@EM3Syntax(...)`, or after any other statement/declaration is a syntax error (enforced by `ctb-lint stagel`), and `//!` never attaches forward to a following item declaration.

---

## 3. Bindings, Mutability, Shadowing (`relet`), Destructuring (`from`), & Sigils

1. **Immutable bindings (`const` & bare `name = expr`)**:
   - `const [TYPE] [$]name = expr` or shorthand `name = expr` (unsigiled LHS without `let`/`dim`) declares an immutable constant in the current scope.
2. **Mutable bindings (`let` / `dim`) & strict mutation (`$name = expr`)**:
   - `let [TYPE] [$]name = expr` (or `dim`, or typed `TYPE $name = expr` / `TYPE/name = expr`) declares a mutable local variable (`$` is optional on the declaration LHS after `let`/`const`/`dim`, while every read and reassignment strictly requires a sigil). Uninitialized `let TYPE/name.` must be definitely assigned on all paths before any read.
   - `$name = expr` (or StageR `set /name expr`) **only** mutates an already-declared mutable variable while preserving its static type; assigning to an undeclared or `const` name is a compile-time error.
3. **Explicit shadowing (`relet` / `reconst`)**:
   - Accidental shadowing of an in-scope identifier with `let` or `const` is a compile-time error.
   - `relet` (mutable) and `reconst` (immutable) explicitly shadow an existing binding in scope and may bind a different static type.
4. **Multiple assignment / destructuring via `from` and `from?`**:
   - Statically sized sequences, tuples, and closed record shapes destructure infallibly with `from`:
     `let u32 $i, u32 $j from [5_u32, 6_u32].`
   - Dynamically sized `l/T` lists require checked `from?` (`let u32 $i, u32 $j from? $dynList.`), returning/propagating `error:outOfBounds` if the runtime length does not match.
5. **Scoped Second-Class Borrows (`&`, `&mut`, `&!`, `&!mut`) — Soundness Without `*` or `'a` Lifetimes**:
   - **Why EM3 needs neither `*` dereferencing nor `'a` lifetime annotations**:
     - Borrows (`&x`, `&mut x`, `&!x`, `&!mut x`) are **second-class scoped bindings**: they are permitted **only** on routine/closure parameters, stack-local bindings, and `foreach` iteration bindings.
     - Borrows can **never** be stored as fields inside `struct`, `class`, `enum`, `l/T`, or `r/<K, V>`, **never** captured by escaping heap closures, and **never** returned from a function (return modified values directly, which Value/CoW makes `O(1)` when unshared).
     - Because borrows strictly point up the active call stack, dangling references are impossible by construction and Rust-style `'a` lifetime parameters are never needed; because borrows cannot be nested (`&&x`) or stored inside containers, reading `&x` accesses the value directly without a `*x` dereference operator.
   - **Access & mutability contract (checked statically at both declaration and use sites)**:
     - `$x`: **Value / copy-on-write access**. `const` (`x = expr` or `const $x = expr`) is immutable; `let $x = expr` is mutable via `$x = newExpr`. Passing `$x` logically copies (`O(1)` CoW share until mutated); using `$x` on a `&` / `&!` binding is a compile-time error.
     - `&x`: **Read-only scoped borrow**. Non-copying read-only view usable on **both** `const` and `let` bindings (`fn inspect(Foo &f)` can borrow an immutable `const` without copying). Both `&x` and `&mut x` bindings are read using `&x` (e.g. `&target.val`, `&n +? 1_u64`). Mutating through `&x` is a compile-time error.
     - `&mut x`: **Mutating in-out scoped borrow ("here be dragons" marker) & `O(1)` CoW uniqueness**. Explicit at **both** the parameter/binding declaration (`fn scaleInPlace(Foo &mut target, u32 $factor)`) **and** the call, loop, or assignment site (`scaleInPlace(&mut myFoo, 2_u32)`, `foreach (&mut arr as $k => &mut v) { &mut v = ... }`). Taking `&mut` on a copy-on-write container ensures unique backing ownership (`refcount == 1`) at the borrow site before entering the callee, guaranteeing that in-place element and field writes (`&mut xs[$i] = $v`, `$outer.inner.val = 5_u32`, `addToFoo(&mut outer.inner, &extra)?`) execute in `O(1)` time with **zero** heap allocation inside the callee (making in-place `&mut` writes legal inside `noalloc` routines, while taking `&mut` of a `$`-aliased container inside a `noalloc` routine itself is rejected at compile time). Enforces a local call-site exclusivity check rejecting passing the same root variable twice when either argument is `&mut` (e.g., `swap(&mut a, &mut a)` or `f(&a, &mut a)`).
     - `&!x` and `&!mut x`: **Scoped secret borrows** (read-only vs. mutating). Reject `$x` and `.copy()`/`.deepCopy()` copies, reject heap-closure capture and graph-node persistence, and execute deterministic in-memory zeroization on **every** exit path from the declaring block (normal completion, `return`, `?` propagation, `break`/`breakTo`, and `goto`).
6. **Logical Copy (`.copy()`) vs. Physical CoW Detachment (`.deepCopy()`)**:
   - Because `$b = $a` already provides logical value isolation via copy-on-write (`O(1)` refcount share until mutated, with zero cyclic references), two explicit copy methods cover the remaining cases:
     - **`&x.copy()` (or `copy(&x)`)**: Materializes an owned logical CoW `$` value from a read-only `&x` borrow in `O(1)` time (rejected at compile time on `&!x` secrets, `Drop` resources, and `linear` types).
     - **`$x.deepCopy()` / `&x.deepCopy()` (or `deepCopy(...)`)**: Eagerly allocates fresh, right-sized backing storage recursively—detaching a small sub-slice or subtree from an oversized shared CoW backing buffer so the large buffer can be freed immediately (rejected inside `noalloc` routines).
7. **Deterministic Resource Cleanup (`Drop`, `defer`) & Must-Consume `linear` Types**:
   - **Scoped non-copyable `Drop`**: Resource types (such as file handles or lock guards) that `impl Drop` reuse the `&!` scoped non-copyability rules—they cannot be copied with `$x` or `.copy()`, stored in escaping closures, or returned out of their declaring scope, and deterministically execute `drop()` on every scope exit path (`return`, `?`, `break`/`breakTo`, `goto`).
   - **Must-consume `linear` types (`linear struct` / `linear opaque`)**: Catch protocol and typestate bugs that automatic `Drop` cannot (such as an open transaction `Tx` that **must** be explicitly committed or rolled back, or a response handle that must be completed). Like `Drop`, a `linear` value cannot be copied (`$tx` transfers unique ownership once; `&tx` and `&mut tx` borrow temporarily). Unlike `Drop`, letting a live `linear` binding go unconsumed on **any** control-flow exit path (normal block end, early `return`, `?` propagation, `break`, or `goto`, unless consumed via an explicit `defer { rollback($tx); }`) is a **compile-time error**; only routines in the defining module may destructure a `linear` type's fields to discharge the obligation.
   - **`defer { ... }`**: Schedules an arbitrary cleanup block to execute in reverse (LIFO) order on every exit path from the enclosing block, sharing the same deterministic scope-exit lowering as `&!` zeroization and `Drop`.

---

## 4. Types, Checked Generics (`/<T: Bound>`), Maps (`r/`), & Value/CoW OOP

### 4.1 Explicit Parameter Types & DWIM Type Aliases
- **Explicit parameter types everywhere**: Every `fn`, `v/`, class method, `__construct`, and `=>` arrow closure requires explicit types on **all** parameters (`__construct(u32 $val)`, `(u32 $x): Node => ...`), keeping typechecking modular and single-pass without whole-program Hindley-Milner unification. Local bindings infer their type from their initializer when unannotated.
- **Canonical DWIM aliases**: `b` and `bool` tokenize to `f1424` (`Boolean`); `l/T` and `T[]` tokenize to StageL immutable list (`Dc 2576 "StageL list type"`); `let` and `dim` tokenize to `Dc 2198 "Declare mutable binding"`; `17_u32` and `u32:17` produce identical typed integer literals.
- **Routine header rule for `v/`**: In any `v/...` declaration or type, the token immediately following `v/` is **always** the return type (`v/s/formatGreeting = ...`, `v/i32/remStep ...`, anonymous `v/void u32/x :: ...`, and function type `v/R[A, B]`), never an untyped function name.

### 4.2 Definition-Checked Monomorphized Generics (`/<T: Bound>`) & `impl` Blocks
- **Syntax & turbofish-free calls**: Generic `fn`, `v/`, `class`, `interface`, `struct`, `enum`, `brand`, and `type` items declare type parameters with tight `/<...>` (`class Box/<T>`, `fn maxVal/<T: Ord>(T $a, T $b): T`). Call sites deduce type arguments from value arguments (`maxVal(3_u32, 5_u32)`) or pass them explicitly without `::<>` turbofish (`maxVal/<u32>(3_u32, 5_u32)`), unambiguous because binary `<` / `>` requires spaces.
- **Checked bounds at definition time**: Generic bodies are typechecked **once** against their declared interface bounds (`/<T: Bound1&Bound2>`) when defined, so `pub` generic `: @dc` graph nodes never fail with C++-style template-body errors inside downstream callers.
- **Built-in operator bounds & orphan-safe `impl` blocks**:
  - StageR scalar and composite types automatically satisfy built-in operator/capability interfaces (`Eq`, `Ord`, `Numeric`, `Integer`, `Bitwise`, `Iterable/<E>`).
  - `impl Interface for Type { ... }` implements an interface for an existing `struct`, `enum`, `brand`, `type`, or `class`, subject to the **coherence (orphan) rule**: the module containing the `impl` block must declare either `Interface` or `Type`.
- **StageR 3 lowering & phantom type parameters**: Concrete generic instantiations are **monomorphized** at compile time into specialized StageR 3 `struct`s, `enum`s, nominal `Dc 2223 "Declare nominal brand or opaque type"` wrappers, and routines with zero boxing overhead. Unused ("phantom") generic type parameters on `brand`, `opaque`, and `struct` (such as `brand Id/<Entity> = u64;` distinguishing `Id/<User>` from `Id/<Node>` at zero runtime cost) are explicitly permitted.

### 4.2b First-Class Graph-Backed Units of Measure (`unit` & `Num/<UnitExpr>`)
Whereas `brand` models non-dimensional nominal identifiers (`UserId`, `Sku`, `NodeIdx`) where multiplying two IDs is meaningless, EM3 supports F#-style zero-cost dimensional algebra over any scalar numeric, `pic"..."`, or `std/float` type:
- **Graph-backed `unit` declarations**: `[pub] unit Meter;` or `[pub] unit Second = @f488@;` declares a dimensional base unit (either auto-assigned a `: @dc l<id>` System-block entity or bound to an existing graph unit Dc such as `f488 "Second"` / `f489 "Nanosecond"`), plus derived unit aliases (`unit Newton = Kilogram * Meter / Second^2;`).
- **Unambiguous `/<UnitExpr>` attachment on numeric types**: Because scalar numeric types (`u8`..`u128`, `int`, `rat`, `pic"..."`, `f16`..`f128`) take zero ordinary generic type parameters, attaching `/<UnitExpr>` (`f64/<Meter / Second^2>`, `pic"S9(7)V99"/<Usd>`, `u64/<Byte>`, with `*`, `/`, integer exponents `^`, and dimensionless `1`) is syntactically unambiguous.
- **Compile-time abelian-group checking & generic `/<unit U>` polymorphism**: Addition, subtraction, and comparisons require normalized unit equality (`Num/<U> +? Num/<U> -> result/<Num/<U>, error>`); multiplication and division combine/cancel unit exponents (`Num/<U1> *? Num/<U2> -> result/<Num/<U1 * U2>, error>`, `Num/<U> /? Num/<U> -> result/<Num, error>`); routines may abstract over dimensions via `/<unit L, unit T>` (`fn speed/<unit L, unit T>(f64/<L> $d, f64/<T> $t): f64/<L / T> throws error`). All unit annotations erase completely before StageR 3 codegen.

### 4.2c Recursive ADTs (`indirect`), Optional `Box/<T>`, Persistent `Cons/<T>`, Typed Indexing (`l/<Elem, Key>`), `NonEmpty/<T>`, Active Patterns (`pattern`), & `packed struct` Bit Layouts
1. **Declaration-only `indirect` recursive `enum`s & optional `Box/<T>`**:
   - Marking a recursive `enum` (or specific recursive variants) `indirect` (`indirect enum Expr { Lit(u32), Add(Expr, Expr) }`) inserts CoW reference-counted heap indirection on recursive variant payloads while keeping leaf variants (`Lit(u32)`) unboxed inline—requiring **zero** `Box(...)` wrapper noise at construction (`Add(Lit(1_u32), Lit(2_u32))`) or nested `match` destructuring (`Add(Lit($a), $b) => ...`) sites.
   - Accidental un-indirected value cycles in `struct`/`enum` remain compile-time errors. Explicit `Box/<T>` remains available for tuning non-recursive layouts (such as heap-boxing a large rare error payload). Inside `noalloc` routines, boxed variant/`Box` constructors are statically rejected while unboxed leaf variants and read-only `match` traversal remain permitted.
2. **Typed persistent `Cons/<T>` linked lists**:
   - `Cons/<T>` (`indirect enum Cons/<T> { Nil, Cell(T, Cons/<T>) }`, with `cons($head, $tail)` prepend helper) provides `O(1)` functional prepend and structural tail sharing without copying contiguous `l/T` buffers, while fixed-arity heterogeneous pairs use standard tuples `(A, B)`.
3. **Ada-style strongly-typed sequence indexing (`l/<Elem, IndexType>`) & `NonEmpty/<T>`**:
   - `l/<Elem, IndexType>` parameterizes an immutable list by a custom index domain (`brand`/`opaque` over an integer type, or a unit-only `enum`), turning cross-index mixups (such as indexing a `l/<Node, NodeIdx>` table with a `ByteOffset`) into compile-time errors without colliding with `.d.ts` `T["field"]` record field lookup, and erasing cleanly to `l/Elem` in StageR 3.
   - `NonEmpty/<T>` (`nonEmpty($first, $rest)`) statically guarantees at least one element so `.head()` / `.last()` return `T` infallibly rather than `option/T`.
4. **F#-style Active Patterns (`pub pattern`) over `opaque` types**:
   - A module defining an `opaque` type can export total, exhaustive `match` views without exposing private fields:
     `pub pattern Polar(f64 $r, f64 $theta) | Zero for Complex { ... }`
   - External callers destructure `Complex` exhaustively in `match ($z) { Polar($r, $th) => ..., Zero => ... }` while construction and representation invariants stay module-private.
5. **Ada/Erlang-style bit-level `packed struct` layouts**:
   - `packed struct IpV4Header endian big { u4 $version; u4 $ihl; u8 $dscpEcn; u16 $totalLen; ... }` validates exact bit widths (`u1`..`u64`, `i1`..`i64`, `bool`, fixed byte arrays) and byte alignment at compile time, lowering in Tier 2 EM3 to total zero-panic `.decode(view $bytes): IpV4Header throws error` and `.encode(): u8[]` codecs.

### 4.3 Maps, Closed Record Shapes (`r/`), & JSON-Style Literals
- **Dynamic ordered maps (`r/<K, V>`)**: Lower to `Dc 559 "Begin key-value array (ordered)"`..`Dc 560 "End key-value array"`.
- **Closed literal-keyed record shapes (`r/{k1: T1, k2: T2}`)**: Restrict permitted keys and per-key value types at compile time, lowering directly to StageR nominal `struct`s.
- **Map literals (`=>` and `: `) & empty map (`r/[]`)**:
  - Non-empty map/record literals accept either `key => val` or JSON-style `key: val` (`:` followed by whitespace, where `key` is an expression such as `"name"`, `1_u32`, or `$k`; StageR `u32:7` literals have no space after `:`).
  - C's `cond ? a : b` ternary operator is intentionally omitted (use `if`/`elif`/`else` or `match`) so `?` is exclusively error propagation and `:` inside `[ ... ]` is unambiguous.
  - `[]` denotes an empty list (`l/T`); `r/[]` denotes an empty map (`r/<K, V>`).

### 4.4 Alternative (`A|B`), Conjoined (`A&B`), & Value/CoW OOP (`class`)
- **Alternative types (`Foo|Bar`, tokenized as `Dc 516 "Type intersection"` — either `Foo` or `Bar`) & multi-line wrapping**: Lower to compiler-synthesized StageR tagged `enum`s. Leading `|` (`alias X = | A | B`) is disallowed because `|` is strictly a binary separator between alternatives. Whitespace and line breaks around `|` and `&` are permitted in unambiguous type-only contexts (`alias X = A\n    | B;`, `: Type`, `/<...>`, `(A | B)`), while tight `Foo|Bar` (no spaces) is required only on unparenthesized statement-initial local declarations (`Foo|Bar $x = ...`) so bare statement-initial tokens never collide with spaced stream pipe `a | b`.
- **Conjoined-constraint types (`A&B`, tokenized as `Dc 300 "Type union"` — satisfies both `A` and `B`)**: Combine `interface` bounds and `r/{...}` record shapes.
- **First-class closures**: Arrow functions `(T $x): R => { ... }` and `/fnName` / `$fnName` references lower via typed defunctionalization to StageR `{ fn_id: u32, env_ptr: u32 }` records + per-signature `br_table` / `return_call` dispatchers.
- **Value/CoW `struct` vs. `class` & closed-world polymorphic lowering**:
  - **`struct`** works like Rust structs + `impl` blocks (plain data, no inheritance, compatible with `.d.ts` `Pick`/`Omit`/`keyof`).
  - **`class`** works like Java/PHP classes (fields, `__construct`, getters/setters, methods, single inheritance `extends`, `implements`). Assigning `let Foo $b = $a` copies logically (`$` copies on mutation; `Foo &f` borrows read-only; `Foo &mut f` mutates in place via StageR `with`), requiring zero cyclic GC.
  - **Closed-world tagged-enum lowering (no slicing, no GC)**: When a `class` has subclasses (e.g. `DoubleFoo extends Foo`) or an `interface` is used as a runtime value type (e.g. `throws Throwable`, `l/Labelable`), the compiler lowers that base class or interface to a closed-world StageR tagged `enum` of its concrete subtypes/implementors—preserving all subclass fields and dynamic method dispatch (`$x.getVal()`) with zero garbage collector and zero overhead on leaf classes without subclasses.
  - **Tight `.` member access**: Member and method access uses tight `.` followed immediately by `[A-Za-z_]` (`$obj.val`, `$super.getVal()`, `new DoubleFoo(2_u32).val`); `a->b` is intentionally disallowed so a spacing typo can never turn member access into `->` file redirection. Outside a class's own methods, `$obj.val` dispatches to `getVal()`/`setVal(...)` when present; inside the class's own methods, `$this.val` accesses the backing field directly (`$obj.$var` dynamic reflection is disallowed). `new Foo(...)` and `Foo(...)` are equivalent.
- **Uniform Function Call Syntax (UFCS — `x.f(y)` == `f(x, y)` == `f x y`)**:
  - Any free function `fn f(T $first, ...)` (or StageR verb `v/R/f T/first ...`) can be invoked with dot-call syntax on its first parameter's type (`5_i32.add(3_i32)?` == `add(5_i32, 3_i32)?` == `add? 5_i32 3_i32`), while free functions themselves remain ordinary routines with **no** `$this`, `$super`, `self`, or `static` keywords in scope.
  - **Resolution & soundness rules**:
    1. **Inherent members win first**: Fields, getters/setters, and `class` / `impl` methods declared on receiver type `T` resolve **before** free functions in scope, so adding a `use` import can never hijack an existing method or property.
    2. **Parentheses required for UFCS**: UFCS applies only to parenthesized calls `recv.fnName(...)` (or `recv.fnName/<U>(...)`, with error propagation written post-call as `recv.fnName(...)?`), keeping bare `$rec.len` strictly for field/property lookup.
    3. **Numeric literal lexing**: Decimal literals require `[0-9]` after `.` (`12.34d`), so `5_i32.add(3_i32)?` or `5.add(3)` (where `.` is followed by `[A-Za-z_]`) lexes unambiguously as UFCS; hex literals (`0xFF`) require a type suffix (`0xFF_u8.add(1_u8)?`) or parentheses (`(0xFF).add(1)`) so `.a`..`.f` never collide with hex digits.
    4. **Explicit `&mut` preserved**: Read-only `&` first parameters auto-borrow (`$text.byteLen()`), whereas a mutating `T &mut target` first parameter still requires visible `&mut` on the receiver (`(&mut mutableFoo).addToFoo(&extraFoo)?;`), preserving call-site mutation visibility.

### 4.5 Structural Aliases (`alias`), Nominal Brands (`brand`), Opaque Types (`opaque`), & `.d.ts`-Style Refinements
EM3 separates structural shorthands from zero-cost nominal wrappers (`Dc 2223 "Declare nominal brand or opaque type"`) and adds decidable `.d.ts`-style compile-time type checking:

1. **Three distinct type-naming declarations**:
   - **`alias Name/<T> = TypeExpr;`**: **Transparent structural type alias** (erased completely at compile time; interchangeable everywhere with `TypeExpr` for naming unions, closed record shapes, function signatures, and `pic` layouts when distinct nominal identity is not wanted).
   - **`brand Name/<T> = BaseType [deriving (...)] [where ...];`**: **Distinct nominal type** (`Dc 2223 "Declare nominal brand or opaque type"` with `is_opaque = false`). Prevents mixing values that share an underlying representation—such as `Usd` vs. `Eur` over `pic"S9(7)V99"` or `RegionCode` vs. `DeptCode` over `pic"X(8)"`—with zero runtime wrapper cost. Opt-in `deriving (Add, Sub, Ord, Eq)` forwards homogeneous operations (`$usd1 +? $usd2 -> result/<Usd, error>`) while keeping cross-brand `$usd1 +? $eur1` a compile-time error.
   - **`opaque Name/<T> = BaseType [where ...];`** (and StageR-style `type BaseType/Name`): **Module-private nominal newtype** (`Dc 2223 "Declare nominal brand or opaque type"` with `is_opaque = true`), restricting construction and `.unwrap()` strictly to the defining module so smart-constructor invariants can never be bypassed externally.
2. **Decidable `.d.ts`-style compile-time type algebra (erased before StageR 3 lowering)**:
   - **Singleton literal types & discriminated unions**: String, integer, and boolean literals are valid types (`alias OrderStatus = "pending"|"paid"|"void";`, `alias SaleEvent = r/{kind: "paid", row: SaleRow} | r/{kind: "void", reason: s};`), supporting `match` destructuring, compile-time exhaustiveness checking, and lowering to synthesized StageR `enum`s.
   - **Closed-record & `struct` shape operators**: `keyof T` (union of field-name literal types), indexed field type lookup `T["field"]`, and `Pick/<T, Keys>`, `Omit/<T, Keys>`, and `Partial/<T>` operate purely at compile time over `r/{...}` shapes and nominal `struct`s. (Unbounded recursive conditional/template-literal types are intentionally omitted so typechecking always terminates quickly; arbitrary AST/type generation uses deterministic compile-time `macro`s.)
   - **`where` refinement constraints**: Ranges, predicates, or `rx { ... }` patterns attached to `brand` / `opaque` / `alias` (`brand TaxRate = pic"9V9999" where 0.0000d..=1.0000d;`, `brand DeptCode = pic"X(12)" where rx { ^ <[A..Z _]>+ ' '* $ };`) are **evaluated at compile time on literal/constant arguments** (`TaxRate(0.0825d)` succeeds statically; `TaxRate(1.5000d)` is a compile-time error) and checked once at runtime input boundaries via `TaxRate.tryFrom($raw)?`.

---

## 5. Control Flow: `elif`, Flexible `match`, Loops, Lazy `from` (`seq/<T>`), & Eager `l/ from`

### 5.1 Conditionals (`if` / `elif` / `else`) & Flexible PHP + StageR `match`
- **`if` / `elif` / `else`**: Available across StageL 3, StageR 3, and EM3 (`if ($c1) { ... } elif ($c2) { ... } else { ... }` as well as Polish-prefix `if /c1 ... elif /c2 ... else ...`).
- **Strict `match` across all variant types (`if (let ...)` retired)**:
  - Unifies PHP 8's expression `match` with StageR's exhaustive tagged-union `match`, and serves as the **single canonical branching construct** for all `enum`s, `A|B` unions, `pub pattern` active patterns, `option/<T>`, and `result/<T, E>`.
  - `if (let Variant($x) = ...)` is intentionally omitted so adding a new variant to an `enum` or union never silently falls through a single-arm `if`; callers always handle variants via exhaustive `match` (or explicit `?` propagation / documented `unwrapOr`):
  - **Strict `eq` multi-value arms**: `1_u32, 2_u32 => "low"` compares candidates left-to-right using strict structural `==` (`eq`) with zero loose type coercion and zero fallthrough.
  - **Condition-table dispatch**: `match (true) { $score >= 90 => "A", $score >= 80 => "B", else => "C" }`.
  - **Nominal `enum`, `pub pattern`, `option/T`, `result/<T, E>`, and `Foo|Bar` destructuring**: `some($v) => $v`, `none => 0_u32`, `Foo($f) => ...`.
  - **Compile-time exhaustiveness**: Must cover all statically possible variants, or end with `else => ...` (`default => ...` accepted as a canonical alias for `else => ...`).

### 5.2 Loops, `O(1)` Ranges, Lazy `from` (`seq/<T>`), & Eager `l/ from` / `r/ from` Builders
1. **`Range/<T>` values (`start..end`, `start..=end`, `start..`)**:
   - Construct lightweight `Range/<T>` values in `O(1)` time and space without allocating an `l/T` list on the heap.
   - Iterating a `Range/<T>` in `foreach (0_u32..1000000_u32 as $i) { ... }` monomorphizes directly to a zero-allocation StageR `while` counter loop.
2. **Key-value & in-place Value/CoW `foreach`**:
   - Supports `foreach ($seq as $elem)` (across `l/T`, `seq/<T>`, and `Range/<T>`, or read-only borrow `foreach (&list as &elem)`), `foreach ($map as $k => $v)`, and explicit in-place CoW value mutation `foreach (&mut map as $k => &mut v) { &mut v = ... }` (keys `$k` are strictly read-only during iteration so key uniqueness and iteration order are never corrupted mid-loop; re-keying or reordering builds a new ordered map via `r/ from foreach`).
3. **Value-returning `loop`, post-loop `else`, and `breakTo` / `continueTo`**:
   - `loop { ... break $val; }` evaluates to static type `T` (or `void` with plain `break`).
   - `foreach` and `while` evaluate to `void` and accept an optional trailing `else { ... }` block that executes iff the loop terminated normally without hitting `break` / `breakTo`.
   - Labeled loop jumps use `breakTo <label> [$val]` and `continueTo <label>` so they are never ambiguous with `break <zeroArgFn>` returning a 0-arg call's value.
4. **Lazy `from` Sequences (`seq/<T>`) & Raku-Style `...` Sequence Generators**:
   - **Bare `from ...` is lazy (`seq/<T>`)**: Evaluated on demand and memoized in an internal prefix buffer up to the highest requested index (e.g. `$powers[4]?` forces and caches indices `0..=4` and returns `option/T`, without computing element `5`).
   - **Soundness with `l/T` and scoped borrows**: Unlike StageL's eager contiguous `l/T` (`Dc 2576 "StageL list type"`, which has `O(1)` finite `len`), `seq/<T>` may be infinite and therefore intentionally omits eager `len`. Because a `seq/<T>` value can outlive the statement that created it, lazy `from` thunks obey standard closure capture rules—capturing `$` values by `O(1)` CoW share while **rejecting** stack-scoped `&` / `&!` borrows at compile time.
   - **Raku-style `from ...` recurrence & progression generators**:
     - **1-step `$_` topic block**: `powers = from 2_int, { 2_int ^ $_ } ...;` (avoiding Raku's `* * 2` multiplication ambiguity by binding the previous element to `$_`).
     - **`k`-step typed closure**: `fibs = from 0_int, 1_int, (int $a, int $b): int => { $a + $b } ...;`
     - **Literal progression deduction**: 2 or 3 numeric seed literals (`from 2_int, 4_int, 8_int ...`) deduce arithmetic or geometric step automatically when unambiguous.
     - **Endpoints**: Trailing `...` (or `... *`) produces an unbounded infinite `seq/<T>` for **any** element type `T` without requiring IEEE float `Inf`; `... $end` (inclusive), `...^ $end` (exclusive), and `... { $_ > 100_int }` (stopping predicate) produce bounded lazy `seq/<T>`s.
   - **Lazy generator comprehensions**: `evens = from foreach (0_u64.. as $i) { yield $i *? 2_u64; };` produces a lazy `seq/<u64>` driven pull-by-pull on demand (supporting `yield` and `yield from`).
5. **Eager Materialization (`l/ from` & `r/ from` Builders)**:
   - Prefixing `l/ from ...` or `r/ from ...` **forces and materializes** a finite contiguous `l/T` or ordered `r/<K, V>` immediately in the current stack frame:
     - `doubled = l/ from foreach (&xs as &x) { if (&x > 0_u32) { yield &x *? 2_u32; } };`
     - `firstFivePowers = l/ from $powers[0_u64..5_u64];`
     - `rekeyed = r/ from foreach (&old as $k => $v) { yield newKey($k): $v; };`
   - Because `l/ from` and `r/ from` execute eagerly before the statement completes, they freely borrow stack-scoped `&` and `&!` bindings and lower directly to StageL's `O(N)` `bufNew` + `bufPush` (`yield`) / `bufExtend` (`yield from`, `Dc 2583 "StageL buffer extend"`) + `bufFreeze`.
6. **Scope-safe intra-routine `goto` & labels (`makeFile:`, `10:`)**:
   - Lowered to a `let u32/pc` + `while true { match /pc ... }` state machine; cannot cross routine boundaries, cannot jump forward over a binding's initialization into reads of that binding, and executes `&!` secret zeroization when exiting blocks.

---

## 6. Checked Errors (`throws E`), Purity (`impure with ...`), `noalloc`, Contracts (`verified`), Strings, & Jobs

1. **Unified Checked Errors (`throws`, `try`/`catch`, `?`), Explicit `.to()` Conversions, & Total Infix Math**:
   - `fn f(...): T throws E` is direct type-signature sugar for `result/<T, E>` (`throw Ex()` == `return err(Ex())`; `std/*` uses pure `result/T` and `option/T` with zero `Throwable` classes).
   - **`try { ... } catch (E1 $e) { ... } catch (E2 $e) { ... }`**: Expression/statement sugar over `match` on `result/<T, E>`, handling errors cleanly without unwinding or runtime reflection.
   - **Automatic subtype & union widening on `?`**: Every fallible call in code mode requires visible `?` propagation (post-call `expr?` in expression/dot/paren calls; post-verb `verb?` in prefix/StageR VSO; automatic in `,,,`..`'''` / `@EM3Syntax(Shell)` shell statements unless caught), `try`/`catch`, `match`, `unwrapOr` (with required `: Reason for fallback:` rationale comment), or binding the `result` value. When propagating via `?`, any error that is a subtype or member of the caller's `throws` type (e.g. `ExampleException` -> `Throwable` -> `Throwable|error`, or `error` -> `Throwable|error`) widens automatically without manual wrapper boilerplate.
   - **Explicit UFCS conversions (`.to()` / `.to()?` / `.to/<T>()`)**: Invokes `Dc 2562 "Convert value"` (`conv`) using UFCS—deducing the target type from context when `/<T>` is omitted (`$smallU32.to()` for infallible widening; `"EAST".to()?` for fallible `s -> pic"X(8)"` conversion with `?`) or accepting an explicit target type (`"EAST".to/<DeptCode>()?`).
   - Fixed-width `+`, `-`, `*`, `/`, `%` evaluate to `result/T`, chaining via `+?`, `-?`, `*?`, `/?`, `%?`; `int` `+`, `-`, `*` are infallible (`-> int`); modular `2^width` arithmetic uses explicit `wrapAdd`/`wrapSub`/`wrapMul`.
2. **Strings (`"..."`, `'...'`, `dcs"..."`, `dcs'...'`), Direct Unicode Scalars, `dc` Character Literals, & `?>...<?` Templates**:
   - **Direct UTF-8 Unicode scalars & native DcTF Dcs**: Because `.em3` files use `DcTF` (`f641`), both raw UTF-8 Unicode scalar values (`U+0000..=U+10FFFF`) and arbitrary native DcTF-encoded Document Characters are valid directly inside `"..."`, `'...'`, `dcs"..."`, `dcs'...'`, `dc'...'`, `dc"..."`, comments, and `?>...<?` / `@>...<?` blocks in place of `@shorthand@`.
   - **Zero-cost `dcs` literals (`dcs"..."` and `dcs'...'`)**: Construct pure `dcs` (`DcStr`/`DcString`) values directly at compile time without a runtime `dcsFromS` conversion (and binary-free `"..."` / `'...'` literals also coerce to `dcs` when contextually typed as `dcs`; unescaped `Dc 203 "Begin encapsulated binary data"`..`Dc 204 "End encapsulated binary data"` inside a `dcs` literal is a compile-time error).
   - **Uniform `\` escapes & single-quoted minimal escapes**:
     - Double-quoted `"..."`, `dcs"..."`, and `dc"..."` use `\n`, `\r`, `\t`, `\0`, `\\`, `\"`, `\$`, `\u{HEX}` (`0..=0x10FFFF`, including unpaired surrogates `0xD800..=0xDFFF` matching WTF-8/`DcChar`), ASCII-only `\x00`..`\x7F` (whereas `b"..."` allows full raw byte `\x00`..`\xFF`, preventing Latin-1 `\u{00FF}` `"ÿ"` from ever being confused with raw byte `0xFF`), and zero-width `\<newline>` (`\n`, `\r\n`, `\r`, `U+0085` NEL) elision (`"a\<newline>b"` == `"ab"`). No StageR `/` escapes exist in EM3.
     - Single-quoted `'...'`, `dcs'...'`, and `dc'...'` perform **no** `$`-interpolation, `@shorthand@` expansion, or `\n`/`\t`/`\u{...}` escapes, recognizing **only** `\'` (literal `'`), `\\` (literal `\`), and `\<newline>` (zero-width elision across `\n`, `\r\n`, `\r`, or `U+0085` NEL), while leaving any other `\` followed by an ordinary character literal (e.g. `'C:\new\test'`).
   - **Character-quoted `dc` scalar literals (`dc'...'` and `dc"..."`)**: `dc'a'`, `dc'π'`, `dc'\''` (single scalar) and `dc"\n"`, `dc"\u{d800}"`, `dc"@256@"` (escaped or closed `@shorthand@` single scalar) complement `dc:256` / `dc:u61`. Validated at compile time to decode to **exactly 1 `DcChar`** (rejecting empty `dc''` or multi-scalar grapheme clusters such as flag/combining sequences with a diagnostic suggesting `dcs'...'`).
   - **Interpolation, `?>...<?` templates, & `@>...<?` raw Dc passthrough**: Double-quoted `"..."` and `dcs"..."` use `$`-triggered interpolation—bare `"$var"`, boundary-delimited `"{$var}suffix"` / `"{$obj.prop}"`, and arbitrary expressions `"$(expr)"`—leaving lone `{` safe and literal, alongside closed Dcts `@shorthand@` tokens (`@@` for literal `@`). `?>` switches from code to literal template output (`Dc 260 "Begin literal value"`..`Dc 261 "End literal value"`), `@>` switches from code to verbatim raw Dc passthrough (emitting unquoted Dcs directly into the serialized Dc stream for lossless `Dc <-> .em3` transformation), and `<?` is the **single shared closer** returning to code mode (`}}` in code mode never enters template mode). Inside both `?>...<?` and `@>...<?`, Dcts `@shorthand@` tokens (`@203@...@204@`, `@L123@`, `@l123@`, `@u3c@?` to escape literal `<?`), `{{expr}}` escapes, and zero-width `\<newline>` elision are used identically.
3. **Unified Return-Stream Output (No Separate `stdout`)**:
   - A routine's output **is** its return value. Uncaptured expressions and `?>...<?` chunks stream/concatenate into the return value **only** in `s`-returning routines (including whole-file `: s`), and are compile-time errors in routines returning any other type.
4. **Sync-by-Default Background Jobs (`&`, `Job/<T>`, `$%`, `$!`) — No `async`/`await` Coloring**:
   - All EM3 functions are synchronous/blocking by default: because the runtime suspends and resumes WASM sessions transparently at `Dc 2616 "Request host capability"` boundaries, there is no `async`/`await` function coloring—any normal function can perform blocking I/O or wait on jobs directly.
   - **Statement-level `&` vs. parenthesized `(expr &)`**:
     - Trailing `&` binds at the statement level, spawning an isolated runtime/renderer process via `Dc 2616 "Request host capability"` (`SpawnTask`), returning `Job/<T>`, and updating script-local `$%` (job ID) and capability-recorded `$!` (PID).
     - Backgrounding a binding statement (`let s/res = cat ./bigFile.txt &`, parsed as `(let s/res = cat ./bigFile.txt) &`) declares `$res` in the enclosing scope backed by the background job's result; reading `$res` later automatically blocks until the job completes (propagating any error from a fallible job under the enclosing routine's `throws` contract).
     - To capture the `Job/<T>` handle itself into a variable instead of its resolved value, parenthesize the backgrounded expression: `let sixtySixJob = (double 33_u32 &);`.
   - **Waiting, `sleep`, & cancellation**: `sleep` and `: void` synchronization statements (`wait all`, `wait $job` over a `Job/<T>` or `$%` job ID) are **infallible**; value-extracting `$job.wait()?` (returning `result` when the job throws or may be cancelled via `$job.cancel()`), `$job.tryWait()`, and multi-source `std/sync` `select`/`recvTimeout` handle result extraction and cancellation cleanly.
5. **Pure-by-Default Routines & Explicit Capability Sets (`impure with ...`)**:
   - **Pure by default everywhere**: Every `fn`, `v/`, closure, and whole-file top-level routine—across **all** `@EM3Syntax(...)` profiles, including `Shell`—is **pure by default**. Calling any effectful `Dc 2616 "Request host capability"` operation requires an explicit suffix clause after `throws E`:
     `fn readConfig(Path $p): Config throws error impure with fs { ... }`
   - **Capability domains**: Standard domains correspond directly to typed capability verbs (`fs` for `Dc 1957 "Host filesystem operation"`, `net` for `Dc 1958 "Host network operation"`, `clock` for `Dc 1959 "Host clock or timer operation"`, `proc` for background `Job/<T>` spawning, `sync` for `std/sync` channels/locks, and `graph` for mutating live graph storage or querying unpinned live `HEAD`). Inspecting a file's static header reveals 100% of the host capabilities it can ever request.
   - **Higher-order capability forwarding**: Generic higher-order functions (`map`, `filter`, etc.) whose only impurity comes from invoking a passed closure argument automatically forward that closure's capability set (`pure` when passed a pure closure; `impure with fs` when passed an `fs` closure), while pure-constrained boundaries such as `parScope` reject closures with non-empty `impure` sets.
   - **Pinned global-graph reads are pure**: Reading immutable global-graph nodes or derived statements at or below the document's active pin (`Dc 641 "Global graph system block most recent node ID at time of document creation"`) is referentially transparent and treated as **pure**—whenever a pinned node loads, it yields the exact same immutable value forever (mirroring optional retracted System-block history shards). Temporary offline unavailability of a remote history shard is a host availability/resource interruption at the supervisor layer, never semantic function impurity.
6. **Static Zero-Allocation Enforcement (`noalloc`)**:
   - Appending the `noalloc` suffix modifier (`fn step(u32[] &mut buf): void throws error noalloc`) statically prohibits all transitive heap and dynamic buffer allocation across the routine and its callees—rejecting `bufNew`/`bufPush`, `l/T` concatenation, `int`/`rat` bignum growth, boxed `indirect` variant or `Box` construction, `.deepCopy()`, escaping closures, and `eval`, while permitting fixed-width scalars, stack `struct`/`enum` values, unboxed `indirect` leaf variants (`Nil`, `Lit`), `Range/<T>`, `view` slices, and `O(1)` in-place element/field mutation through already-unshared `&mut` borrows (taking `&mut` of a `$`-aliased container inside a `noalloc` body is rejected at compile time).
7. **Ada/SPARK Design-by-Contract (`requires`, `ensures`, `invariant`, `decreases`) & `verified` Formal Proofs**:
   - Routines and loops may declare pure boolean specification clauses:
     - `requires { $lo <= $hi }` (caller precondition)
     - `ensures ($ret) { $ret >= $lo && $ret <= $hi }` (postcondition)
     - `invariant { $i <= $n }` and `decreases ($n - $i)` (loop invariant and well-founded termination measure)
   - **Test-time checking without production `fault` traps**: All contracts are evaluated automatically during `test` and fuzz runs, without injecting hidden `Dc 2454 "Fault trap"` operations into total production code.
   - **Opt-in `verified` compile-time proof**: Adding the `verified` modifier (`fn clampVal/<T: Ord>(...) verified requires { ... } ensures ($r) { ... }`) requires the compiler's static verifier to mathematically prove all preconditions at call sites, postconditions, loop invariants, termination measures, and absence of arithmetic/bounds errors over EM3's alias-free Value/CoW semantics—allowing proven runtime checks to be safely elided.

---

## 7. Lisp-Style Homoiconic Code-as-Data (`code`), Hygienic `macro`s, & Isolated `eval`

Because every EM3, StageR 3, and Speakable construct compiles to a balanced Token Dc stream (`dcs`), EM3 supports Lisp-style homoiconic metaprogramming directly over typed Token Dcs without raw text concatenation:

1. **First-Class `code` Value Type**:
   - `code` is a nominal value type backed by `dcs` (`DcStr`/`DcString`) with the static invariant that its Token Dc stream forms a **well-balanced syntactic subtree**.
   - Validated at zero runtime cost for `` `{ ... } `` literals, or checked once at runtime when converting dynamic `dcs` via `codeFromDcs(dcs &raw): result/<code, error>` (with zero-cost extraction via `dcsFromCode(code &ast): dcs`).
2. **Quasi-Quoting (`` `{ ... } ``) & Typed Unquoting (`~$x`, `~...$xs`)**:
   - Backtick-brace `` `{ ... } `` parses its body using the EM3 grammar at compile time and evaluates to a `code` value rather than executing the body.
   - Inside `` `{ ... } ``:
     - `~$expr` (or `~($expr)`) **unquotes** `$expr`: if `$expr` has static type `code`, its balanced Token Dc subtree is spliced directly; if `$expr` is a concrete data value (`u32`, `i64`, `bool`, `s`, `dc`, `l/T`, etc.), it is automatically lifted into its canonical typed Token Dc literal representation—preventing manual escaping bugs and code injection by construction.
     - `~...$expr` (or `~...($expr)`) **splices** an `l/code` list of statement or argument `code` fragments in place (analogous to Lisp `,@`).
3. **Trailing-Block Call Sugar (`f { ... }` == `` f(`{ ... }) ``) & `t { ... }` Unification**:
   - Whenever a routine or macro parameter has static type `code`, passing a trailing `{ ... }` block (`t { Do logout. }` or `withTiming("db") { query()?; }`) desugars directly to passing `` `{ ... } `` as that `code` argument.
   - Consequently, `t { Do logout. }` is **not** a dedicated compiler special form: `t` is simply an ordinary routine/macro `fn t(code &ast): s` that receives the compile-time-validated semantic Dc AST (`code`) for locale rendering, and user-defined DSLs, UI builders, and test helpers use the exact same mechanism.
4. **Pure, Deterministic, Hygienic Compile-Time `macro`s**:
   - Declared with `macro name(code $ast): code throws error` (supporting additional `code` parameters and standard `?` error propagation for structured compile-time diagnostics).
   - Executed at compile time inside the hermetic StageR/WASM sandbox under deterministic compute/memory quotas (no host I/O, clock, or mutable global state), guaranteeing reproducible graph builds across pinned snapshots.
   - **Hygiene by default**: Local bindings introduced inside a macro's `` `{ ... } `` template receive fresh hygienic symbols so they never shadow or collide with caller variables, whereas spliced caller `code` (`~$body`) retains the caller's lexical scope.
   - Because `macro` calls expand completely before StageR 3 / WASM / Rust codegen, compile-time macros incur **zero runtime overhead** and preserve **100% of precompiled native substitutes**.
5. **Lexically Isolated Runtime `eval/<T>(code &ast): result/<T, error>`**:
   - Evaluates a dynamically constructed or macro-rewritten `code` value at runtime while keeping the caller's stack frame **completely sealed** (dynamic inputs are spliced into `code` beforehand via `` `{ ... ~$val ... } `` rather than exposing caller locals).
   - Because `eval` cannot inspect or mutate caller locals, every routine in the program—including routines that call `eval`—retains **100% of its precompiled Rust/WASM substitutes (`ctb-wasm-substitutes`) and static optimizations**; only the dynamic `code` payload itself crosses into `Dc 2608 "Convert Dc string to WASM"` under the active `Dc 641 "Global graph system block most recent node ID at time of document creation"` snapshot pin and shared compute/memory quota, keyed in an in-memory `(snapshot_pin, blake3(code_dcs))` cache so repeated evaluations compile once.

---

## 8. Raku-Style Grammars & Regexes Generalized Over Sequences & Graph `Node`s

EM3 incorporates Raku's composable `grammar` / `token` / `rule` / `regex` / `rx` architecture generalized from Unicode text to **all sequence-like types (`s`, `dcs`, `l/u8`, `view`/`cursor`, `l/T`, `seq/<T>`) and graph `Node`s**:

1. **Brace-Delimited Syntax (`rx { ... }`, `grammar`, `token`, `rule`, `regex`) & Typed Match Ops**:
   - Patterns are always brace-delimited (`rx { ... }`, `token name { ... }`, `rule name { ... }`, `regex name { ... }`, `grammar Name [over Elem] { ... }`), never bare `/.../`, so pattern literals never collide with StageR `/var` value references, `l/T` slash types, or ` / ` division.
   - Matching uses typed `.parse(...)`, `.match(...)`, `subst(...)` (`Dc 607 "Pattern replacement"`), and infix `=~` / `!~` (strictly typed against the pattern's input domain without Raku's `~~` loose smartmatch coercions).
   - Inside pattern braces: `'...'` / `"..."` / `b"..."` / `@shorthand@` match literal atoms/sequences; `*`, `+`, `?`, `** min..max` quantify (`Dc 603 "Pattern repetition"`); `|` performs Longest-Token Matching (LTM) alternation and `||` ordered first-match alternation (`Dc 602 "Pattern alternation"`); `&` performs conjunction (`Dc 601 "Pattern conjunction"`); `!` / `![...]` negates (`Dc 604 "Negated pattern"`); `<subrule>` / `<.silent>` invokes subrules (`Dc 605 "Subpattern match"`, with `<~~>` for `Dc 599 "Self reference"`); and `$<name>=...` binds named captures (`Dc 606 "Pattern capture"`).
2. **Direct `.Semantic:Pattern` Token Dc Lowering & Speakable VSO Parity**:
   - Every `rx` and `grammar` declaration lowers directly onto `Dc 594 "Syntax rule"` and `.Semantic:Pattern` (`Dc 599 "Self reference"`..`Dc 607 "Pattern replacement"` plus ratcheting, anchor, and stream-domain Dcs).
   - `@EM3Syntax(Speakable)` exposes 1-to-1 desugared VSO verbs (`Grammar`, `Rule`, `Token`, `Repeat`, `AnyOf`, `Capture`, etc.) emitting the **exact same** `.Semantic:Pattern` Token Dc stream.
3. **Parameterized Stream Domains (`grammar Name [over Elem]`)**:
   - **`over dc` (default, matching `s` and `dcs`)**:
     - Resolves `<equiv>` equivalence relationships and `Dc 608 "Dc general category"` via the shared Dc syntax resolver by default (`<digit>`, `<alpha>`, `<ws>`, `@260@`), with `:exact` opting into raw bit-for-bit `DcChar` code comparison when needed.
     - `.` (`Dc 600 "Wildcard pattern"`) and frame patterns `@[ ... ]` respect balanced Dc syntactic frames (`Dc 260 "Begin literal value"`..`Dc 261 "End literal value"`, `Dc 203 "Begin encapsulated binary data"`..`Dc 204 "End encapsulated binary data"`) so wildcards never tear multi-Dc frames mid-token.
   - **`over u8` (matching `l/u8`, `view`, and `cursor`)**:
     - Matches `b"..."` byte runs, byte literals (`0x89_u8`), byte classes (`<[0x00..0x7F]>`), and fixed-width binary subrules (`<u16le>`, `<u32be>`, `<u64le>`).
   - **`over T` (matching `l/T` and lazy `seq/<T>` for any `T`)**:
     - Matches `Eq` values, StageR/EM3 structural `match` patterns (`?[Foo($f) if $f.val > 0_u32]`), and nested element properties.
   - **`over Node` (typed graph path & subgraph grammars)**:
     - Edge-step patterns (`-- pred -> <targetRule>` and `<- pred -- <sourceRule>`) compose with `*`, `+`, `?`, `|`, and `&` to express structured graph queries.
     - Kleene `*` / `+` closures over `Node` edges automatically track visited `(node_id, rule_id)` pairs along the active branch so cyclic graphs always terminate deterministically.
   - **Compile-time `:sigspace` (`rule` vs. `token`) check**:
     - `token` (ratcheted `:ratchet`, no implicit whitespace) is valid on **every** `over T`.
     - `rule` (ratcheted `:ratchet` + `:sigspace`, inserting `<.ws>` at pattern whitespace) provides built-in `<ws>` only on `over dc` (`s` / `dcs`); using `rule` in a grammar `over u8`, `over T`, or `over Node` without defining `token ws` in that grammar is a **compile-time error**.
     - `regex` opts into backtracking within the deterministic StageR/WASM compute quota.
4. **Static Typing via Inline `: Ret` + `make` & Monomorphized Raku `Actions`, Plus Streaming Release**:
   - **Inline typed payloads**: Rules may declare a static payload type (`rule pair: tup: s i64 :: { $<k>=<ident> '=' $<v>=<intLit> { make tupNew: $<k>.str() $<v>.val() :: } }`).
   - **Decoupled monomorphized `Actions`**: A single grammar can also be paired with multiple separate action classes (`KeyValGrammar.parse($text, actions: AstActions())`, `actions: LintActions()`) whose action methods declare concrete static return types—monomorphized into StageR 3 with **zero `Any` boxing**.
   - **Streaming prefix release**: When parsing a sliding-window `view`/`cursor` or lazy `seq/<T>` using ratcheted `token`/`rule` and an `actions:` reducer (without retaining the root raw `Match` slice), committed prefix chunks are released incrementally so multi-gigabyte files and unbounded streams parse in bounded memory.

### 8.5 Compile-Time Dc Tree Selectors (`sel { ... }`) & Functional CoW Zippers
Because UI widget hierarchies (`VBox`, `Button`), structured documents/reports, and tokenized `code` ASTs (`Dc 2203 "Begin routine declaration"`..`Dc 2204 "End routine declaration"`) are all well-balanced opener..closer Document Character trees, EM3 provides jQuery/CSS-style structural selection and non-destructive rewriting uniformly across `s`, `dcs`, and `code`:
- **Brace-delimited `sel { ... }` syntax (parallel to `rx { ... }`)**: Validated at compile time against the pinned graph's opener..closer framing and `<equiv>` equivalence relationships.
- **Hierarchical axes & typed predicates**: Supports element/frame matchers (`Button`, `@2203@`, `<heading>`), direct child (`A > B`), descendant (`A B`), adjacent/following sibling (`A + B`, `A ~ B`), structural filters (`:has(...)`, `:not(...)`), and typed `[where ...]` predicates.
- **Functional CoW zipper operations**: Applying `$doc.select(sel { VBox > Button })` returns a typed zipper selection supporting `.query()` (extracting matched subtrees) as well as `.replace(...)`, `.map(...)`, and `.filter(...)`—producing an updated `s`, `dcs`, or balanced `code` value in a single linear pass without mutating shared copies.

### 8.6 Virtual/Intensional Datalog (`derive` & `query`) & In-Graph Storage Architecture
Complementing path-based `grammar ... over Node`, EM3 supports declarative relational Datalog derivation rules and queries over graph statements while keeping all database indexing, schema, and migration logic inside the graph:
1. **Virtual (intensional) `derive` rules & pure EM3 generators**:
   - A derivation rule node in the graph implies derived semantic triples logically from existing nodes without writing derived triples back into the append-only graph itself—for example, invoking a pure EM3 helper such as `splitWords` on document content to imply `(containsWord, $doc, $word)` alongside chained metadata `(atPosition, $prevDerivedStmt, $offset)` referencing the derived statement via its deterministic structural/content-addressed derived identity.
   - Rules enforce **stratified negation** and **finite-domain recursion** so queries are guaranteed deterministic and total within the active compute quota.
2. **Bidirectional `query` & distributed vs. on-demand indexing**:
   - Derived relations can be queried in either direction (e.g. forward from data + hash-derivation rule to hash, or reverse from a target hash—even an obscure one like FNV-0—to matching data nodes) using goal-directed (Magic Sets) unification.
   - High-value derivations (such as full-text word splitting or common content hashes) may be pre-indexed and shared across local, team, or cluster machines, whereas unindexed derivations fall back transparently to on-demand evaluation—changing only performance characteristics while preserving **100% identical logical query results**.
3. **Database-independent EM3 storage, schemas, & migrations**:
   - The host provides only a minimal ordered key-value / tuple scan-and-transaction capability (`Dc 2616 "Request host capability"`), while materialized index definitions, schema invariants, and format/schema migrations are authored directly in EM3 inside the graph.

---

## 9. COBOL-Style `pic` (`PICTURE`) Types, Edit Masks, & Declarative `report` Writer

### 9.1 Computational & Fixed-Width `pic` Value Types (`f214` `Fixed` & `f374` `DecimalNumeral`)
EM3 adopts COBOL's `PICTURE` (`PIC`) fixed-point decimal and bounded-character model while eliminating classic COBOL's silent truncation traps:

1. **Compile-time-validated `pic/<"...">` value types** (with shorthand `pic"..."` and Speakable `pic "..."`):
   - **Exact base-10 fixed-point decimals (`pic"S9(7)V99"`, `pic"9(5)"`, `P` scaling)**:
     - `S` marks signed values; `9(n)` counts decimal digits; `V` marks the implied base-10 decimal point (`0` storage bytes).
     - Lowered directly to exact scaled StageR integers (`i64` for `<= 18` total digits, `i128` for `<= 38` digits, `int` above `38` digits, corresponding to `f214` `Fixed` and `f374` `DecimalNumeral`), with exact base-10 decimal literals (`12.34d`, `-0.05d`) and **zero** binary floating-point rounding (`0.10d +? 0.20d == 0.30d`).
   - **Fixed-width character & digit fields (`pic"X(20)"`, `pic"A(8)"`)**:
     - Backed by validated `dcs` of exact compile-time character width `n` (space-padded on the right when constructed from shorter strings; `A(n)` enforces alphabetic + space characters).
2. **Checked overflow & explicit rounding (no silent COBOL truncation)**:
   - High-order digit overflow (e.g. `100.00d` into `pic"9(2)V99"`) and overlong strings for `X(n)` / `A(n)` **always** return `result` (`error:overflow`), never silently dropping leading digits or trailing characters (unless explicit `.padTrunc()` is called on `X(n)`).
   - Same-scale `+` and `-` preserve scale (`pic"S9(7)V99" -> result/<pic"S9(7)V99", error>`); `*` widens fractional scale (`V99 * V99 -> V9(4)`); narrowing fractional scale (or dividing into a fixed scale) requires an explicit rounding method—`.roundHalfEven/<"S9(7)V99">()?`, `.roundHalfUp/<"...">()?`, or `.trunc/<"...">()?`.

### 9.2 Separated Edited Display Masks (`.formatPic(...)`)
- Display/edit masks (`"$$$,$$9.99CR"`, `"Z,ZZ9.99"`, `"999-99-9999"`) are decoupled from computational `pic` storage and applied via `.formatPic(mask)` (callable via UFCS on any `pic`, `int`, `rat`, fixed-width integer, or `s`) and `report` column specifications.
- Formatting honors optional locale currency, grouping, and decimal-point Document Characters so arithmetic types stay fast and locale-independent.

### 9.3 Declarative COBOL-Style Report Writer (`report Name over Row { ... }`)
EM3 modernizes COBOL's `REPORT SECTION` as a pure, streaming, multi-target declarative report construct:

1. **Declarative hierarchical control breaks & rolling accumulators**:
   - `control final, $row.region, $row.dept;` declares hierarchical control-break keys from coarsest (`final` whole-report summary) to finest.
   - Supports `reportHeading`, `pageHeading` (with optional `pageLimit:` hint for paginated targets), `controlHeading($key)`, `detail`, `controlFooting($key)`, `pageFooting`, and `reportFooting`.
   - Built-in streaming aggregators (`sum($row.amount)`, `count()`, `min(...)`, `max(...)`) accumulate across `detail` rows in `O(1)` space per break level, automatically rolling subtotals up to parent break levels and resetting child accumulators at each control break.
   - Column definitions support `pic:` edit masks, alignment, and `groupIndicate` (suppressing repeated control-key values on consecutive detail rows until the next control break or page break).
2. **Pure streaming execution & monotonic-key check**:
   - Invoked via pipe or UFCS (`$sales | DeptSalesReport` or `$sales.runReport(DeptSalesReport)` -> `result/<s, error>`) over any `Iterable/<Row>` (`l/Row`, lazy `seq/<Row>`) without stateful global `INITIATE`/`GENERATE`/`TERMINATE` cursor variables.
   - By default, streaming verifies that incoming `control` keys are monotonically non-decreasing (returning an `error` if unsorted rows arrive out of order, with explicit `order: groupAdjacent` or `order: preSort` options when intended), preventing COBOL's classic duplicate-subtotal bug on unsorted inputs.
3. **Semantic Dc output (`s`) across Teletype/Print and Web/GUI**:
   - Emits structured semantic Document Character report/table/group frames (`s`): **Teletype / Videoterminal / Print** renderers produce classic fixed-column `PIC`-aligned text with paginated headers/footers, while **Web / GUI Workspace** renderers present interactive semantic tables with collapsible control-break groups and subtotals.

---

## 10. Deterministic Software Floating-Point Library (`std/float`, Not Language Built-In)

Floating-point (`f16`, `f32`, `f64`, `f128` anchored to `f213` `Float` and `f348` `FloatIeee754`) is **intentionally a pure StageR 3 standard-library module (`std/float`)**, **not** a StageL 3, StageR 3, or EM3 hardware/WASM built-in:

1. **Definitive bit-exact software reference**:
   - Implemented entirely over StageR integer bit patterns (`u16`, `u32`, `u64`, `u128`) so hardware differences—x86/ARM/PowerPC/WASM `NaN` sign/payload non-determinism, 80-bit x87 extended precision, implicit FMA fusion, and `libm` ULP variations—can **never** cause divergent results across machines or historical graph snapshots.
   - Every `NaN`-producing IEEE operation normalizes its result to a **single canonical quiet-`NaN` bit pattern** (e.g. `0x7FF8_0000_0000_0000` for `f64`), and transcendentals (`sin`, `cos`, `tan`, `exp`, `log`, `pow`) are defined by a bit-exact `<= 0.5 ULP` correctly rounded software implementation alongside explicit IEEE rounding-mode verbs.
2. **Optional verified runtime acceleration (`ctb-wasm-substitutes` & native backends)**:
   - Because every `std/float` routine has a permanent `: @dc l<id>` graph node ID, runtimes and native backends may substitute hardware floating-point instructions **only** when proven bit-for-bit identical to the canonical `std/float` StageR 3 implementation (including canonical `NaN` normalization where needed).
3. **Explicit float suffixes & checked-finite default (`ieee*` for `NaN`/`Inf` propagation)**:
   - Unsuffixed `12.34` literals are rejected at compile time—callers write `12.34d` for exact base-10 decimal/`pic`, `12.34r` for exact `rat`, or `12.34_f64` / `1.5e-3_f32` (parsed via exact round-to-nearest-even when `std/float` is in scope)—so binary-float rounding (`0.1 + 0.2 != 0.3`) never occurs silently.
   - Default `f16`/`f32`/`f64`/`f128` infix `+`, `-`, `*`, `/` are **checked finite** (`-> result/<f64, error>`, returning `err` on `+-Inf` overflow or `NaN` domain errors such as `0.0_f64 / 0.0_f64`, mirroring integer `add` vs `wrapAdd` so finite `f64` satisfies full reflexive `Eq` and total `Ord`).
   - Explicit `ieeeAdd`, `ieeeSub`, `ieeeMul`, `ieeeDiv`, `ieeeSqrt` (and `ieeeF64` wrapper types) provide full IEEE-754 `+-Inf` and canonical-`NaN` propagation when desired.

---

## 11. Deterministic Multi-Core Parallelism, Interrupts, & Host-Brokered Synchronization (`std/sync`)

EM3 separates **intra-document multi-core compute** (provably deterministic, lock-free) from **inter-job / external coordination** (mediated at explicit `Dc 2616 "Request host capability"` trace boundaries):

### 11.1 Deterministic Multi-Core Compute (`parScope`, `spawn`/`join`, `par from foreach`, & `Reducer`s)
1. **Pure structured fork-join & data parallelism**:
   - `parScope { let $a = spawn { heavyA(&data) }; let $b = spawn { heavyB(&data) }; ($a.join()?, $b.join()?) }`, `parJoin(...)`, and `l/ par from foreach (&items as &item) { yield transform(&item)?; }` express intra-document multi-core parallelism (`spawn { expr }` returns `Task/<R>` where `.join(): R` preserves `expr`'s exact return type—`T` directly when `expr` is infallible, or `result/<T, E>` requiring `?` when `expr` throws).
   - **Compile-time purity & aliasing rules**: Code inside `parScope` / `spawn` / `par from foreach` must be **pure** (`Dc 2616 "Request host capability"` calls—including I/O, channels, `Job/<T>` spawning, and host locks—are rejected at compile time) and may capture outer bindings only via read-only `&` borrows (shared zero-copy across cores) or `$` CoW values (with explicit disjoint slice splits for in-place buffer construction).
   - **Deterministic aggregation (`Reducer/<T>`)**: Parallel reductions (`sum`, `count`, `min`, `max`, custom reducers) combine per-worker shards in **deterministic binary-tree / index order** rather than racing on a shared mutex.
2. **Bit-exact equivalence & zero-cost single-threaded WASM polyfill**:
   - `join` and `l/ par from foreach` always assemble results in **lexical / iteration-index order**.
   - If multiple parallel tasks return `err`, the reported error is **always** the **lowest-index failing task** (runtimes may cancel *higher*-index tasks early without altering observable results), and logical compute quota sums deterministically across the completed/prefix task tree.
   - Consequently, single-threaded WASM (`Dc 1936 "Dc document execution kernel"`) evaluates `spawn` blocks sequentially left-to-right as a trivial polyfill, while multi-core native/worker runtimes distribute pure tasks across CPU cores with **identical** bit-for-bit results.

### 11.2 GUI / Hardware Interrupts & Speculative Preemption (No Async Signal Handlers)
- External inputs (mouse/keyboard actions, device hotplug, timers, network messages, OS `SIGINT`/window-close events) **never** invoke asynchronous POSIX-style signal handlers mid-expression.
- Instead, external events enter strictly as typed payloads at explicit `YieldFrame` (`1`) and `RequestCapability` (`2`, `Dc 2616 "Request host capability"`) step boundaries (`WasmTraceEvent` in [`src/runtime/runtime.rs`](../../../runtime/runtime.rs)), so `(initialInputs, recordedTrace) -> outcome` remains **100% deterministic and replayable**.
- Because a pure `parScope` or frame-reducer step commits **zero** side effects until it yields, if a user cancels or types a superseding input while a heavy computation is running, the host supervisor can **preempt/abort** the uncommitted pure step at deterministic V2 compute-quota checkpoints without corrupting state.

### 11.3 Cross-Job Synchronization via `Dc 2616 "Request host capability"` (`std/sync`)
- Each background `Job/<T>` (`expr &`) executes in its own isolated `DcWasmSession` linear memory (there is no shared mutable C/POSIX heap across jobs, and in-memory `pthread_mutex_t` spinlocks do not exist). Because the host suspends and resumes sessions transparently at `Dc 2616 "Request host capability"` boundaries, all `std/sync` operations are ordinary synchronous calls with zero `async`/`await` function coloring.
- Cross-job coordination uses `std/sync` capabilities mediated through `Dc 2616 "Request host capability"` (disallowed inside pure `parScope`):
  1. **Typed message `Channel/<T>` & `Job/<T>` coordination** (`send`, `recv`, `recvTimeout`, `$job.wait()?`, `$job.cancel()`, `wait $job`, `wait all`, and multi-source `select(...)`) for deadlock-free pipeline and actor communication.
  2. **Atomic compare-and-swap (CAS) & workspace/graph state transactions**.
  3. **Scoped host-leased value locks (`HostLock/<T>`)**: `$lock.withLock((T &mut val) => { ... })?` yields `RequestCapability` to lease the lock and receive the current serialized `T` in `WasmTraceEvent::CapabilityInteraction { response }`, and automatically commits the updated `T` + releases the lease when the closure exits (including via `?` early return), returning `error:deadlock` on self-reentrant or cyclic waits.
- **Standalone per-job trace replay**: Because both lease acquisition (returning `T`) and release are recorded as ordinary `CapabilityInteraction` request/response entries in that job's `WasmTraceEvent` trace, replaying a single job standalone simply feeds back its recorded `response` payloads without needing peer jobs running.

---

## 12. Testing: Inline `test ... in ... out ...` & Fault-Allowed `test { ... }` Blocks

EM3 supports two complementary levels of built-in tests:

1. **Inline single-routine contract tests (`test [label]\n in ... out ...`)**:
   - Inherited from StageL 3 / StageR 3 (`Dc 2206 "Begin routine test block"`..`Dc 2207 "End routine test block"`), placed at the top of an `fn` or `v/` body for concise input/output assertions (including `out fault` when testing expected traps).
2. **Module-level `test [label] { ... }` blocks (fault-allowed)**:
   - For multi-step integration tests, fixture setup, `try`/`catch`, `Drop`/`defer`, `parScope`, or testing across multiple helpers, a module may declare one or more top-level `test [label] { ... }` blocks (unambiguous with inline `test ... in ... out ...` because of the `{ ... }` block delimiter; `test` at module top level is reserved for this block form rather than bare trailing-block `test { ... }` calls).
   - **Contents**: A `test { ... }` block may contain `use` imports, local helper `struct`/`enum`/`fn`/`v/` declarations, and test routines (`fn test...(): void`, or `fn ...(): void throws E` where an uncaught error also fails the test).
   - **Faulting allowed & strictly isolated from production totality**:
     - Functions and statements inside `test { ... }` are explicitly `may_fault`: they may invoke `fault` (`Dc 2454 "Fault trap"`), `assert(...)`, `assertEq(...)`, `.unwrap()`, and `unwrapOr(...)` without `: Reason for fallback:` comments.
     - **One-way visibility boundary**: Code inside `test { ... }` can access both `pub` and file-private items of the enclosing module (enabling white-box testing of module internals). Production code outside `test { ... }` **cannot** reference or call any function, type, or binding declared inside a `test { ... }` block, and items inside `test { ... }` cannot be exported as `pub`.
     - **Preserved in `.ctbnodes`, stripped from production executables**: Like `Dc 1942 "Routine test suite"` (`Dc 2206 "Begin routine test block"`..`Dc 2207 "End routine test block"`), `test { ... }` blocks are preserved in `.ctbnodes` for lossless `Dc <-> .em3` round-tripping, and are omitted only when lowering to production `.WASM` / native executable output—compiled and executed exclusively by the test runner inside the deterministic `DcWasmSession` sandbox.
     - **Lossless Dc round-trip**: `test { ... }` blocks serialize via dedicated module-level test-block Token Dcs in [`categories/em.csv`](../../dcdata/data-src/categories/em.csv) so `Dc <-> .em3` round-trips preserve them without injecting them into production routines.

---

## 13. Tier 2 `code`/Macro Domain Layers (`std/table`, `std/math/sym`, `std/chart`, `std/draw`) & Out-of-Band Debug Symbols

1. **Spreadsheet & Relational Table Pipelines (`std/table`)**:
   - Built in Tier 2 EM3 atop nominal `struct`s, `r/{...}` closed record shapes, `.d.ts` `keyof`/`Pick`/`Omit` shape operators, Units of Measure, and trailing-block `code` macros (`Table/<Row>` and `sheet { ... }` reactive DAG column/cell formulas) with **zero** extra core grammar keywords, piping directly into `report` and `std/chart` and serializing as semantic Dc table frames (`s`).
2. **Wolfram-Style Symbolic Algebra & Term Rewriting (`std/math/sym`)**:
   - Built directly on homoiconic `code` (`sym { sin($x)^2 + cos($x)^2 }` and `rules { $pat => $replacement }` via `f { ... }` trailing `code` blocks), supporting algebraic simplification, symbolic differentiation/solving, unit-aware symbolic expressions, and deterministic rule-based term rewriting without altering numeric operator semantics in ordinary code.
3. **Declarative Charts & Vector Drawings (`std/chart` & `std/draw`)**:
   - Pure Tier 2 builders (`Chart`, `Plot`, `Drawing`) parameterized by typed data columns and `unit`-typed coordinates, emitting semantic Document Character chart and vector-drawing frames (`s`) rendered deterministically bit-for-bit across `Teletype`, `Videoterminal`, `Web`, `Raster`, `Vector`, and `Print` targets at the document's pin.
4. **Out-of-Band Graph Debug Symbols**:
   - Source spans, local binding names, original display casing, and deterministic compute-quota checkpoint-ordinal mappings are stored as **out-of-band graph metadata statements** attached to routine entities (mirroring `Dc 1942 "Routine test suite"` and `Dc 573 "Description"`), never inside content-addressed `Dc 2240 "Begin routine"`..`Dc 2241 "End routine"` value nodes—so stripping or regenerating debug symbols never alters routine node hashes, compilation caches, or execution behavior.
