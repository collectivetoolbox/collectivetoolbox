# EM3 Normative Operator Precedence, Associativity, & Disambiguation Reference

See [`./em3.md`](./em3.md) for the core EM3 language specification, [`./dsl/grammar.md`](./dsl/grammar.md) for `rx` / `grammar` pattern rules, and [`./dsl/selectors.md`](./dsl/selectors.md) for `sel { ... }` / `.$(...)` tree selectors.

Because EM3 unifies C/Rust-style infix/postfix expressions, shell pipelines and redirections, StageR 3 Polish-prefix VSO, and Speakable natural-language VSO in a single grammar without modal block wrappers, **spacing vs. tight attachment**, **operator precedence**, and **associativity** are strictly normative across all profiles.

---

## 1. Lexical Spacing vs. Tight Attachment Invariant

Before precedence parsing begins, the lexer separates **tightly attached tokens** (no intervening whitespace) from **whitespace-delimited binary/prefix/postfix operators**:

| Tight Form (No Space) | Spaced Form (Whitespace Required) | Disambiguation Rule |
| :--- | :--- | :--- |
| `$obj.field`, `$obj.m()`, `$obj.@u73@top` | `"a" . "b"` | Tight `.` + identifier-start atom is member/UFCS access (`12.34d` requires `[0-9]` after `.`); spaced ` . ` is `concat` |
| `$tree.$(VBox > Button)` | `"$(expr)"` (inside `"..."`) | Tight `.$(...)` on an expression is `Flexible` selector sugar; `"$(...)"` occurs only directly inside double-quoted literals (e.g. `"$($tree.$(VBox > Button))"` interpolates) |
| `expr?`, `expr!`, `$seq[$i]!?`, `$seq[$i]??` | `? expr` (`Flexible` 1-op prefix) | Tight postfix `?` (`Dc 2459 "Propagate error or absence operator"`) and `!` bind at Level 3; spaced `!` is disallowed (`!$cond` is tight prefix boolean `not`) |
| `-2_i32`, `-2147483648_i32`, `-$x` | `$a - $b`, `$a -? $b`, `$a -! $b` | Tight `-` before digits lexes as a single signed integer literal (`i32::MIN` valid directly); tight `-$x` is unary negation; spaced `-` is binary subtraction |
| `Box/<T>`, `fn/<T>(...)`, `f64/<Meter>` | `$a < $b`, `$a > $b`, `$a / $b` | Tight `/<...>` opens generic/unit arguments; relational `<` / `>` and division `/` require spaces |
| `Foo\|Bar`, `A&B` (type positions) | `$a \| $b`, `stmt &` | Tight `\|` / `&` (and multi-line `A \| B` / `A & B` in unambiguous type contexts) form alternative/conjoined types; expression pipe ` \| ` and trailing background ` &` require whitespace |
| `\|?>...<?`, `\|@>...<?` | `$a \| $b` | Tight `\|?>` / `\|@>` open dedented multi-line template / raw-Dc blocks; spaced ` \| ` is stream pipe |
| `verb, arg` (statement head) | `f($a, $b)`, `[1, 2]` | Tight `verb, ` (or `verb,- ` in Speakable) enters single-line Shell mode **only** in statement-head / pipeline-stage command position, never inside `(...)` / `[...]` separators |
| `echo' ($a +? 1)` | `echo 'literal'`, `$a \|' $b` | Tight `verb'` flips one shell command's arguments to Code mode; spaced `'...'` is a plain string; `\|'`, `^'`, `&'`, `~'` are bitwise operators |
| `` `{ ... } `` | `` `word ``, `` $`verb `` | `` `{ `` opens a homoiconic `code` quasi-quote; tight `` ` `` + `[A-Za-z]` resolves one token in the pinned `Lang_*` Speakable vocabulary |

---

## 2. Value Expression & Statement Precedence Table (Highest `1` to Lowest `18`)

Operators at lower-numbered levels bind **tighter** than higher-numbered levels:

| Level | Category | Syntax (`Strict` & `Flexible` / `Speakable`) | Associativity | Typing & Disambiguation Notes |
| :---: | :--- | :--- | :--- | :--- |
| **1** | Primary atoms, literals, & delimited blocks | `$x`, `&x`, `&mut x`, `&!x`, `$~x`, `/x`, `var x`, `that`, `$_`, `$%`, `$!`, Speakable pronouns (`I`, `we`, `za`, `zapre`, `they`, `thepre`, `cet`, `cel`, `oneself`, `ex`, `rel`, `such`, `unknown`), literals (`17_u32`, `-2_i32`, `"..."`, `'...'`, `dcs"..."`, `b"..."`, `dc'a'`, `[spelled] string ... strend`, `[spelled] multinoun ... par`, `disi ... diyend`), `?>...<?` / `\|?>...<?`, `@>...<?` / `\|@>...<?`, `` `{ ... } ``, `` `word ``, `(expr)`, `(a, b)`, `[...]`, `r/[...]`, `if`/`elif`/`else`, `iif(...)`, `match`, `try`/`catch`, `loop`, `parScope`, `reason { ... }`, `seq`/`stream`/`l/`/`r/ from ...` | Primary (self-delimited) | Standalone `(expr)` without `,` is grouping (or `Flexible` Lisp S-expression `(verb a b)`), never a 1-tuple (`(a,)` is a 1-tuple, `()` is unit) |
| **2** | Tight member, call, index, slice, selector, & trailing `code` block | `Type::item` (`inscope`), `$x.field` (`field`), `$x.method(...)` (`callon`), `$fn(...)` (`call`), `f { ... }`, `$x[$k]`, `$x[$a..$b]`, `$x.$(...)`, `$x.to()`, `$x.to/<T>()` | Left-to-right | `$obj.arr[0]` == `($obj.arr)[0]`; `f($x) { body }` passes `` `{ body } `` as trailing `code` parameter; tight `.` accepts any identifier-start atom (`$obj.@u73@top`) |
| **3** | Tight postfix unwrap (`?`) & compile-time proof (`!`) | `expr?`, `expr!` | Left-to-right | Binds immediately to the Level 1–2 postfix chain: `$xs[0]?` == `($xs[0])?`; `$f($x)? . $g($y)?` == `($f($x)?) . ($g($y)?)`; `$seq[$i]!?` proves bounds (`!`) then propagates `E` (`?`) |
| **4** | Exponentiation | `a ^ b`, `a ^? b`, `a ^! b` (`pow`, `powku`, `powsu`) | **Right-to-left** | `2_int ^ 3_int ^ 2_int` == `2_int ^ (3_int ^ 2_int)`; **unparenthesized unary prefix on the LHS of `^` (`-2_i32 ^ 2`, `-$x ^ 2`) is a compile-time syntax error**—write `(-2_i32) ^ 2` or `-(2_i32 ^ 2)` explicitly |
| **5** | Unary prefix & fixed-arity prefix keywords/constructors | `-$x` (`neg`), `!$c` (`not`), `~' $x` (`bitnot`), `~$x` (`unquote`), `~...$xs` (`splice`), `consume $tx`, `&x`, `&mut x`, `&!x`, `&!mut x`; `Flexible`/`Speakable` 1-op `? e`, `ku e`, `su e`, `tua e`, `tuku e`, `conv T e`, `conku T e`, `tuno e`, `tunoku e`, `quote e`, `listfrom[ku] e`, `dictfrom[ku] e`, plus Speakable 1-op (`opp`, `manner`, `almost`, `most`, `least`, prepositions & temporal/causal obliques) and 2-op (`count`, `nth`/`enth`, `measure`, `amount`, `between`, `more`, `less`, `equally`) | **Right-to-left** | `-$x` on non-literal expressions returns `result/<i*, error>` (`(-$x)?` / `(-$x)!`); `!$a && $b` == `(!$a) && $b`; fixed-operand prefix keywords open **zero** `par` levels of their own |
| **6** | Multiplicative | `a * b`, `a *? b`, `a *! b`, `a / b`, `a /? b`, `a /! b`, `a % b`, `a %? b`, `a %! b` | Left-to-right | `$a +? $b *? $c` == `$a +? ($b *? $c)`; bare `$a / $b` on signed integers always returns `result/<i*, error>` (type-stable) |
| **7** | Additive & string/Dc concatenation | `a + b`, `a +? b`, `a +! b`, `a - b`, `a -? b`, `a -! b`, spaced `a . b` | Left-to-right | `$a + $b?` == `$a + ($b?)` (add raw `result` + unwrapped `$b?` -> type error unless `$a +? $b?`); `"a" . "b" . "c"` == `("a" . "b") . "c"` |
| **8** | Bitwise AND | `a &' b` (`bitand`) | Left-to-right | Bit shifts (`shl`/`shlku`/`shlsu`, `shr`/`shrku`/`shrsu`, `rotl`, `rotr`) are named verbs/UFCS methods rather than `<<`/`>>` so `/<...>` generics and `>` never collide; `~' $a &' $b` == `(~' $a) &' $b` |
| **9** | Bitwise XOR | `a ^' b` (`bitxor`) | Left-to-right | `$a &' $b ^' $c` == `($a &' $b) ^' $c` |
| **10** | Bitwise OR | `a \|' b` (`bitor`) | Left-to-right | `($a &' $b) \|' ($a ^' $b)`; distinct from `a \| b` stream pipe via trailing `'` |
| **11** | Range & sequence-interval constructors | `a..b`, `a..=b`, `a..` (`range`, `rangeinc`, `rangefrom`); `from seeds ... [end]`, `...^ end` (`seqfrom`) | **Non-associative** | `0_u64..($n +? 1)` == `0_u64..(($n +? 1))` (`+$` binds before `..`); chaining `a..b..c` is a syntax error |
| **12** | Relational, equality, & pattern match | `a < b`, `a <= b`, `a > b`, `a >= b`, `a == b`, `a != b`, `a =~ pat`, `a !~ pat` (`lt`, `le`, `gt`, `ge`, `eq`, `ne`, `patmatch`, `patmiss`) | **Non-associative** | `$a +! 1 < $b` == `($a +! 1) < $b`; chaining `$a < $b < $c` or `$a == $b == $c` is a compile-time error (write `$a < $b && $b < $c`) |
| **13** | Short-circuit boolean AND | `a && b` (`and`) | Left-to-right | LHS must be `bool`; RHS is `bool` or bottom `never` (`$upper && return "HI!"`) |
| **14** | Short-circuit boolean OR | `a \|\| b` (`or`) | Left-to-right | `$c1 && $c2 \|\| $c3` == `($c1 && $c2) \|\| $c3`; LHS `bool`, RHS `bool` or `never` |
| **15** | Unparenthesized prefix command / VSO stage | `cmd arg1 arg2` (`Shell` / `Flexible` / `Speakable`) | Stage-scoped | Forms a single pipeline/statement stage (`formatGreeting $wholeFileParameter false \| upper`); disallowed in `Strict 3.0` code mode outside `,,,`..`'''` and `speakable { ... }` |
| **16** | Stream pipeline | `a \| b`, `a pipe b` | Left-to-right | `$x \| transform($arg)? \| save()?` evaluates stage-by-stage left-to-right: `(($x \| (transform($arg)?)) \| (save()?))` |
| **17** | Stream redirection & anonymous graph `Node` persistence | `cmd <- src` (`refrom`), `val -> dst` (`writue`), `val ->, path` / `val ->,- path`, postfix `val :>` / `val :>?` (`tuno` / `tunoku`) | Left-to-right | Binds looser than `\|` so `gen() \| fmt() -> "out.txt"` writes the pipeline's output to `"out.txt"`. Binary `->` **always** requires a RHS expression/path, so `$val ->\n $dst` wraps safely across lines and can never silently parse as `$val :>` |
| **18** | Assignment, declaration binding, & statement-level background job | `$place = expr`, `&mut place = expr`, `const`/`let`/`reconst`/`relet` `... = expr`; outermost trailing `cmd &`, `(expr &)`, `let [T] $~r = expr &` (`tucon`) | `=` Right-to-left; `&` outermost statement | `$x -> $path &` == `($x -> $path) &`; `let s $~r = cmd &` == `(let s $~r = cmd) &`; mutating assignment `$place = expr &` is rejected because isolated-memory `Job`s cannot mutate caller stack slots |

---

## 3. Type-Expression Precedence Table (Highest `T1` to Lowest `T4`)

Inside type positions (`const TYPE $x`, parameter types, `: Ret`, `/<...>`, `alias` / `brand` / `opaque` RHS), type operators bind as follows:

| Level | Category | Type Syntax | Associativity | Disambiguation Examples |
| :---: | :--- | :--- | :--- | :--- |
| **T1** | Primary & tight generic / array / field-lookup suffixes | `u32`, `s`, `_` / `any`, `"lit"`, `(T)`, `(A, B)`, `r/{...}`, `pic"..."`, `Box/<T>`, `f64/<Meter / Second ^ 2>`, `T[]`, `T[N]`, `T["field"]` | Left-to-right | `u32[][4]` is a 4-element fixed array of `u32[]` lists; `Foo\|Bar[]` == `Foo \| (Bar[])` (`[]` binds tighter than `&` and `\|`) |
| **T2** | Structural key operator | `keyof T` | Prefix (Right-to-left) | `keyof A & B` == `(keyof A) & B` |
| **T3** | Conjoined-constraint types (`Dc 300 "Type union"`) | `A&B`, `A & B`, `both a b` | Left-to-right | Binds **tighter** than `\|` (product before sum): `A & B \| C` == `(A & B) \| C` |
| **T4** | Alternative types (`Dc 516 "Type intersection"`) & `fn(...)` | `A\|B`, `A \| B`, `either a b`; `fn(...): R [throws E] [impure with ...] [noalloc] [halts]` | `\|` Left-to-right; `fn` right-associative return | Leading `\|` is disallowed. Inside `fn(A): R throws E1\|E2`, `E1\|E2` binds to `throws`; wrap `(fn(A): R) \| NoneType` in parentheses when forming a union of function types |

---

## 4. Sub-Grammar Precedence (`rx` / `grammar` & `sel`)

1. **Pattern DSL (`rx { ... }`, `grammar { ... }` — [`./dsl/grammar.md`](./dsl/grammar.md))**:
   - **P1 (Atoms & groups)**: `'lit'`, `"lit"`, `b"..."`, `@shorthand@`, `.`, `^`, `$`, `<[charclass]>`, `<subrule>`, `<.silent>`, `<~~>`, `[ ... ]` non-capturing group.
   - **P2 (Capture binding & prefix negation)**: `$<name>=<atom>`, `!<atom>`, `![...]`.
   - **P3 (Postfix quantifiers & separator)**: `<atom>*`, `<atom>+`, `<atom>?`, `<atom> ** min..max`, `<elem>+ % <sep>`.
   - **P4 (Sequence concatenation)**: `<p1> <p2> <p3>` (left-to-right).
   - **P5 (Conjunction — `Dc 601 "Pattern conjunction"`)**: `<p1> & <p2>` (left-to-right).
   - **P6 (Longest-Token Matching alternation — `Dc 602 "Pattern alternation"`)**: `<p1> | <p2>` (symmetric LTM).
   - **P7 (Ordered first-match alternation)**: `<p1> || <p2>` (left-to-right).
2. **Dc Tree Selector DSL (`sel { ... }`, `.$(...)` — [`./dsl/selectors.md`](./dsl/selectors.md))**:
   - **S1 (Compound node filters)**: `FrameName`, `@2203@`, `:has(...)`, `:not(...)`, `[where <EM3 boolean expr>]` attached to the same selector step.
   - **S2 (Hierarchical combinators)**: Direct child `A > B` (`selchi`), adjacent sibling `A + B` (`nextsib`), following sibling `A ~ B` (`sibafter`), descendant `A B` (`descend`) — evaluated left-to-right along the tree path.
   - **S3 (Selector union)**: `sel1, sel2` (document-order union of matched spans).

---

## 5. Speakable & Polish-Prefix Binding Rules (`par`, Zero-`par` Prefix Ops, `pipe`, `voc`, `stop`)

In `SpeakableOnly 3.0`, `Speakable 3.0`, and `Flexible 3.0` Polish-prefix expressions, precedence ambiguity is eliminated structurally rather than via implicit multi-level arity lookahead:

| Construct Class | Opens a `par` Level? | Closing / Binding Rule | Example |
| :--- | :---: | :--- | :--- |
| Noun sigils & 1-token noun determiners (`var`, `ref`, `mut`, `secref`, `secmut`, `convar`, `noun`, `semword`, `plural`, `singular`, `the`, `indef`, `kind`, `this`, `yon`, `portion`, `every`, `all`) | **No (`0`)** | Binds strictly to the immediately following identifier/noun expression | `var x`, `noun Ronald`, `yon plural door` |
| Adverbal semantic modifiers (`fact`, `hyp`, `act`, `quest`, `imp`, `please`, `dont`, `lets`, `not`, `might`, `can`, `may`, `should`, `must`, `would`, `doing`, `did`, `done`, `will`, `about-to`, `right-now`, `back`, `passive`, `incho`) | **No (`0`)** | Chains right-associatively $M_1(M_2(\dots V(\text{args})\dots))$ before a single Verb and ends when that Verb's arguments close | `is fact dipre noun Foobar handbook par good stop` (`1` `par` closes inner `is`) |
| Fixed-operand prefix operators & role constructors (`ku`, `su`, `?`, `neg`, `not`, `bitnot`, `tua`, `tuku`, `tuno`, `tunoku`, `tucon`, `quote`, `unquote`, `splice`, `consume`, `listfrom[ku]`, `dictfrom[ku]`, `opp`, `manner`, `almost`, `most`, `least`, 1-op prepositions/subordinators; 2-op `conv T e`, `conku T e`, `field o f`, `mutfield o f`, `inscope s i`, `arg k v`, `count n N`, `nth`/`enth n N`, `measure n U`, `amount m S`, `between X Y`, `more P Y`, `less P Y`, `equally P Y`) | **No (`0`)** | Consumes 1 (or 2) self-delimited `<expr>` operand(s) (`<expr>` = atom, `par`-closed call, `do ... end` for `quote`, or `foreach ... do ... end` for `listfrom*`/`dictfrom*`) | `ku su get var seq var i par` needs **only one** `par` (`get`); `is Alice almost equally tall Bob stop` needs **`0`** `par`s |
| Nested variadic prefix calls, semantic constructors, & spans (`addku`, `call`, `callon`, `is`, `of`, `union`, `anyof`, `list`, `dict`, `newtup`, `mutat*`, `gen`, `[spelled] multinoun`, variadic Talon-inspired `caps`/`case*`) | **Yes (`1` each)** | **Must** be closed explicitly by `par` (or `par daun` / `par daun dato`) before `stop`, `do`, `then`, `end`, `endinterp`, `pipe`, `voc`, or outer arguments | `return addku mulku var a 2 par var b par stop`; `is of I water par good stop` |
| Outermost statement Function / Verb / keyword (`let`, `const`, `set*`, `return`, `throw`, top-level `logout`, or top-level prose Verb) | Outermost `1` | Closed by `stop` / `.` / `;` (or split once by `voc` / `,` into the vocative slot before `stop`; before `pipe`, any multi-token prefix call closes with `par`) | `is did meet par good voc of I friend stop`; `imp say well-wish, dear-friend.` |

---

## 6. Worked Disambiguation Examples

1. **Checked arithmetic precedence**:
   `$a +? $b *? $c` -> `$a +? ($b *? $c)` (Level 6 `*?` before Level 7 `+?`).
2. **Postfix `?` vs. binary `+`**:
   `$a + $b?` -> `$a + ($b?)` (Level 3 postfix `?` unwraps `$b` first; `$a + ($b?)` then produces `result/<T, error>`, requiring `($a + $b?)?` or `$a +? $b?` to unwrap the addition).
3. **Negative literal vs. exponentiation**:
   `-2_i32 ^ 2` -> **compile-time syntax error** (Level 4 rejects unparenthesized unary `-` on the LHS of `^`; write `(-2_i32) ^? 2` for `+4` or `-((2_i32 ^? 2))?` for `-4`).
4. **Postfix `?` across string concatenation**:
   `$f($x)? . $g($y)?` -> `(($f($x))?) . (($g($y))?)` (Level 2 call -> Level 3 `?` -> Level 7 spaced ` . `).
5. **Pipelines with per-stage `?`**:
   `$x | transform($arg)? | save()?` -> `(($x | ((transform($arg))?)) | ((save())?))` (Level 2/3 evaluates `transform(..., $arg)?` at each stage in Level 16 left-to-right pipeline order).
6. **Redirection + background job spawn**:
   `$x -> $path &` -> `($x -> $path) &` (Level 17 `->` forms the redirected command/expression, which Level 18 outermost `&` spawns as a background `Job/<File, error>`).
7. **Line-wrapped `->` vs. anonymous node `:>`**:
   ```text
   $value ->
       $destination
   ```
   Always parses as `$value -> $destination` (Level 17 binary `->` requires a RHS operand across newlines), whereas persisting an anonymous live-graph `Node` uses explicit postfix `$value :>?` (`tunoku var value`).
8. **Two-axis fallible `seq` indexing**:
   `$fallibleSeq[$i]!?` -> `(($fallibleSeq[$i])!) ?` (Level 2 `[$i]` produces `result/<option/<T>, E>`, Level 3 `!` statically discharges the `option` bounds layer to `result/<T, E>`, and chained Level 3 `?` propagates `E` at runtime to yield `T`).
