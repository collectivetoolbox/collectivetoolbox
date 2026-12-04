# EM3 Specification (`f658` `.em3`)

**Implementation Status**: `In Progress` (Design Specification & Fixture Only)
- **Implemented**: Format registration (`FormatId::Em3` `f658` `.em3`) and design showcase fixture ([`src/formats/stagel/fixtures/em3/input.em3`](../fixtures/em3/input.em3)).
- **Pending Work**:
  - Allocate EM3-specific Token Dcs in [`categories/em.csv`](../../dcdata/data-src/categories/em.csv) for constructs not already covered by StageR 3 / `.EL` / `.Semantic` Dcs (closures, OOP class/interface metadata, `Job<T>` spawning, `&!` secret zeroization scopes, and `@EM3Syntax(...)` profile headers).
  - Implement the EM3 lexer, unified VSO/expression/shell parser, static type/totality/`goto`-CFG/secret-borrow validator, and EM3 -> StageR 3 transpiler in StageR 3 (`src/formats/dcdata/data-src/impls/`).
  - Implement typed closure defunctionalization (`{ fn_id: u32, env_ptr: u32 }` + `br_table` / `return_call` dispatchers), closed-world Value/CoW OOP lowering, `pc`-loop `goto` lowering, compile-time `t { ... }` semantic Dc emission, and `SpawnTask` capability wiring for `expr &` -> `Job<T>`.
  - Add cross-backend conformance tests (`EM3 -> StageR 3 -> StageL 3 -> WASM`, `StageR 3 -> Rust`, and `StageR 3 -> JS`).

---

## 1. Role in the Language Stack & Lowering Architecture

EM3 (`f658` `.em3`) is the full daily-use programming, scripting, UI-authoring, and semantic VSO language built atop [StageR 3 (`sr3.md`)](./sr3.md) and [StageL 3 (`sl3.md`)](./sl3.md):

1. **Transpiled to StageR 3 in StageR 3**: Every EM3 construct lowers deterministically to strictly total StageR 3 routines, nominal `struct`/`enum` value types, and explicit `result`/`option` control flow via a transpiler written in StageR 3 (`impls/`). Resolved high-level semantic Dc constructs are preserved until target selection so native backends (Rust, JS) can emit idiomatic target constructs directly when semantics match, while always having a complete StageR 3 fallback path.
2. **Whole-File Routine & CLI Argument Mapping**:
   - An `.em3` file declares an executable routine named after the file (rather than only passive declarations), with an optional leading parameter list, return type, and checked `throws` clause before `use` imports and body statements:
     ```text
     #!/usr/bin/env em3
     @EM3Syntax(Default 3.0)
     (
         s $wholeFileParameter = "baz"
         s $fooBarParameter = "qux"
         ...s $multipleStrings = ["a", "b"]
     ): s throws Throwable|error
     ```
   - Because EM3 identifiers are ASCII case-insensitive, CLI flags such as `--foo-bar-parameter=123` normalize by stripping `-` (`foobarparameter`) to match `$fooBarParameter` directly with zero ambiguity; boolean flags (`--upper`) pass `true`, and remaining positional arguments bind in order (feeding `...T $rest` slurpy parameters when declared).

---

## 2. Unified Lexical & Grammatical Disambiguation Rules

EM3 unifies C/PHP/Rust-style expressions, shell-style pipelines/calls, StageR 3 Polish-prefix VSO, and Speakable natural-language VSO inside a **single unambiguous grammar** without modal block wrappers:

### 2.1 Case-Insensitivity (Speech & StageR Alignment)
- **All keywords, built-in types, numeric suffixes, and user-defined identifiers are ASCII case-insensitive** (`Let` == `let`, `CONST U32 FIVE = 5_U32` == `const u32 five = 5_u32`, `Foo` == `foo`).
- This matches human speech (where capitalization is unpronounced in `@EM3Syntax(Speakable)` / inline spoken VSO) as well as StageL 3 / StageR 3, while original authored display casing is preserved on `Dc 574 "Programmatic identifier"` graph metadata.

### 2.2 Noun Sigils vs. Bare Verbs, Types, and `cmd,` Shell Escapes
- **Mandatory noun sigils on value reads**: Referencing a variable or parameter **always** uses a noun sigil:
  - `$x`: value / copy-on-write reference
  - `&x`: borrowed non-copying reference
  - `&!x`: borrowed non-copying secret reference
  - `/x` or `TYPE/x`: StageR-style value reference
  - `var x` or `var TYPE var x`: Speakable noun sigil (`var` is exclusively a sigil word, never an alias for `let`)
- **Bare words are never implicit variables or implicit bareword strings**: Every unsigiled identifier (`formatGreeting`, `truncRem`, `ls`, `Foo`, `VBox`, `let`, `if`) resolves statically as a verb/routine, type/constructor, or keyword:
  - `ls` or `readCaptured` invokes a 0-arg routine; `$ls` or `/ls` references that routine as a first-class function value without calling it.
  - Parenthesized calls (`formatGreeting("Some Name", false)`, `formatGreeting(name: "x", upper: false)`), prefix/shell calls (`formatGreeting $wholeFileParameter true`, `formatGreeting --name="x" --upper`), StageR VSO calls (`truncRem i32/a i32/b`), and Speakable VSO (`Let var i32 var a 0_i32.`) coexist without ambiguity.
- **Explicit `cmd,` and `->,` shell bare-string escape hatch**:
  - General unquoted bareword strings are omitted so `v/s/foo ...; mkdir foo bar` is never ambiguous.
  - Attaching `,` immediately after a command verb (`mkdir, subdir` or `mkdir,subdir`) or output redirection operator (`->, example.txt`) switches **that single command's arguments** (or redirect path) into shell bare-string mode up to the end of the line or the next unquoted shell operator (`;`, `|`, `&&`, `||`, `&`, `->`, `<-`). Inside `cmd,` / `->,`, `.` is treated as an ordinary filename character (`example.txt`), never a statement terminator.

### 2.3 Whitespace-Delimited Binary Operators vs. Tight Tokens
Requiring whitespace around binary symbolic operators separates expression operators from tight type, sigil, member, and terminator tokens at the lexer level:

| Spelling | Spacing | Meaning |
| :--- | :--- | :--- |
| `"a" . "b"` | Spaced ` . ` | String concatenation (`(s, s) -> s` / `(dcs, dcs) -> dcs`) |
| `expr.` | Attached trailing `.` | Sentence / statement terminator (equivalent to `;`) |
| `Foo\|Bar`, `Foo&Bar` | Tight `\|`, `&` | Alternative type (`Dc 516 "Type intersection"` — either `Foo` or `Bar`), combined-constraint type (`Dc 300 "Type union"` — satisfies both `Foo` and `Bar`) |
| `a \| b` | Spaced ` \| ` | Stream pipe (feeds `a`'s return value into `b`) |
| `a && b`, `a \|\| b` | Spaced | Short-circuit boolean AND / OR (`b`/`bool` operands **only**) |
| `a \|' b`, `a ^' b`, `a &' b`, `~' a` | `'`-suffixed | Bitwise OR (`bitOr`), XOR (`bitXor`), AND (`bitAnd`), and unary NOT (`bitNot`) |
| `a ^ b` | Spaced ` ^ ` | Exponentiation |
| `a + b`, `a - b`, `a * b`, `a / b`, `a % b` | Spaced | Arithmetic (`int` `+`/`-`/`*` -> `int`; fixed-width -> `result/T`) |
| `a +? b`, `a -? b`, `a *? b`, `a /? b`, `a %? b` | Spaced, `?`-suffixed | Checked arithmetic unwrapping `ok` and propagating `err` (`Dc 2459 "Propagate error or absence operator"`) |
| `-$x`, `!$cond` | Tight prefix | Unary negation (`neg`), boolean NOT (`not`) |
| `r/<K, V>` | Tight `/<...>` | Parameterized ordered map type (never collides with spaced `<` / `>`) |
| `a < b`, `a > b`, `a <= b`, `a >= b`, `a == b`, `a != b` | Spaced | Relational and equality comparisons |
| `$obj->field`, `Type::item` | Tight `->`, `::` | Member/property access and static/associated item access (distinct from spaced StageR `::` block/list closers) |
| `cmd <- src`, `val -> dst` | Spaced ` <- `, ` -> ` | Input and output file/node redirection (`->, path` for bareword path) |
| `val ->` | Trailing spaced ` ->` | Anonymous graph `Node` creation (before `.`, `;`, `}`, or `\n`) |
| `call &` | Trailing spaced ` &` | Spawn isolated background job returning `Job<T>` (before `.`, `;`, `}`, or `\n`) |

### 2.4 Statement Terminators, Delimiter Newlines, & Comments
- **Statement boundaries**: `.`, `;`, or an unescaped newline (once all open `(`, `[`, `{` delimiters and pending prefix/infix operand arities are satisfied) terminates a statement. As in StageL/StageR, `.` and `;` do **not** suppress a block's final value.
- **Newlines inside `(...)` and `[...]`**: Inside parameter lists, call argument lists, list literals, and map literals, a newline after a complete item is equivalent to `,` (because binary `-` requires spaces `$a - $b` while unary negation is tight `-$b`, `f(\n $a \n -$b \n)` is unambiguously two arguments).
- **Comments vs. doc comments**:
  - Line 1 `#!/usr/bin/env em3` shebang is ignored.
  - `// ...` and `/* ... */` are non-documentation source comments.
  - `# ...` and start-of-line `: ...` (colon followed by whitespace/EOL) are documentation comments: when immediately preceding a declaration with no blank line, they attach as `Dc 573 "Description"` metadata; when separated by a blank line, they stand as section prose.

---

## 3. Bindings, Mutability, Shadowing (`relet`), and Copy/Secret Sigils

1. **Immutable bindings (`const` & bare `name = expr`)**:
   - `const [TYPE] $name = expr` or shorthand `name = expr` (unsigiled LHS without `let`/`dim`) declares an immutable constant in the current scope.
2. **Mutable bindings (`let` / `dim`) & strict mutation (`$name = expr`)**:
   - `let [TYPE] $name = expr` (or `dim`, or typed `TYPE $name = expr` / `TYPE/name = expr`) declares a mutable local variable. Uninitialized `let TYPE/name.` must be definitely assigned on all paths before any read.
   - `$name = expr` (or StageR `set /name expr`) **only** mutates an already-declared mutable variable while preserving its static type; assigning to an undeclared or `const` name is a compile-time error.
3. **Explicit shadowing (`relet` / `reconst`)**:
   - Accidental shadowing of an in-scope identifier with `let` or `const` is a compile-time error.
   - `relet` (mutable) and `reconst` (immutable) explicitly shadow an existing binding in scope and may bind a different static type.
4. **Copy (`$`), Borrow (`&`), and Secret (`&!`) Enforcement**:
   - Copy and secret invariants are checked statically at **both** declaration and read sites:
     - Variables declared with `$` (`let $x = ...`) allow implicit value copies when read via `$x`, and can also be borrowed without copying via `&x`.
     - Variables declared with `&` (`let &buf = ...`) forbid implicit copies: reading `$buf` is a compile-time error; callers must borrow via `&buf` unless explicitly cloning.
     - Variables declared with `&!` (`let &!secret = ...`) mark sensitive data: `$secret` copies are rejected at compile time, escaping into heap closures or persistent graph nodes is rejected, and the compiler emits deterministic in-memory zeroization on **every** exit path from the declaring block (normal completion, `return`, `?` propagation, and `goto`).

---

## 4. Types, Maps (`r/`), First-Class Closures, & Value/CoW OOP

### 4.1 Explicit Parameter Types & DWIM Type Aliases
- **Explicit parameter types everywhere**: Every `fn`, `v/`, class method, `__construct`, and `=>` arrow closure requires explicit types on **all** parameters (`__construct(u32 $val)`, `(u32 $x): Node => ...`), keeping typechecking modular and single-pass in StageR 3 without whole-program Hindley-Milner unification. Local bindings (`x = ...`, `let $x = ...`) infer their type from their initializer when unannotated.
- **Canonical DWIM aliases**: `b` and `bool` tokenize to `f1424` (`Boolean`); `l/T` and `T[]` tokenize to StageL immutable list (`Dc 2576 "StageL list type"`); `let` and `dim` tokenize to `Dc 2198 "Declare mutable binding"`; `17_u32` and `u32:17` produce identical typed integer literals.
- **Routine header rule for `v/`**: In any `v/...` declaration or type, the token immediately following `v/` is **always** the return type (`v/s/formatGreeting = ...`, `v/i32/remStep ...`, anonymous `v/void u32/x :: ...`, and function type `v/R[A, B]`), never an untyped function name.

### 4.2 Maps, Closed Record Shapes (`r/`), & JSON-Style Literals
- **Dynamic ordered maps (`r/<K, V>`)**: Lower to `Dc 559 "Begin key-value array (ordered)"`..`Dc 560 "End key-value array"`.
- **Closed literal-keyed record shapes (`r/{k1: T1, k2: T2}`)**: Restrict permitted keys and per-key value types at compile time, lowering directly to StageR nominal `struct`s.
- **Map literals (`=>` and `: `) & empty map (`r/[]`)**:
  - Non-empty map/record literals accept either `key => val` or JSON-style `key: val` (`:` followed by whitespace, where `key` is an expression such as `"name"`, `1_u32`, or `$k`; StageR `u32:7` literals have no space after `:`).
  - C's `cond ? a : b` ternary operator is intentionally omitted (use `if ($cond) { $a } else { $b }` or `if $cond $a $b`) so `?` is exclusively error propagation and `:` inside `[ ... ]` is unambiguous.
  - `[]` denotes an empty list (`l/T`); `r/[]` denotes an empty map (`r/<K, V>`).

### 4.3 Sum/Alternative Types (`A|B`), Conjoined-Constraint Types (`A&B`), & First-Class Closures
- **Alternative types (`Foo|Bar`, tokenized as `Dc 516 "Type intersection"` — intensional intersection of properties, i.e. either `Foo` or `Bar` satisfies the type)**: Lower to compiler-synthesized StageR tagged `enum`s with type-narrowing `match` / `is` checks.
- **Conjoined-constraint types (`A&B`, tokenized as `Dc 300 "Type union"` — intensional union of constraints, i.e. both `A` and `B` apply simultaneously)**: Combine `interface` requirements and `r/{...}` record shapes (combining disjoint concrete single-inheritance classes reduces to `never` `f1426`).
- **First-class closures**: Arrow functions `(T $x): R => { ... }` and `/fnName` / `$fnName` references lower via typed defunctionalization to StageR `{ fn_id: u32, env_ptr: u32 }` records + per-signature `br_table` / `return_call` dispatchers (preserving constant-stack tail calls).

### 4.4 Value / Copy-on-Write Classes (`class`, `extends`, `implements`)
- **Value/CoW instance semantics**: Assigning `let Foo $b = $a` copies logically (`$` copies on mutation; `&Foo` borrows/mutates the caller's variable in place). Lowering to StageR 3 represents instances as immutable `struct`/`enum` values updated via StageR `with` (and mutating methods thread updated `$this` back to the caller), requiring **no** cyclic heap garbage collector and preventing spooky action-at-a-distance aliasing.
- **Properties & getters/setters**: Outside a class's own methods, `$obj->val` dispatches to `getVal()` / `setVal(...)` when present; inside the class's own methods (`__construct`, `getVal`), `$this->val` accesses the backing field directly. Static dynamic property reflection (`$obj->$var`) is disallowed.
- **Constructors & inheritance**: `__construct(...)` initializes `$this` (`void` return); `new Foo(...)` and `Foo(...)` are equivalent. Closed-world `extends` (single class inheritance with `$super`) and `implements` (multiple interfaces) lower to StageR tagged `enum`s and static/table method dispatchers.

---

## 5. Unified Checked Errors (`throws E` == `result/<T, E>`) & Total Math

EM3 unifies exceptions and `Result` values into a single, statically checked mechanism that lowers 1-to-1 to total StageR 3:

1. **`throws E` is type-signature sugar for `result/<T, E>`**:
   - `fn f(...): T throws E` has the exact type `result/<T, E>` (where StageR's `result/T` is `result/<T, error>`).
   - `throw Ex()` constructs and early-returns `err(Ex())`; `return val` in a `throws` routine wraps `ok(val)`.
   - **Standard library purity**: `std/*` modules never use `Throwable` classes—they use pure `result/T` and `option/T` exclusively (`*StageLInternal` symbols and `fault` remain banned in EM3 just as in StageR 3).
2. **Mandatory visible call-site handling**:
   - Calling any routine returning `result/<T, E>` / `throws E` or `option/T` **never** unwinds invisibly: callers must propagate explicitly with trailing `?` (or `try`), handle with `catch` / `match` / `unwrapOr` (with required rationale comment), or bind the `result` value (in non-`s` routines, unused `result` values are compile errors).
3. **Total infix arithmetic (`+` vs. `+?`)**:
   - Arbitrary-precision `int` `+`, `-`, and `*` are infallible (`-> int`); `int` `/` and `%` return `result/int` (`error:divisionByZero`).
   - Fixed-width integer (`u8`..`u128`, `i32`..`i128`) infix `+`, `-`, `*`, `/`, `%` evaluate to `result/T` (matching StageR `add`, `sub`, `mul`, `div`, `mod`), while `+?`, `-?`, `*?`, `/?`, `%?` unwrap `ok` and propagate `err` inline (`$super->getVal() *? 2_u32`). Intentional modular `2^width` arithmetic uses explicit `wrapAdd`, `wrapSub`, and `wrapMul`.

---

## 6. Templates, Return Streams, `goto`, Tasks, & `t { ... }` Localization

1. **Strings & `?>...<?` Templates**:
   - EM3 uses `\` escapes (`\n`, `\r`, `\t`, `\\`, `\"`, `\xHH`) uniformly across `"..."` and `b"..."` everywhere in `.em3` files (deliberately omitting StageR's `/` escapes so filepaths and URLs never double slashes).
   - `"..."` interpolates `{{expr}}` and closed Dcts `@shorthand@` tokens (`@@` for literal `@`); `'...'` is a raw uninterpolated literal.
   - Only `?>` switches from code to literal template output and `<?` switches back to code (`}}` in code mode never enters template mode). Inside `?>...<?`, only `{{expr}}` and `@shorthand@` are active.
2. **Unified Return-Stream Output (No Separate `stdout`)**:
   - Consistent with Dc document evaluation, a routine's output **is** its return value—there is no separate ambient `stdout` buffer.
   - In routines (and whole-file scripts) returning `s`, uncaptured `s`/renderable expressions (`ls`, `"abc"`, `new VBox(...)`, `?>...<?`) append/stream directly into the routine's returned `s` value (and `a | b` pipes `a`'s return stream into `b`).
   - In routines returning **any non-`s` type** (`u32`, `b`, `void`, `Foo`, etc.), uncaptured non-`void` expressions and `?>...<?` blocks are **compile-time errors** (preventing accidental return-stream pollution and silently ignored errors).
3. **Scope-Safe Intra-Routine `goto` & Labels (`makeFile:`, `10:`)**:
   - Named (`makeFile:`) and BASIC-style integer (`10:`) statement labels with `goto <label>` are scoped strictly within a single routine and lowered by the EM3 -> StageR 3 transpiler into a `let u32/pc` + `while true { match /pc ... }` state machine.
   - Jumping forward past a binding's initialization to a point where that binding may be read uninitialized is a compile-time error, and jumping out of any block holding `&!` secrets executes deterministic zeroization on that jump edge.
   - POSIX `[ $cond ]` test brackets do not exist (`&&` and `||` require `b`/`bool` directly; fallible commands chain with `?`, e.g. `mkdir, subdir?; cd, subdir?`).
4. **Background Jobs (`&`, `$%`, `$!`)**:
   - Trailing `expr &` spawns an isolated runtime and renderer process via a `Dc 2616 "Request host capability"` (`SpawnTask`) request, immediately returning a typed `Job<T>` handle while updating script-local `$%` (job handle/ID) and capability-recorded `$!` (task/process identifier) so execution traces remain deterministically replayable.
5. **Compile-Time `t { ... }` Semantic Localization**:
   - `t { Do logout. }` / `t { Let var i32 5_i32. }` parses and validates its body as quoted EM3/Speakable syntax at **compile time**, supports type-safe splicing of enclosing lexical variables, and emits compact semantic Dcs directly into the compiled graph node for locale-specific rendering without invoking an EM3 text parser at runtime.
