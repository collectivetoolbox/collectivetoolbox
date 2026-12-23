# EM3 Domain DSL: Raku-Style Grammars & Regexes (`grammar`, `rx`)

See [`../em3.md`](../em3.md) for the core EM3 language specification.

EM3 incorporates Raku's composable `grammar` / `token` / `rule` / `regex` / `rx` architecture generalized from Unicode text to **all sequence-like types (`s`, `dcs`, `l/u8`, `view`/`cursor`, `l/T`, `seq/<T>`, `stream/<T>`) and graph `Node`s**:

1. **Brace-Delimited Syntax (`rx { ... }`, `grammar`, `token`, `rule`, `regex`) & Typed Match Ops**:
   - Patterns are always brace-delimited (`rx { ... }`, `token name { ... }`, `rule name { ... }`, `regex name { ... }`, `grammar Name [over Elem] { ... }`), never bare `/.../`, so pattern literals never collide with StageR `/var` value references, `l/T` slash types, or ` / ` division.
   - Matching uses typed `.parse(...)`, `.match(...)`, `subst(...)` (`Dc 607 "Pattern replacement"`), and infix `=~` / `!~` (strictly typed against the pattern's input domain without Raku's `~~` loose smartmatch coercions).
   - Inside pattern braces: `'...'` / `"..."` / `b"..."` / `@shorthand@` match literal atoms/sequences; `<[...]>` matches a character/element class and `<-[...]>` matches a negated character/element class; `*`, `+`, `?`, `** min..max` quantify (`Dc 603 "Pattern repetition"`); `|` performs Longest-Token Matching (LTM) alternation and `||` ordered first-match alternation (`Dc 602 "Pattern alternation"`); `&` performs conjunction (`Dc 601 "Pattern conjunction"`); `!` / `![...]` negates (`Dc 604 "Negated pattern"`); `<subrule>` / `<.silent>` invokes subrules (`Dc 605 "Subpattern match"`, with `<~~>` for `Dc 599 "Self reference"`); and `$<name>=...` binds named captures (`Dc 606 "Pattern capture"`).
2. **Direct `.Semantic:Pattern` Token Dc Lowering & Speakable VSO Parity**:
   - Every `rx` and `grammar` declaration lowers directly onto `Dc 594 "Syntax rule"` and `.Semantic:Pattern` (`Dc 599 "Self reference"`..`Dc 607 "Pattern replacement"` plus ratcheting, anchor, and stream-domain Dcs).
   - `@EM3Syntax(Speakable)` (and `Flexible`) exposes 1-to-1 lowercase VSO verbs inside `rx do ... end` and `grammar name [over elem] do ... end` (`token`/`rule`/`regex <name> [returns <type>] do ... [action do ... end] end`, `alt` `|`, `firstalt` `||`, `bothpat` `&`, `notpat` `!`, `optpat` `?`, `zeromore` `*`, `onemore` `+`, `repeat min max` `** min..max`, `sepby` `%`, `subrule` `<name>`, `silentsub` `<.name>`, `selfrule` `<~~>`, `capture <name> <pat> par` `$<name>=...`, `capvar <name>` `$<name>`, `matchvar` `$/`, `charclass ... par` `<[...]>`, `negcharclass ... par` `<-[...]>`, `anychar` `.`, `startline` `^`, `endline` `$`) emitting the **exact same** `.Semantic:Pattern` Token Dc stream.
3. **Parameterized Stream Domains (`grammar Name [over Elem]`)**:
   - **`over dc` (default, matching `s` and `dcs`)**:
     - Resolves `<equiv>` equivalence relationships and `Dc 608 "Dc general category"` via the shared Dc syntax resolver by default (`<digit>`, `<alpha>`, `<ws>`, `@260@`), with `:exact` opting into raw bit-for-bit `DcChar` code comparison when needed.
     - `.` (`Dc 600 "Wildcard pattern"`) and frame patterns `@[ ... ]` respect balanced Dc syntactic frames (`Dc 260 "Begin literal value"`..`Dc 261 "End literal value"`, `Dc 203 "Begin encapsulated binary data"`..`Dc 204 "End encapsulated binary data"`) so wildcards never tear multi-Dc frames mid-token.
   - **`over u8` (matching `l/u8`, `view`, and `cursor`)**:
     - Matches `b"..."` byte runs, byte literals (`0x89_u8`), byte classes (`<[0x00..0x7F]>`), and fixed-width binary subrules (`<u16le>`, `<u32be>`, `<u64le>`).
     - Supports sub-byte bit-field subrules (`<u4>`, `<bits(n)>`, MSB-first network bit order by default with explicit `<bitsLe(n)>` variants) and length-prefixed slice subrules (`<bytes($len)>`, yielding a zero-copy `view` / `l/u8` slice); `over u8` stays byte-addressed by default, requiring sub-byte bit runs to re-align to an 8-bit byte boundary before ordinary byte/slice subrules or rule end (a compile-time error when static bit widths are not `0 mod 8`).
   - **`over T` (matching `l/T`, `seq/<T>`, and single-pass `stream/<T>` for any `T`)**:
     - Matches `Eq` values, StageR/EM3 structural `match` patterns (`?[Foo($f) if $f.val > 0]`), and nested element properties.
   - **`over Node` (typed graph path & subgraph grammars)**:
     - Edge-step patterns (`-- pred -> <targetRule>` and `<- pred -- <sourceRule>`) compose with `*`, `+`, `?`, `|`, and `&` to express structured graph queries.
     - Kleene `*` / `+` closures over `Node` edges automatically track visited `(node_id, rule_id)` pairs along the active branch so cyclic graphs always terminate deterministically.
   - **Compile-time `:sigspace` (`rule` vs. `token`) check**:
     - `token` (ratcheted `:ratchet`, no implicit whitespace) is valid on **every** `over T`.
     - `rule` (ratcheted `:ratchet` + `:sigspace`, inserting `<.ws>` at pattern whitespace) provides built-in `<ws>` only on `over dc` (`s` / `dcs`); using `rule` in a grammar `over u8`, `over T`, or `over Node` without defining `token ws` in that grammar is a **compile-time error**.
     - `regex` opts into backtracking within the deterministic StageR/WASM compute quota.
4. **Static Typing via Inline `: Ret` + `make` & Monomorphized Raku `Actions`, Plus Streaming Release**:
   - **Inline typed payloads**: Rules may declare a static payload type (`rule pair: (s, i64) { $<k>=<ident> '=' $<v>=<intLit> { make ($<k>.str(), $<v>.val()); } }`).
   - **Decoupled monomorphized `Actions`**: A single grammar can also be paired with multiple separate action classes (`KeyValGrammar.parse($text, actions: AstActions())`, `actions: LintActions()`) whose action methods declare concrete static return types—monomorphized into StageR 3 with **zero `Any` boxing**.
   - **Streaming prefix release & explicit `maxRecordLen` unfinished-unit bounds**: When parsing a sliding-window `view`/`cursor` or single-pass `stream/<T>` using ratcheted `token`/`rule` and an `actions:` reducer (without retaining the root raw `Match` slice or memoizing via `seq/<T>`), committed prefix chunks are released incrementally so total working memory is bounded by **`O(chunk size + maximum unfinished record/capture size + active rule recursion depth + reducer-owned state)`** (configuring `maxRecordLen:` returns a structured recoverable `error` whenever an unfinished unit exceeds the configured cap rather than growing memory unboundedly).
