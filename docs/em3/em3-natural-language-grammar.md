# EM3 Natural-Language & Speakable Grammar Specification

See [`em3.md`](./em3.md) (especially Sections 1.0, 2.1–2.5, 4.2b, 6.2–6.3, 7, and 9.3), [`em3-operator-precedence.md`](./em3-operator-precedence.md), [`dsl/datalog.md`](./dsl/datalog.md), and [`libraries/time-and-finance.md`](./libraries/time-and-finance.md) for the core EM3 (`f658` `.em3`) language specification.

**Status**: `In Progress` (Normative Grammar & Semantic Architecture — Pending Tier 2 Implementation & Approved Short Dc / System-Block Lexicon Population)

---

## 0. Architectural Unification: One Language for Programs & Daily Speech

EM3 (`@EM3Syntax(Speakable 3.0 [Lang_*])`, `@EM3Syntax(SpeakableOnly 3.0 [Lang_*])`, `@EM3Syntax(Flexible 3.0)`, `@EM3Syntax(Strict 3.0)`, `speakable { ... }`, `t { ... }`, `reason [(&view)] { ... }`, `---`, `verb,-`, and `` `word `` / `semword <word>`) unifies algorithmic programming, UI localization, and everyday human communication into **one single Token Dc model and prefix VSO grammar**, allowing speakers and authors to discuss algorithms, domain facts, and everyday events seamlessly in daily speech without colliding with programming constructs:

1. **Four Pinned Grammatical Categories (`Noun`, `Function`, `Verb`, & `Adverbal Modifier`)**:
   - Rather than collapsing every callable word into an undifferentiated programming routine or guessing mood from argument count, the `@pin(...)` + `Lang_*` graph vocabulary assigns every semantic vocabulary entry a deterministic grammatical category (independent of return type or arity):

     | Lexical Category | Semantic & Grammatical Role | Framing & Invocation Rule | Examples |
     | :--- | :--- | :--- | :--- |
     | **Noun** | Denotes an entity, pronoun, clausal pro-form, variable/unknown, or quality (*"something that is X"*) | Atomic primary (or modified by 0-`par` determiners / `is ... par` refinement) | `water`, `handbook`, `zell`, `good`, `I`, `we`, `za`, `zapre`, `zathe`, `they`, `thepre`, `theythe`, `so`, `sopre`, `sothe`, `ket`, `kel`, `themself`, `ex`, `unknown` |
     | **Function** | **Applicative** operation: constructs a semantic value/reference, computes a result, or performs a programmatic `void` operation | Invoked bare (no tense/mood modifiers); closes with `par` when nested (`is`, `of`, `union`, `intersect`, `exclusion`, `anyof`, routines) or consumes fixed operands with `0` `par`s (`count`, `nth`/`enth`, prepositions, comparatives) | `is` (in noun slots), `of`, `union`, `intersect`, `exclusion`, `anyof`, `add`, `addku`, `let`, `set`, user `fn`/`fun` routines (invoked in Speakable via `call <fn> ... par`) |
     | **Verb** | **Predicative** clause head: describes an action, experience, state, or relationship (never executes host code directly) | **Declarative general present by default** with explicit subject in Arg 1 (`see I you.`, `defend I good.`); modified by 0-`par` adverbal modifiers; closes with `stop`/`.` at top level or `par` when nested | `see`, `meet`, `defend`, `open`, `logout`, `say`, `believe`, `deny`, `know`, `sorrow`, `rejoice`, `want`, `enjoy`, `exist`, `have`, `own`, `subtype`, `instance`, `same`, `imply`, `make`, `cause` |
     | **Adverbal Modifier** (*adverbal verb*) | Modifies a **Verb**'s clause interpretation, mood, modality, polarity, tense/aspect, or voice | Zero-`par` (`0` extra `par` levels); chains right-associatively $M_1(M_2(\dots V(\text{args})\dots))$ immediately before a Verb | `fact`, `hyp`, `act`, `quest`, `imp`, `please`, `dont`, `lets`, `not`, `might`, `can`, `may`, `should`, `must`, `would`, `doing`, `did`, `done`, `will`, `about-to`, `right-now`, `back`, `passive`, `incho` |

   - **Clean separation of describing, instructing, and invoking code**:
     - `delete noun Alice document.` / `did logout noun Alice.` — **declarative semantic Verb** asserting an event (`Arg 1` = subject `Alice`; non-executing).
     - `imp delete document.` / `imp logout.` — **imperative semantic Verb** (`imp` converts the declarative Verb into a directive speech act or localized UI label inside `t { Imp logout. }`, **never** executing host operations).
     - `call delete var document par.` / `call logout par.` (or `logout()` in Code mode) — **programmatic Function invocation** calling an active in-scope `fn delete($document)` / `fn logout()` routine.
   - **Concept-level lexemes do not map 1-to-1 onto English polysemy or synonym sets**: Each semantic vocabulary entry denotes a specific graph concept rather than inheriting all English senses of its `Lang_En` spelling—for instance, **`good`** means *high-quality / favorable / effective* (opposite of *bad*, **not** moral opposite of *evil*), **`child`** denotes *offspring / ancestry* (not age), and **`place`** denotes an *identifiable location or institution* (`of wismem place par` = school / GLAM institution, which remains the same `place` if it relocates)—so `Defend I good.` is grammatical and means defending that which is high-quality/effective rather than moral *"defending goodness"* or adverbial *"defending well"* (which uses `manner good`).
2. **Arity-Independent Hierarchical VSO Framing (`em3.md` Section 2.4)**:
   - Parsing never consults a Verb's or Function's arity to find where a nested expression ends:
     - Outermost statement calls close `1` level at `.` / `;` / `stop`—or optionally via explicit `par` (`depth: 1 -> 0`, elided on unprefixed outermost calls by canonical `std/formats/em3::formatTokens`, as in `call logout par.` -> `call logout.`) followed by `.` / `;` / `stop` (or split `1` level at post-sentence vocative `voc` / `,` or stream `pipe`).
     - Every nested variadic Verb or Function call (`is`, `of`, `union`, `intersect`, `exclusion`, `anyof`, `call`, `callon`, `list`, `dict`, `newtup`, `[spelled] multinoun ... par`) closes explicitly with `par` (or `par daun` / `par daun dato`).
     - Zero-`par` adverbal modifiers, 1-token noun sigils/determiners (`var`/`ref`/`mut`, `noun`, `semword`, `num`, `plural`/`singular`/`anynum`, `the`, `na`, `kind`, `this`, `yon`, `portion`, `every`, `all`, plus suffix `<daun|dato|za|they|so> aby <k>`), and fixed-1-or-2-operand prefix constructors (`quote`, `count`, `nth`/`enth`, `measure`, `amount`, `opp`, `manner`, `more`, `less`, `equally`, `almost`, `most`, `least`, prepositions, and temporal/causal obliques) consume a fixed number of self-delimited `<expr>` operands and open **`0` `par` levels** of their own.
3. **Three Explicit Evaluation Contexts (Zero Hidden Ambient Discourse RAM)**:
   - Statements in EM3 **always evaluate to their consequence**—never self-quoting programming statements like `let u32 var tick 1 stop` into inert sentences:
     1. **Ordinary code execution (including `: out s` routines)**: Programming Functions and declarations (`let`, `set`, `if ... do ... end`, `addku`, `call`) execute normally (`void`, `u32`, etc.). Unquoted natural-language semantic-Verb clauses (`did meet I noun Ronald.`, `imp logout.`) are **statically checked** across lexical recognition, grammatical admissibility, and semantic admissibility, evaluate any embedded programming sub-expressions left-to-right **once** (lifting the evaluated values into the reified `code` proposition bound to 1-statement-back lexical **`that`** so reading `that` never re-runs side effects; embedding **effectful** sub-expressions—either `impure` host operations or outer `&mut`/variable mutations—inside an unquoted semantic-Verb sentence, such as `say Alice (echo "abc" -> "./foo")?`, is **a compile-time error in `Strict 3.0`** and emits a **warning in `Flexible` / `Speakable` / `SpeakableOnly`** with an interactive `"Do you really want to...?"` confirmation prompt in REPLs), and lower the outer semantic Verb itself at runtime to **`void` `nop` (`Dc 2455 "No-op"`)**—incurring **zero** ambient discourse-graph allocation in RAM and remaining valid inside `pure`, `conststack`, `halts`, and `noalloc` routines when pure.
     2. **Explicit semantic prose quotation & AST quotation (`t { ... }` & `quote` / `` `{ ... } ``)**: Emitting or storing unlowered locale-independent semantic Dc prose (`s`) uses **`t { ... }`** (Speakable `t do ... end`, `fn t(code &ast): s`)—including inside `: out s` routines (`yield t { ... };` in `Strict 3.0`) and template interpolations `?>{{ t { Did meet I noun Ronald. } }}<?`—which, just like **`quote <expr>`** (`quote do ... end` / `` `{ ... } ``), **performs zero runtime execution** of verbs or calls inside its body (evaluating only explicit `~$expr` / `unquote` splices).
     3. **Explicit scoped "computing with facts" & open-world `Truth` (`reason [(&view)] { ... }` / `reason [over ref view] do ... end`)**: Backed by EM3's Datalog `derive`/`query` engine ([`dsl/datalog.md`](./dsl/datalog.md)), a `reason` block allocates a deterministic local in-memory fact arena for its lexical scope (querying the immutable admission `@pin(...)` snapshot by default so `reason` stays `pure`, or accepting an explicit immutable `GraphView` `&view` from `sessionGraphView()`): asserted declarative clauses (`did open noun Bob the door.`) and explicit negated assertions (`not did open noun Alice the door.`) populate distinct positive and negative local evidence, `imply hyp <P> par hyp <Q> par.` registers local derivation rules, content `quest` clauses return deterministic binding lists/tuples, and **polar `quest` clauses evaluate independent `(pos, neg)` evidence bits to 4-valued `enum Truth { Supported, Refuted, Unknown, Conflicting }`** (where explicit `not P` swaps `(pos, neg) -> (neg, pos)`, forward `imply hyp P par hyp Q par.` propagates positive support whenever `P` has `pos == 1` without principle-of-explosion or implicit contraposition, `.isSupported(): bool` checks uncontested `Supported` `(1, 0)`, `.hasSupport(): bool` checks `Supported | Conflicting` `pos == 1`, and `.hasConflict(): bool` checks `Conflicting` `(1, 1)`, never conflating open-world ignorance `Unknown` `(0, 0)` with `Refuted` `(0, 1)`).

---

## 1. Speech Acts, Directives, Interrogatives, Sub-Clauses, & Quotation

1. **Declarative Clauses (Default on Semantic Verbs)**:
   - Unmarked semantic Verbs express **declarative general/stative/habitual present** with the subject in `Arg 1`:
     - `see I you.` (*"I see you."*)
     - `defend I good.` (*"I defend that which is good."*)
     - `open noun Alice the door.` (*"Alice opens the door."*)
2. **Imperative, Prohibitive, & Cohortative Directives (`imp`, `please`, `dont`, `lets`)**:
   - Four 0-`par` adverbal mood modifiers convert a declarative Verb into a directive with an **omitted addressee/cohortative subject**:
     - **`imp`**: Direct 2nd-person imperative (`imp open the door.`, `imp say well-wish, dear-friend.`, `imp leave.`).
     - **`please`**: Polite 2nd-person imperative request (`please open the door.`, decomposing to imperative force + politeness metadata).
     - **`dont`**: Prohibitive / negative 2nd-person imperative (`dont open the door.`, `dont talk to themself.` — single contraction-free word in `SpeakableOnly 3.0`, avoiding collision with `do ... end` and boolean `not` `Dc 2532 "Boolean NOT"`).
     - **`lets`**: 1st-person inclusive cohortative (*"Let's..."*: `lets leave.`, `lets open the door.` — avoiding collision with `let` `Dc 2198 "Declare mutable binding"`).
3. **Interrogative Clauses (`quest` + Algebraic/Query Unknowns `var x` / `ex` vs. `unknown`)**:
   - Because `?` (`ku`) is reserved across all profiles for `Dc 2459 "Propagate error or absence operator"` (and banned in `SpeakableOnly 3.0`), **every** question clause begins with the 0-`par` adverbal modifier **`quest`** (terminated normally by `.` / `;` / `stop`):
     - **Polar (yes/no) questions** (zero unbound query unknowns in the `quest` clause):
       - `quest did open noun Bob the door.` (*"Did Bob open the door?"*)
       - `quest did open var x the door.` when `$x` (`var x`) is an **already-bound** variable in scope (*"Did `$x` open the door?"*).
       - `quest did open is unknown person par the door.` using existential **`unknown`** (`Dc 8 "Unknown value"`, *"Did someone [an unspecified person] open the door?"* — `unknown` asserts/queries existence without asking to identify who).
     - **Content (`wh-`) questions** (solving for one or more unbound unknowns in situ in VSO argument or oblique slots, unified with algebraic `sym` and `reason`/Datalog variables):
       - Use **`ex`** (1-word Speakable pronoun shorthand for a fresh queried unknown `$x` scoped to the `quest`) or an explicitly declared **uninitialized `let [Type] $x;` (`let [Type] var x stop`, or `relet` to shadow an outer `$x`)** when solving for multiple named unknowns (`var x`, `var y`):
         - *What* (entity identity): `quest is ket ex.` (*"What is this?"*)
         - *Who* (agent/person identity): `quest did open is ex person par the door.` (*"Who opened the door?"*)
         - *Whose* (possessor identity): `quest is ket of is ex person par book par.` (*"Whose book is this?"*)
         - *Where* (static location & motion goal): `quest is noun Bob at is ex place par.` / `quest doing go noun Bob to is ex place par.` (*"Where is Bob?"* / *"Where is Bob going?"*)
         - *How many* (cardinality): `quest have noun Alice count ex book.` (*"How many books does Alice have?"*)
         - *What kind of* (taxonomic subtype): `quest subtype ket is ex kind animal par.` / `quest is ket is ex kind animal par.` (*"What kind of animal is this?"*)
         - *How* (manner): `quest did walk noun Alice manner ex.` (*"How did Alice walk?"*)
4. **Semantically Transparent Sub-Clauses (`fact`, `hyp`, `act`) vs. Semantically Isolated Quotation (`quote`) — Freeing `to`**:
   - Embedded clauses split cleanly between **semantically isolated quotation** (`quote`) and **semantically transparent sub-clauses** (`fact`, `hyp`, `act`), retiring `to` as a clause nounifier so **`to` is 100% free for the directional/dative preposition *"to"*** (`.to()` conversion remains `tua`/`tuku`):
     - **1-operand 0-`par` `quote <expr>` (semantically isolated literal / direct speech / `code` AST)**:
       - `quote` consumes strictly **1** self-delimited `<expr>`—either a multi-statement `do ... end` block (`quote do ... end`, 1-to-1 with `` `{ ... } ``) or a single `par`-closed clause (`quote imp open the door par`, needing only that clause's `1` `par` even in Arg 1!).
       - Because `quote` produces a **semantically isolated** utterance/AST value (`code`), deictic pronouns (`I`, `you`), imperatives (`imp`), questions (`quest`), and programmatic variables inside `quote` are isolated from the outer scope (preserving the quoted speaker's own deictic center and illocutionary force unless explicitly spliced via `unquote` / `~$x`), while 3rd-person non-pronoun NP spans inside `quote` still enter the linear `za*`/`they*` syntactic antecedent stream in surface order (subject to Section 5.1's non-entailing semantic-accessibility check) so listeners never have to maintain a mental stack across a quoted clause:
         - **Direct speech**: `did say noun Alice quote imp open the door par.` (*"Alice said, 'Open the door!'"*); `did say noun Alice quote did open I the door par.` (*"Alice said, 'I [= Alice] opened the door.'"*).
     - **Zero-`par` adverbal `fact`, `hyp`, & `act` (semantically transparent embedded sub-clauses)**:
       - Modify a nested Verb clause (`1` `par` closes the embedded Verb; explicit subject in `Arg 1`) while keeping outer variables (`$x` / `var x`) and outer speaker deictics (`I`, `you`) **live in the enclosing scope without unquoting**:
         1. **`fact`** (*factive* — presupposes/entails the embedded proposition): used for propositional subject/object reification (`is fact dipre noun Foobar handbook par good.` = *"The fact that Foobar is a handbook is good."* — `1` `par`!), factive cognition (`know noun Alice fact did open noun Bob the door par.`), and 2-place emotive factive Verbs (`sorrow noun Alice fact did leave noun Bob par.`, `rejoice noun Alice fact did back go noun Bob par.`).
         2. **`hyp`** (*non-factive / hypothetical* — mentions an unasserted proposition *"that / whether"* without entailing it): used for doxastic belief (`believe noun Alice hyp did open noun Bob the door par.`), negative attitude/denial (`deny noun Alice hyp did open noun Bob the door par.`), **indirect** speech (`did say noun Alice hyp did open I the door par.` where `I` = outer narrator!), open truth-value knowledge (`know noun Alice hyp did open is unknown person par the door par.` = *"Alice knows whether someone opened the door"*; `know noun Alice hyp quest did open is ex person par the door par.` = *"Alice knows who opened the door"*), and conditionals (`imply hyp ... par hyp ... par.`).
         3. **`act`** (*irrealis / eventive* — unrealized goal or directly witnessed event token): used for desideratives (`want noun Alice act open noun Bob the door par.` = *"Alice wants Bob to open the door"*; same-subject `want noun Alice act open themself the door par.`), experiential activity (`enjoy noun Alice act doing talk themself with noun Bob par.`), and direct event perception (`did see noun Alice act doing open noun Bob the door par.` vs. epistemic fact inference `did see noun Alice fact did open noun Bob the door par.`).

---

## 2. Compositional Verb Spine: Modality, Negation Scope, Tense/Aspect, Voice, & Conditionals

1. **Right-Associative Polish Composition & Exact Modal-Negation Scope**:
   - Every 0-`par` adverbal modifier $M$ acts as a right-associative unary operator over the remaining verb spine:
     $$[M_1 \; M_2 \; \dots \; M_k \; V \; \text{args}\dots] \equiv M_1(M_2(\dots(M_k(V(\text{args}\dots)))\dots))$$
   - Canonical slot ordering from outermost to innermost:
     `[clause/mood: fact|hyp|act | quest | imp|please|dont|lets] [modals & not...] [tense/aspect & not...] [voice/direction: passive|incho | back] <Verb>`
   - **Zero-ambiguity `not` scope**: Reusing `not` on Verbs/modifiers (disambiguated deterministically by pinned grammatical category from `Dc 2532 "Boolean NOT"` on `bool` expressions, opening `0` `par`s in both cases) makes modal-negation scope 100% transparent left-to-right rather than reproducing English's irregular scope inversions:
     - `must not open noun Bob the door.` $\equiv \Box_{\text{deontic}}(\neg \text{open})$ (*prohibition: Bob is obligated not to open the door*).
     - `not must open noun Bob the door.` $\equiv \neg(\Box_{\text{deontic}}(\text{open}))$ (*optionality: Bob is not required to open the door*).
     - `not may open noun Bob the door.` $\equiv \neg(\Diamond_{\text{permission}}(\text{open}))$ (*denial of permission*), vs. `may not open ...` $\equiv \Diamond_{\text{permission}}(\neg \text{open})$ (*permitted to abstain*).
     - `not can see stone anything.` $\equiv \neg(\Diamond_{\text{ability}}(\text{see}))$ (*inability: a stone cannot see anything*).
     - `should not open noun Bob the door.` $\equiv \Box_{\text{advisory}}(\neg \text{open})$ (*advisory against opening*).
     - `hyp not did open noun Bob the door par` keeps `hyp` *outside* `not` ($\text{hyp}(\neg \text{PAST}(\text{open}))$); placing `not` immediately before a 1-operand oblique Function (`did smile noun Alice not because fact did leave noun Bob par.`) negates just that oblique constituent.
   - **Core modal inventory**: **`might`** (epistemic possibility $\Diamond_{\text{epistemic}}$), **`can`** (dynamic intrinsic ability $\Diamond_{\text{ability}}$), **`may`** (deontic permission $\Diamond_{\text{permission}}$), **`should`** (advisory obligation $\Box_{\text{advisory}}$), **`must`** (strong deontic/epistemic obligation $\Box_{\text{deontic}}$), and **`would`** (counterfactual/conditional consequence).
2. **Tense, Aspect, & Aktionsart Modifiers**:
   - **Unmarked**: general, habitual, or stative present (`see I you.`, `have noun Alice book.`).
   - **`doing`**: ongoing progressive (`doing see I you.`).
   - **`did`**: bounded simple past (`did open noun Alice the door.`). **Direct epistemic-over-past composition**: *"Bob might have opened the door"* is written directly as **`might did open noun Bob the door.`** ($\Diamond_{\text{epistemic}}(\text{PAST}(\text{open}))$, without English's defective-modal `"have"` substitution).
   - **`done`**: true anterior / experiential perfect relative to a reference time (*"has [already] seen"*: `done see I that.`, pluperfect `did done see I that.`, future perfect `will done open noun Alice the door.`), keeping **`have`** 100% pure as the 2-place possession Verb!
   - **`will`**: predictive/scheduled future (`will open noun Alice the door.`).
   - **`about-to`**: prospective / intentional near-future (`about-to leave noun Alice.`).
   - **`right-now`**: immediate / urgent inceptive (`imp right-now leave.`, `right-now doing leave I.`).
   - **`back`**: restitutive / reditive return to a prior place or state (`did back go noun Bob to the house.`).
3. **Voice, Valency, Benefactives, & Causatives**:
   - **`passive`** (0-`par` adverbal modifier): promotes the patient to `Arg 1` subject, with optional 1-operand oblique agent **`by <agent>`** (`did passive see noun Bob by noun Alice.`).
   - **`incho`** (0-`par` adverbal modifier): spontaneous unaccusative/inchoative state-change without an external agent (`did incho open the door.` = *"The door opened [on its own]"*, preventing silent ergative slot-shifting on transitive `open`).
   - **Benefactive vs. autobenefactive (middle voice)**: expressed compositionally via 1-operand oblique **`for <beneficiary>`** vs. reflexive **`for themself`** (`did build noun Alice house for noun Bob.` vs. `did build noun Alice house for themself.`).
   - **Causative resultatives**: 3-place declarative Verb **`make <causer> <patient> <property>.`** (`did make noun Alice noun Bob happy.`, `did make noun Alice themself opp happy.`) and general event causative **`cause <causer> act <clause> par.`** (`did cause noun Alice act did fall the book par.`).
4. **Propositional Conditionals (`imply`) & Inter-Clausal Subordinators**:
   - **`imply hyp <protasis> par hyp <apodosis> par.`** (2-clause declarative Verb): expresses conditional implication (*"If $P$, $Q$"*: `imply hyp did open noun Bob the door par hyp did sound the alarm par.`; counterfactual adds `would` on `<apodosis>`: `imply hyp did open noun Bob the door par hyp would did sound the alarm par.`). Preserves protasis-first order, asserts neither $P$ nor $Q$ unconditionally, lowers directly to a Datalog rule inside `reason { ... }`, and never collides with imperative `if <bool> do ... end` (`Dc 2448 "If conditional"`).
   - **1-operand 0-`par` temporal, causal, & concessive oblique Functions** (attaching a `fact` / `hyp` / `act` sub-clause or temporal/nominal NP to a main Verb with `0` extra `par`s beyond any embedded Verb's `par`; see also Section 6.4):
     - **`because <clauseOrNP>`** & **`despite <clauseOrNP>`**: causal explanation vs. concessive counter-expectation (`did smile noun Alice because fact did back go noun Bob par.`, `did walk noun Alice despite the rain.`).
     - **`during <clauseOrTime>`**: cotemporal simultaneity (*"while / throughout"*, avoiding `while <bool> do ... end` `Dc 2449 "While loop"`).
     - **`since <clauseOrTime>`** & **`till <clauseOrTime>`**: durative starting boundary (*"since"*) vs. terminal boundary (*"until"*, avoiding `seqfrom ... until`).
     - **`prior-to <clauseOrTime>`** & **`after <clauseOrTime>`**: sequential temporal ordering (keeping `prior-to` distinct from `seqfrom ... before` and spatial `front-of`).

---

## 3. Dual-Role `is` & Specific Ontological / Copular Verbs

1. **Historical Dual Role of `is A B [C ...]` (Zero Grammatical Ambiguity)**:
   - **In an unmodified nested noun/argument slot (`is <Head> <Mod1> [<Mod2> ...] par`)**: acts as the variadic **NP-refinement Semantic Construction Function** returning `<Head>` qualified by `<Mod1>, <Mod2>, ...`—unifying apposition (`is noun Foobar handbook par` = *"the handbook Foobar"*), variable domain constraints (`is ex person par` = *"who"*, `is unknown person par` = *"someone"*), single & stacked attributive adjectives (`is the house big red par` = *"the big red house"*), adnominal spatial phrases (`is the person on the mount par`), and restrictive relative clauses (`is the person fact did bark of rel dog par daun`).
   - **At statement head or immediately after any 0-`par` adverbal modifier** (`is that good.`, `is daun noun Foobar handbook par good.`, `did is noun Alice happy.`, `will is noun Alice at here.`, `imp is kind.`, `quest is ket ex.`, `is fact dipre noun Foobar handbook par good.`): acts as the declarative **copular Verb** predicating properties, classifications, or locative states (`is noun Alice inside the house.`, `is noun Bob at here.`).
2. **Dedicated Declarative Verbs for Non-Conflatable Ontological Relations**:
   - **`exist <entity>.`** (1-place existence Verb — `is` always requires $\ge 2$ arguments so an omitted predicate never silently parses as existence).
   - **`have <possessor> <possessum>.`** / **`own <owner> <item>.`** (2-place stative possession vs. ownership Verbs, distinct from the adnominal possessive Function `of`).
   - **`subtype <subClass> <superClass>.`** (`Dc 587 "Is a subtype of"` taxonomic subsumption: `subtype dog animal.`).
   - **`instance <entity> <class>.`** (`Dc 586 "Is an instance of"` class instantiation/exemplification: `instance count 1 animal dog.` = *"One animal is a dog"*).
   - **`same <A> <B>.`** (`Dc 585 "Is equal to"` equative identity & exhaustive set enumeration: `same the count 4 season union spring summer autumn winter par.`).

---

## 4. Noun Phrases, Determiners, Numerals, Proper Names, Coordination, & Relative Clauses

1. **Zero-`par` Determiners, Singular Default, `na`, & Number-Neutral Demonstratives (`ket` / `kel`)**:
   - **Singular default & articles / specificity** (0-`par` 1-token noun modifiers): bare countable nouns default to **singular** (`door`, `handbook`) unless modified by an explicit number or quantifier determiner (`plural`, `count <n>`, `portion`, `all`, or indeterminate-number **`anynum`** when number underspecification is specifically intended; mass nouns like `water` remain uncountable via their ontological concept). **`the`** marks definite specific referents (`the door`, `the plural door`); **`na`** (etymology: truncated *"indef"* (*"in"*) + *"a"* -> *"ina"*, clipped to `na` to stay acoustically distinct from *"in a"*, and `"an"` backwards) marks a specific newly-introduced indefinite referent (`na dog`); **`kind`** marks generic species-level reference (`kind dog`).
   - **Demonstrative determiners vs. standalone pronouns (`ket` / `kel`)** (keeping **`that`** 100% dedicated to 1-statement-back lexical reference and avoiding homophony with `set`, `sel`, and `sell`):
     - **0-`par` adnominal determiners**: proximal **`this`** (`this door`, `this plural door` = *these doors*; OOP `$this` always carries `var this`) and distal **`yon`** (`yon door`, `yon plural door` = *those doors*).
     - **Standalone demonstrative pronouns**: proximal **`ket`** and distal **`kel`** (number-neutral, avoiding `cet`/`set` and `cel`/`sel`/`sell` collisions while accepting optional `plural ket` / `singular ket` and `plural kel` / `singular kel`; e.g., `is ket handbook.`, `quest is kel ex.`; the `Lang_En` semantic noun for *"cell"* is likewise spelled **`zell`** so it never collides with `sel` or `sell`).
2. **Collision-Free Quantifiers, Deterministic Left-to-Right Scope, Cardinals (`count`), Ordinals (`nth`/`enth`), & Elliptical `such`**:
   - **0-`par` quantifier determiners**: **`portion`** (unspecified nonzero mass/plural quantity *"some"*, avoiding `option` constructor `some` `Dc 2235 "Option some value"`), **`every`** (distributive per-individual), and **`all`** (universal/collective).
   - **Left-to-right quantifier & negation scope vs. bare-noun underspecification**: Explicit quantifiers (`every`, `all`, `na`, `count <n>`, `no-one`, `anyone`) and verb-spine `not` scope **strictly left-to-right in surface token order**—so `not see every person the dog.` means $\neg(\forall p.\,\text{see}(p, \text{the dog}))$ (*not everyone sees the dog*), `see no-one the dog.` means $\neg(\exists p.\,\text{see}(p, \text{the dog}))$ (*nobody sees the dog*), `see every person na dog.` means $\forall p\,\exists d.\,\text{see}(p, d)$, and reversing argument order via `passive` (`passive see na dog by every person.`) expresses $\exists d\,\forall p.\,\text{see}(p, d)$—whereas unmarked bare nouns (`see person dog.`) record genuine specificity/scope underspecification in semantic Dcs rather than silently fabricating a stronger logical commitment.
   - **Standalone indefinite & negative-polarity pronouns**: **`anything`**, **`nothing`**, **`anyone`**, **`no-one`** (avoiding dynamic type `any` `Dc 275 "Built-in type identifier: * (Object or any subtype)"` and `option` `none` `Dc 2234 "Option none value"`).
   - **Standalone elliptical count pro-noun**: **`such`** (*"one [of the contextually salient category]"*: `is of I house par the is such least big par.` = *"My house is the smallest one"*, avoiding ASR `"one"`/`1` homophony).
   - **Adnominal cardinals & 1-based ordinals** (2-operand 0-`par` prefix constructors, preventing VSO `<Verb> 2 dog` 2-arg vs. 1-arg ambiguity and accepting arbitrary numeric variables/expressions):
     - **`count <numExpr> <noun>`**: exact cardinal count (`the count 4 season`, `count var limit item`; suppresses redundant `plural`).
     - **`nth <numExpr> <noun>`** (or spoken vowel-spelled alias **`enth <numExpr> <noun>`**, avoiding `Ord` trait `ord`): **1-based** natural-language ordinal (`the nth 1 door` / `the enth 1 door` = *the first door*, `the nth var k item` = *the `$k`-th item* — explicitly 1-based, distinct from 0-based `get var xs 0 par` sequence indexing).
3. **Proper Names (`noun`, Initial-Capital Elision, & 4-Way Entity Anchoring), Coordination (`union` / `anyof`), & Relative Clauses (`rel`)**:
   - **Proper names & initial-capital `noun` elision**:
     - Across all profiles (including `Strict 3.0`), proper names may be written explicitly with 1-word **`noun <Word>`** (`0` `par`s: `noun Alice`, `noun Ronald`) or multi-word/foreign/keyword-escaped **`[spelled] multinoun ... par`** (`multinoun ada lovelace par`, `multinoun ada lovelace lit par par`, or character/Dc-exact `spelled multinoun ... disi uni ... diyend ... par`)—keeping non-unique human/place proper names distinct from scope-resolved `Dc 270 "Begin identifier"`..`Dc 271 "End identifier"` programmatic identifiers (`ident ... endident`).
     - **Contextually resolved initial-capital proper nouns (non-`Strict` profiles)**: In `Flexible` and `Speakable` (including `t { ... }` inside non-`Strict` files; disallowed in `Strict 3.0`, where `std/formats/em3::formatTokensStrict` rewrites scope-bound `Ronald` to `$ronald` and unbound names to `noun <Name>`), an **initial-capitalized word in a noun/argument or vocative slot** (excluding pronoun `I`, while clause-head verbs/modifiers like `Did leave Ronald.` and `t { Imp logout. }` still resolve normally despite sentence-initial capitalization) is parsed as a proper noun: if a matching binding `$ronald` is in lexical scope (`let $ronald = quote multinoun Ronald McDonald par; did leave Ronald.`, or `$ronald` bound to a graph `Node`/entity), `Ronald` resolves directly to `$ronald`; otherwise it produces an undetermined proper-name description (`noun Ronald`), while unknown **lowercase** barewords remain compile-time errors so typos (`did open Alice the dor.`) are caught.
     - **Four distinct semantic Dc representations & `reason` co-reference rules (`noun <Name>` vs. `the <N>`)**: Stored semantic Dcs distinguish (1) a reference anchored to a specific known graph entity Dc, (2) a scope- or discourse-bound referent (`$ronald`), (3) an undetermined proper-name description (*"an entity named 'Ronald'"*, never merging distinct entities named `"Ronald"` from the global `@pin` / `&view` graph), and (4) a metalinguistic string literal (`"Ronald"`). Inside a local `reason` block, definite **`the <N>`** (`the door`) resolves to the unique contextually salient `<N>` in the local discourse (introducing one local `<N>` referent on first definite mention when none is yet in scope, and flagging an ambiguity error if multiple distinct `<N>` referents are equally salient without qualification such as `the nth 1 door` or `za`); for **repeated undeclared `noun <Name>`** occurrences inside the same `reason` block (`did open noun Bob the door. quest did open noun Bob the door par`), **`Strict 3.0` rejects implicit co-reference across multiple undeclared `noun <Name>` occurrences as a compile-time error** (requiring an upfront binding or explicit `za` / `the` reference), whereas **`Flexible`, `Speakable`, and `SpeakableOnly` unify them to the same local discourse referent by default (unless `na` explicitly introduces a new referent) and emit a compiler warning** whenever two undeclared `noun <Name>` occurrences are unified without an upfront declaration.
   - **Variadic $n$-ary coordination & domain set operations**: **`union A B [C ...] par`** (conjunction / set union *"A, B, and C"*), **`intersect A B [C ...] par`** (common overlap / set intersection), **`exclusion Base Sub1 [Sub2 ...] par`** (domain/set subtraction *"Base excluding Sub1, ..."*, retiring 1-operand `except` so Code `exclusion($a, $b)` / `$a.exclusion($b)` and Speakable `exclusion every person noun Alice par` share one variadic grammar), and **`anyof A B [C ...] par`** (disjunction *"A, B, or C"*, avoiding short-circuit boolean `and`/`or` `Dc 2533 "Boolean AND"` / `Dc 2534 "Boolean OR"` and type `either` `Dc 516 "Type intersection"`), valid over NPs, mathematical `Set/<T>` / `FiniteSet/<T>` / `T[]` domains (`all uint where ...`), and (for `union` / `anyof`) `hyp`/`fact` sub-clauses.
   - **Restrictive relative clauses**: expressed directly via **`is <Head> fact|hyp <clause-with-rel> par`**, where bound pronoun **`rel`** refers to the innermost enclosing `is` head `<Head>` (analogous to `Dc 639 "This element"`), handling every relativized role in situ without wh-movement:
     - Subject: `is the person fact did open rel the door par daun` (*"the person who opened the door"*)
     - Object: `is the book fact did read noun Alice rel par daun` (*"the book that Alice read"*)
     - Oblique: `is the person fact did give noun Alice the book to rel par daun` (*"the person to whom Alice gave the book"*)
     - Possessor: `is the person fact did bark of rel dog par par daun` (*"the person whose dog barked"*)

---

## 5. Genderless & Animacy-Free Pronouns, `-pre`/`-the`/`aby` Token-Stream Obviation, Slot-Aware `themself`, & `of` Framing

1. **Personal, Obviative, Reflexive, & Reciprocal Pronoun Table** (zero grammatical gender or animacy):

   | Role | Singular / Base | Plural / Variants | Notes |
   | :--- | :--- | :--- | :--- |
   | **1st person** | `I` | `we`, `we-inc`, `we-ex` | `we-inc` includes addressee(s); `we-ex` excludes addressee(s) |
   | **2nd person** | `you` (`singular you`) | `plural you` | Addressee(s) |
   | **3rd proximate (`-1`)** | **`za`** (`za aby 1`) | **`they`** (`they aby 1`) | Most recent preceding 3rd-person non-pronoun NP span in the block (any animacy/gender; express gender/animacy via `is za person par` only when relevant) |
   | **3rd obviative (`-2`)** | **`zapre`** (`za aby 2`) | **`thepre`** (`they aby 2`) | 2nd preceding 3rd-person non-pronoun NP span back (matching `dipre` = `-2` ditto) |
   | **3rd further obviative (`-3` & `aby <k>`)** | **`zathe`** (`za aby 3`, `za aby <k>`) | **`theythe`** (`they aby 3`, `they aby <k>`) | 3rd (`-3`, from `za`/`they` + *third*, avoiding `"the the"` homophony) or $k$-th (`aby <k>`, $k \ge 1$, *"back by $k$"*) preceding 3rd-person non-pronoun NP span |
   | **Completed-clause pro-form (`-1`, `-2`, `-3`, `aby <k>`)** | **`so`**, **`sopre`**, **`sothe`** (`so aby <k>`) | — | Parallel completed-clause track (*"believes so / doing so"*): `so` (`-1`), `sopre` (`-2`), `sothe` (`-3`), or `so aby <k>` ($k \ge 1$) preceding **already-completed** semantic-Verb clause in the block |
   | **Slot-aware reflexive** | **`themself`** | **`themself`** | Invariant across person/number (single canonical form; `oneself` and `themselves` are not aliases): in non-subject slots (`Arg >= 2` & obliques), binds the current clause's `Arg 1` subject (including implicit addressee/cohortative of `imp`/`dont`/`lets`); in `Arg 1` of an embedded transparent sub-clause (`want Alice act open themself the door par.`), binds the immediately enclosing clause's `Arg 1` subject (`themself` in root `Arg 1` is a compile error) |
   | **Reciprocal** | — | **`each-other`** | Clause-mate mutual action (`did see plural friend each-other.`) |

   - **Normative token-stream NP-span & completed-clause antecedent algorithm (three parallel tracks, zero hidden LRU state, zero stored link churn)**:
     - Within each lexical `{ ... }` / `do ... end` block (persisting linearly across sentences, including across `quote` / `` `{ ... } `` spans so listeners never need extra working memory to skip over a quoted clause), `za` / `zapre` / `zathe` / `za aby <k>` (singular entity track), `they` / `thepre` / `theythe` / `they aby <k>` (plural entity track), and `so` / `sopre` / `sothe` / `so aby <k>` (completed-clause track) resolve statically by scanning **backward** along their respective independent tracks:
       1. **Arguments, obliques, & possessors all enter the entity tracks in surface order**: Subjects, direct objects, prepositional obliques, and possessors enter `za*` (singular) or `they*` (plural) left-to-right (`did give noun Alice [1] the book [2] to noun Bob [3]. did thank za [-> Bob] zathe [-> Alice].`; in `of noun Alice dog par`, inner `noun Alice` enters first (`-2` `zapre`) and outer `of noun Alice dog par` enters second (`-1` `za`)).
       2. **`is <Head> <Mod...> par` forms one NP span**: Property/apposition modifiers (`is the house big red par`, `is noun Foobar handbook par`) and relative-clause internals (`is the person fact did read rel the book par`) refine `<Head>` into **one** NP span rather than pushing `big`, `red`, or relative-clause internal nouns onto the outer antecedent track.
       3. **Reified clauses never enter `za*`/`they*`; parallel `so*` completed-clause track; & semantic accessibility**: Reified `fact`/`hyp`/`act`/`quote` clauses and verbs-as-nouns **never** themselves enter the `za*` or `they*` entity NP tracks—only their internal 3rd-person entity NP arguments enter `za*`/`they*` in surface order (`union A B par` pushes singular conjuncts onto the `za` track left-to-right and the coordinated plural group onto the `they` track), while each semantic-Verb clause enters the separate **`so` / `sopre` / `sothe` / `so aby <k>`** track **at the exact point that clause finishes closing** (`par` for an embedded sub-clause, `.`/`stop` for a top-level clause—so an enclosing still-open outer clause never matches itself, and `that` remains strictly 1-statement-back across code and prose statements alike). Thus in `imply hyp did open noun Bob the door par hyp did sorrow zapre so par.`, `za` (`-1`) is `the door`, `zapre` (`-2`) is `noun Bob`, and `so` (`-1` completed clause) is `did open noun Bob the door`. Semantic accessibility is checked separately from syntactic counting: an indefinite NP (`na <N>`, `count <n> <N>`, `portion <N>`) introduced inside a non-entailing scope—under `not`/`dont`, inside `quote` or non-factive `hyp`/`act`, under non-factive modals (`might`, `would`), or within the rightward scope of distributive `every`/`no-one`—does **not** establish a single real-world entity outside that scope, so referencing that antecedent via `za*`/`they*` from an outer factual assertion (`not did see noun Alice na dog. is za brown.`) is rejected as an inaccessible factual referent in `reason { ... }` and `Strict 3.0` (and emits a semantic-accessibility warning in outer factual prose unless modalized/subordinated such as `would is za brown.`, whereas `noun <Name>`, `the <N>`, and `$var` remain accessible across scopes).
       4. **Pronouns are skipped (no LRU reordering)**: Pronouns and pro-forms themselves (`za*`, `they*`, `so*`, `that`, `I`, `you`, `themself`) never push onto or reorder any antecedent track, so a reader can always count content NPs or completed clauses backward directly in the text, and `@pin(...)` freezes resolution without storing redundant antecedent links in semantic Dcs.
   - **Cross-clause coreference disambiguation examples**:
     - Bob's own house: `did tell noun Alice noun Carol fact did visit noun Bob of themself house par par.` (`themself` in `of themself house` binds inner `Arg 1` `Bob`)
     - Carol's (`-2`, before `Bob` `-1`) or Alice's (`-3`) house: `... of zapre house par par.` (`Carol`) vs. `... of zathe house par par.` (`Alice`, since `Bob` is `-1`!).
     - Subject-controlled vs. object-controlled `act`: `want noun Alice act open themself the door par.` (`themself` in embedded `Arg 1` -> `Alice`) vs. `did ask noun Alice noun Bob act leave za par.` (`za` -> `-1` `Bob`).
2. **Uniform `par`-Closed Function Framing for `of`**:
   - `of <possessor> <possessum1> [<possessum2> ...]` remains a standard variadic Semantic Construction **Function**—closing with `par` whenever nested (`is of I water par good.`, `is of wismem place par grand.`, `of noun Alice book pen par`, `of noun Alice is the book most big par par`) and closing at `.` / `stop` only when outermost in the post-sentence `voc` slot (`is did meet par good, of I friend.`).

---

## 6. Spatial, Motion, Temporal, & Participant Obliques (100% Compositional Zero-`par` System)

To eliminate arbitrary lexical gaps and prevent speakers from ever having to guess between precomposed single-word forms (*into*, *onto*, *out-of*, *off-of*, *through*, *past*, *inward*, *outward*, *forward*, *backward*, *leftward*, *to-left*, *nearby*, *far-away*) and multi-word phrases, EM3 factors **all** spatial and motion expressions strictly and uniformly into **five 1-operand Spatial-Mode Functions** composed over **0-operand Place/Axis Nouns** and **1-operand / 2-operand Landmark-Region Functions**—requiring **`0` `par`s** everywhere because every constructor has a fixed arity:

1. **The Five Compositional Spatial-Mode Functions (1-op, `0` `par`s — Zero Precomposed Mix)**:
   - **Uniform composition rule**:
     - **0-op Nouns** (ordinary entity NPs like `the house`, the 6 deictic/quantified place nouns `here`..`elsewhere`, and the 12 bipolar axis nouns `interior`/`exterior`, `up`/`down`, `front`/`rear`, `left`/`right`, `north`..`west`) denote entities, places, or directions as objects (usable directly in subject/object slots such as `is north cold.` or `is here quiet.`), and **always** take one of the 5 mode Functions (`at`, `to`, `toward`, `away-from`, `via`) when used as a spatial oblique or locative predicate.
     - **1-op & 2-op Region Functions** (`inside <X>`, `on <X>`, `left-of <X>`, `between <X> <Y>`, etc.) already construct a spatial relation relative to `<X>`: unmarked they express **Static Location** (`inside the house`, `on the table`, `left-of the house`), and prefixed with **`to`**, **`toward`**, **`away-from`**, or **`via`** they express **Goal**, **Vector**, **Source**, or **Path** over that exact region—with **zero** precomposed `-ward`, `into`, `onto`, `out-of`, `off-of`, `through`, `past`, `nearby`, `far-away`, or 0-op `away` exceptions:

   | Mode Function (1-op, `0` `par`s) | Role | Over Entity / 0-op Place / Axis Noun `<N>` | Over 1-op / 2-op Landmark Region `<R(X)>` | Retired Precomposed Equivalents |
   | :--- | :--- | :--- | :--- | :--- |
   | **`at <N>`** *(unmarked on `<R(X)>`)* | **Locative** (static location) | `at the station`, `at here`, `at left`, `at north`, `at interior` | `inside the house`, `on the table`, `left-of the house`, `under the bed` | bare locative *here/there*, *indoors/outdoors*, *on-left* |
   | **`to <P>`** | **Allative** (telic goal / endpoint; also dative recipient) | `to the station`, `to here`, `to left`, `to north`, `to exterior` | `to inside the house`, `to on the table`, `to left-of the house`, `to under the bed` | *into*, *onto*, *to-left*, *hither/thither* |
   | **`toward <P>`** | **Directive** (atelic vector / orientation, no arrival implied) | `toward the station`, `toward here`, `toward front`, `toward rear`, `toward left`, `toward up`, `toward interior`, `toward exterior`, `toward north` | `toward inside the house`, `toward left-of the house`, `toward under the bridge` | **all `*-ward` words** (*inward*, *outward*, *upward*, *downward*, *forward*, *backward*, *leftward*, *rightward*, *northward*..*westward*) |
   | **`away-from <P>`** | **Ablative** (spatial source / departure, avoiding `from` `seq`) | `away-from the station`, `away-from here`, `away-from left`, `away-from north`, `away-from interior` | `away-from inside the house`, `away-from on the table`, `away-from under the bed`, `away-from left-of the house` | *out-of*, *off-of*, *from-left*, 0-op *away* (`away-from here` / `away-from za`) |
   | **`via <P>`** | **Perlative** (intermediate waypoint / path traversal) | `via the bridge`, `via here`, `via left`, `via north` | `via inside the tunnel`, `via on the bridge`, `via under the bridge`, `via beside the house`, `via left-of the tower` | *through* (`via inside <X>`), *past* (`via beside <X>`) |

2. **Complete Bipolar Axis, Deictic/Quantified Place, & Co-Presence Matrix**:
   - All **6 geometric axes** (`12` 0-op Axis Nouns) pair symmetrically with **1-op Landmark-Region Functions** (with all 8 horizontal projective and cardinal offsets sharing the uniform `<axis>-of <X>` morphology, defaulting on projective axes to `<X>`'s **intrinsic orientation** when `<X>` has an inherent front and viewer/speaker-relative orientation when `<X>` is symmetric):

   | Family / Axis | Pole | 0-op Noun | Static (`at`) | Telic Goal (`to`) | Atelic Vector (`toward`) | Ablative Source (`away-from`) | Waypoint (`via`) | Paired 1-op Landmark-Region Fn(s) |
   | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
   | **Containment** *(avoids `in`/`out`)* | In | **`interior`** | `at interior` | `to interior` | `toward interior` | `away-from interior` | `via interior` | **`inside <X>`** *(distributive: **`throughout <X>`**)* |
   | **Containment** *(avoids `in`/`out`)* | Out | **`exterior`** | `at exterior` | `to exterior` | `toward exterior` | `away-from exterior` | `via exterior` | **`outside <X>`** *(perimeter: **`around <X>`**)* |
   | **Vertical (Z)** | +Z | **`up`** | `at up` | `to up` | `toward up` | `away-from up` | `via up` | **`above <X>`** (scale), **`over <X>`** (covering), **`on <X>`** (contact) |
   | **Vertical (Z)** | -Z | **`down`** | `at down` | `to down` | `toward down` | `away-from down` | `via down` | **`below <X>`** (scale), **`under <X>`** (beneath) |
   | **Sagittal (Y)** *(avoids `back`, `prior-to`)* | +Y | **`front`** | `at front` | `to front` | `toward front` | `away-from front` | `via front` | **`front-of <X>`** |
   | **Sagittal (Y)** *(avoids `back`)* | -Y | **`rear`** | `at rear` | `to rear` | `toward rear` | `away-from rear` | `via rear` | **`rear-of <X>`** |
   | **Lateral (X)** | -X | **`left`** | `at left` | `to left` | `toward left` | `away-from left` | `via left` | **`left-of <X>`** |
   | **Lateral (X)** | +X | **`right`** | `at right` | `to right` | `toward right` | `away-from right` | `via right` | **`right-of <X>`** |
   | **Geocentric N/S** | N | **`north`** | `at north` | `to north` | `toward north` | `away-from north` | `via north` | **`north-of <X>`** |
   | **Geocentric N/S** | S | **`south`** | `at south` | `to south` | `toward south` | `away-from south` | `via south` | **`south-of <X>`** |
   | **Geocentric E/W** | E | **`east`** | `at east` | `to east` | `toward east` | `away-from east` | `via east` | **`east-of <X>`** |
   | **Geocentric E/W** | W | **`west`** | `at west` | `to west` | `toward west` | `away-from west` | `via west` | **`west-of <X>`** |
   | **Deictic Place** | Proximal | **`here`** | `at here` | `to here` | `toward here` | `away-from here` | `via here` | **`near here`** (*nearby*) |
   | **Deictic Place** | Distal | **`there`** | `at there` | `to there` | `toward there` | `away-from there` | `via there` | **`far-from here`** (*far away*) |
   | **Quantified Place** | Existential | **`somewhere`** | `at somewhere` | `to somewhere` | `toward somewhere` | `away-from somewhere` | `via somewhere` | — |
   | **Quantified Place** | Universal | **`everywhere`** | `at everywhere` | `to everywhere` | `toward everywhere` | `away-from everywhere` | `via everywhere` | — |
   | **Quantified Place** | Negative | **`nowhere`** | `at nowhere` | `to nowhere` | `toward nowhere` | `away-from nowhere` | `via nowhere` | — |
   | **Quantified Place** | Other | **`elsewhere`** | `at elsewhere` | `to elsewhere` | `toward elsewhere` | `away-from elsewhere` | `via elsewhere` | — |

   - **Symmetric 0-op Co-Presence & Stative Presence Pairs**:
     - **Co-presence / dispersion** (0-op event/state modifiers): **`together`** (joint / convergent co-location) ↔ **`apart`** (separated / divergent).
     - **Stative presence** (0-op property nouns with `is`): **`present`** (attending / in place) ↔ **`gone`** (departed / absent).

3. **Topological, Contact, Proximity, Contour, & Multi-Entity Region Functions (`0` `par`s)**:
   - Every relational spatial Function constructs a pure geometric region/contour (unmarked = **Static**, `to` = **Goal**, `toward` = **Vector**, `away-from` = **Source**, `via` = **Path/Traversal**; e.g. *"walked up the hill"* = `did walk noun Alice via along the hill toward up.`):

   | Category | Region Function (`0` `par`s) | Arity | Unmarked Static Meaning | Composed Motion Examples (`to` / `toward` / `away-from` / `via`) |
   | :--- | :--- | :---: | :--- | :--- |
   | **Containment** | **`inside <X>`** / **`outside <X>`** | 1 | Within interior / outside exterior of `<X>` | `to inside <X>` (*into*), `away-from inside <X>` (*out of*), `via inside <X>` (*through*) |
   | **Distributive / Perimeter** | **`throughout <X>`** / **`around <X>`** | 1 | Distributed across interior / encircling perimeter of `<X>` | `via throughout <X>` (*roaming throughout*), `to around <X>`, `via around <X>` |
   | **Contact** | **`on <X>`** / **`against <X>`** | 1 | Upper-surface support / lateral contact or counter-force on `<X>` | `to on <X>` (*onto*), `away-from on <X>` (*off of*), `to against <X>` (*into contact against*) |
   | **Vertical Scale vs. Cover** | **`above <X>`** / **`below <X>`**; **`over <X>`** / **`under <X>`** | 1 | Higher/lower on vertical scale vs. directly over/beneath `<X>` | `to under <X>` (*crawl to under*), `away-from under <X>` (*from under*), `via over <X>` / `via under <X>` |
   | **Horizontal Offsets (×8)** | **`front-of`**, **`rear-of`**, **`left-of`**, **`right-of`**, **`north-of`**, **`south-of`**, **`east-of`**, **`west-of`** `<X>` | 1 | Located on the specified projective or cardinal side of `<X>` | `to left-of <X>`, `toward left-of <X>`, `away-from rear-of <X>`, `via front-of <X>` |
   | **Adjacency & Distance** | **`beside <X>`**; **`near <X>`** / **`far-from <X>`** | 1 | Immediately adjacent to `<X>`; proximal to / far from `<X>` | `to beside <X>`, `via beside <X>` (*past `<X>`*), `away-from near <X>` |
   | **Linear & Transverse Contour** | **`along <X>`** / **`across <X>`** | 1 | Aligned lengthwise with `<X>` / spanning transversely across `<X>` | `via along <X>` (*following `<X>`*), `to across <X>` (*to other side*), `via across <X>` (*crossing `<X>`*) |
   | **Medial & Group** | **`between <X> <Y>`** / **`among <group>`** | 2 / 1 | Intermediate between `<X>` and `<Y>` / amidst plural or collective `<group>` | `to between <X> <Y>`, `via between <X> <Y>`, `to among <group>`, `away-from among <group>` |

4. **Non-Spatial Participant, Transfer, Purposive, Causal, Temporal, & Discourse Obliques (1-op, `0` `par`s)**:
   - Every non-spatial participant, causal, temporal, and discourse oblique is likewise a **1-operand 0-`par` Function** organized in complete complementary pairs:

   | Semantic Domain | Role Function (1-op, `0` `par`s) | Paired Counterpart | Meaning & Canonical Examples | Reserved Keyword / Collision Avoided |
   | :--- | :--- | :--- | :--- | :--- |
   | **Agency & Means** | **`by <agent>`** | **`using <tool>`** | Passive external agent (`did passive open the door by noun Alice.`) vs. instrument (`did open noun Alice the door using key.`) | — |
   | **Accompaniment** | **`with <partner>`** | **`without <absent>`** | Comitative accompaniment (`did walk noun Alice with noun Bob.`) vs. privative lack (`did leave noun Alice without noun Bob.`, `tea without milk`) | `impure with` (routine header only) |
   | **Transfer & Origin** | **`to <recipient>`** | **`from-source <origin>`** | Dative recipient (`did give noun Alice na book to noun Bob.`) vs. non-spatial donor/origin/material (`did receive noun Bob na book from-source noun Alice.`) | `from` (`seq` generator), spatial `away-from` |
   | **Benefit & Opposition** | **`for <beneficiary>`** | **`against <opponent>`** | Benefactive (`did build noun Alice house for noun Bob.`, middle `for themself`) vs. oppositional detriment (`did vote noun Alice against the plan.`) | — |
   | **Purpose & Avoidance** | **`seeking <target>`**, **`purpose <act-clause>`** | **`avoiding <target>`**, **`lest <act-clause>`** | Sought resource (`seeking food`) / eventive purpose (`purpose act meet themself noun Bob par`) vs. avoided hazard (`avoiding danger`) / negative purpose (`lest act fall the glass par`) | — |
   | **Addition & Substitution** | **`as-well-as <extra>`** | **`instead-of <alt>`** | Additive accompaniment (`tea as-well-as coffee`) vs. replacement/substitution (`tea instead-of coffee`) | — |
   | **Topic & Attribution** | **`about <topic>`** | **`according-to <src>`** | Subject matter (`did talk noun Alice about the book.`) vs. epistemic source/standard (`is the road open according-to noun Bob.`) | Hyphenated aspect `about-to` |
   | **Functional Capacity** | **`in-role <capacity>`** | **`not-in-role <capacity>`** | Functional role/guise (`work noun Alice in-role teacher.`) vs. excluded role/guise (`did speak noun Alice not-in-role judge.`; domain subtraction uses variadic `exclusion ... par`) | `as` (`use`/`foreach ... as`) |
   | **Cause & Concession** | **`because <clauseOrNP>`** | **`despite <clauseOrNP>`** | Causal ground (`because fact did rain par`) vs. concessive counter-expectation (`despite the rain`, `despite fact did rain par`) | — |
   | **Temporal Bounds & Span** | **`prior-to <X>`**, **`since <X>`** | **`after <X>`**, **`till <X>`**; **`during <X>`** | Sequential ordering (`prior-to` ↔ `after`), interval start/end bounds (`since` ↔ `till`), and cotemporal span (`during`) | `before`/`until` (`seqfrom`), `while` loop, spatial `front-of` |

---

## 7. Antonymy, Manner Adverbs, & Zero-`par` Gradable Comparisons

Because polarity, manner, and comparison constructors all have fixed operand counts, they parse deterministically in LL(1) as **0-`par` fixed-operand prefix Functions**:

1. **Productive Scale Antonymy (`opp <property>`, 1-op `0` `par`s)**:
   - Derives the contrary opposite pole of a gradable scale (`is noun Alice opp happy.` = *"Alice is unhappy"*, distinct from weaker clausal negation `not is noun Alice happy.` = *"Alice is not happy"*).
2. **Manner Derivation (`manner <propExpr>`, 1-op `0` `par`s)**:
   - Converts any property or comparative property expression into an event-manner oblique (`did walk noun Alice manner slow.`, `defend I good manner good.`, `quest did walk noun Alice manner ex.` = *"How did Alice walk?"*, `did run noun Alice manner more quick noun Bob.`), keeping bare property nouns in core argument slots strictly denoting *"something that is X"*.
3. **Gradable Degree & Comparison Constructors (`0` `par`s, avoiding `as`)**:
   - **Superior & inferior comparative** (2-op): **`more <P> <standardY>`** (`is noun Alice more tall noun Bob.`) and **`less <P> <standardY>`** (`is noun Bob less tall noun Alice.`).
   - **Equative & approximative equative** (2-op + 1-op): **`equally <P> <standardY>`** (avoiding `use ... as` / `foreach ... as`) and 1-op **`almost <degExpr>`** (`is noun Alice almost equally tall noun Bob.` — `0` `par`s!).
   - **Superlative** (1-op, + optional 1-op `among <group>`): **`most <P>`** and **`least <P>`**, composing with possessives, explicit head nouns, and elliptical `such` (`is of I house par the is such least big par.`, `quest have is ex person par the is house most big par.`).

---

## 8. Numbers, Units, Time/Seasons, Color Concepts, & Three-Tier Dc Storage

1. **Canonical Numerals, Optional `num` Disambiguator, & First-Class Units of Measure (`measure` / `amount`)**:
   - `SpeakableOnly 3.0` prose uses canonical decimal digits (`1`, `2`, `4`, optional `num 2` when disambiguating a bare untyped numeral acoustically from preposition `to`, and `dec 19.05` / `19 point 05`) inside `count <numExpr> <noun>` and 1-based `nth` / `enth <numExpr> <noun>` (avoiding locale-specific multi-word number-word parsing in the compiler front end, while `t { ... }` formatters render small counts idiomatically in target `Lang_*` output).
   - **Dimensional quantities (`em3.md` Section 4.2b)**: 2-operand 0-`par` **`measure <numExpr> <unit>`** constructs a typed `Num/<UnitExpr>` quantity (`measure 3 meter`, `measure var mass kilogram`), and 2-operand 0-`par` **`amount <measureExpr> <substance>`** expresses measured substances with `0` `par`s (`amount measure 5 kilogram water` = *"five kilograms of water"*).
2. **Time, Calendars, & Seasons**:
   - Connects directly to `std/time` ([`libraries/time-and-finance.md`](./libraries/time-and-finance.md), `Dc 9 "Gregorian calendar identifier"`, `Dc 390 "Begin time moment description"`..`Dc 396 "End date duration description"`), supplemented by semantic concepts for temperate seasons (`spring`, `summer`, `autumn`, `winter`), tropical/astronomical divisions (`wet-season`, `dry-season`, `solstice`, `equinox`), and everyday deictic/calendar intervals (`today`, `yesterday`, `tomorrow`, `day`, `night`, `morning`, `evening`, `year`, `month`, `week`, `hour`, `minute`, `second`).
3. **Abstract Semantic Color Concepts vs. Concrete `.Colors` Display Swatches**:
   - Natural-language color words (*red*, *green*, *blue*, *orange*, *brown*, *gray*, plus 1-op 0-`par` perceptual modifiers **`light-hue <color>`** and **`dark-hue <color>`**) denote **abstract perceptual color-category concepts** with natural human variance rather than collapsing a broad color category to a single fixed RGB hex triplet.
   - Concrete displayable styling colors in `.Colors` (`Dc 288 "Red"`, `Dc 289 "Green"`, `Dc 290 "Blue"`, `Dc 291 "Yellow"`, `Dc 292 "Black"`, `Dc 293 "White"`, and palette swatches) remain distinct concrete display entities, linked in the graph as the **default display-swatch implementations** of the corresponding semantic color concepts when rendering concrete UI/styling commands.
4. **Three-Tier Short Dc vs. System-Block (`l<id>`) Storage Architecture**:
   - **Tier A — Core language semantic concepts & structural/grammatical combinators (`Short Dcs`, pending explicit operator approval per Short Dc)**: High-frequency core concepts and EM3 grammatical combinators are designated for the **Short Dc** range so everyday semantic documents and ASTs store compactly (allocated strictly after explicit operator review and approval per Short Dc, alongside the rest of EM3's pending Short Dcs).
   - **Tier B — Long-tail & specialized domain concepts (`System block l<id>`)**: Less-common concepts live in the 64-bit System block (`l<id>`) whenever Short Dc allocation would become excessive.
   - **Tier C — Surface words & lexicalizations (`System block l<id>`)**: Surface words themselves (English `Lang_En`, other `Lang_*` locales, and EM3 surface tokens) **always** live in the System block (`l<id>`), linked via graph relations to their underlying concept Dc (Short Dc or `l<id>`) and associated spelling string.

---

## 9. Summary of Programming-vs-Speech Keyword Disambiguations

| Natural-Language Role | EM3 Speakable Construct | Reserved Programming Construct Avoided |
| :--- | :--- | :--- |
| Distal demonstrative (*that N* / *that [over there]*) & *"cell"* | `yon <N>` (0-`par` det) / `kel` (distal pronoun; proximal `this <N>` / `ket`); `zell` (*"cell"*) | `that` (1-statement-back lexical reference), `set`, `sel` (`sel { ... }` selector) |
| Transparent sub-clauses & direct speech (*that / whether / to / "..."*) | 0-`par` `fact`, `hyp`, `act` (transparent) & 1-op `quote <expr>` (isolated), freeing `to` for *"to"* | `.to()` uses `tua`/`tuku`; bare `do ... end` (`Dc 2213 "Begin code block"`) eagerly executes |
| Imperative, prohibitive, & cohortative | 0-`par` `imp`, `please`, `dont`, `lets` on non-executing Verbs (`imp logout.`, vs active `call logout par` / `logout()`) | `do ... end`, `not` (`Dc 2532 "Boolean NOT"`), `let` (`Dc 2198 "Declare mutable binding"`) |
| Polar & content (`wh-`) questions | 0-`par` `quest` (`Truth` in `reason`) + `ex` / unbound `var x` (vs. existential `unknown` `Dc 8 "Unknown value"`) | `?` / `ku` (`Dc 2459 "Propagate error or absence operator"`) |
| Propositional conditional (*If P, Q*) | `imply hyp <P> par hyp <Q> par.` (+ `would` for counterfactuals) | `if <bool> do ... end` (`Dc 2448 "If conditional"`) |
| Cotemporal, durative, & sequential temporal obliques | 1-op 0-`par` `during`, `since`/`till`, `prior-to`/`after`, `because`/`despite` | `while` (`Dc 2449 "While loop"`), `seqfrom ... until` / `before`, spatial `front-of` |
| Nominal/clausal conjunction, set ops, & disjunction | Variadic `union ... par`, `intersect ... par`, `exclusion ... par`, & `anyof ... par` | Boolean `and` / `or` (`Dc 2533 "Boolean AND"`, `Dc 2534 "Boolean OR"`), type `either` (`Dc 516 "Type intersection"`), & retired 1-op `except` |
| Specific indefinite *"a/an"*, mass/plural *"some"*, elliptical *"one"* | `na <N>`, `portion <N>`, `anything`/`nothing`/`anyone`/`no-one`, `such` | `some` (`Dc 2235 "Option some value"`), `none` (`Dc 2234 "Option none value"`), type `any` (`Dc 275 "Built-in type identifier: * (Object or any subtype)"`), digit `1` |
| Cardinals & 1-based ordinals on nouns | 2-op 0-`par` `count <n> <N>` & `nth` / `enth <n> <N>` (plus optional `num <n>`) | Bare `<Verb> 2 dog` 2-arg ambiguity, `to`/`2` homophony, & `Ord` trait `ord` |
| Proper names & initial-capital `noun` elision | `noun <W>`, `[spelled] multinoun ... par`, & non-`Strict` noun-slot `Name` (`$name` if in scope) | `ident ... endident` (`Dc 270 "Begin identifier"` scope-unique symbols) |
| Genderless/animacy-free 3rd-person, clause pro-form, & reflexive | 3sg `za`/`zapre`/`zathe` (`za aby k`), 3pl `they`/`thepre`/`theythe` (`they aby k`), clause `so`/`sopre`/`sothe` (`so aby k`), slot-aware `themself`, `each-other` | 3sg-vs-3pl `they` collision, `"the the"` homophony, & OOP `Self`/`self` |
| Compositional spatial modes, axes, donor/role/purpose obliques, & equatives | `at`/`to`/`toward`/`away-from`/`via` × (`interior`/`exterior`, `up`/`down`, `front`/`rear`, `left`/`right`, `north`..`west`, `inside`/`outside`, `<axis>-of`); `from-source`, `in-role`/`not-in-role`, `seeking`/`avoiding`, `purpose`/`lest`, `as-well-as`/`instead-of`, `equally <P> <Y>` | `test ... in ... out`, `: out s`, adverbal `back`, `from` (`seq`), `use`/`foreach ... as`, & mixed precomposed `*-ward`/`into`/`out-of` |
