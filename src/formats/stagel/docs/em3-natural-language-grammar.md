# EM3 Natural-Language & Speakable Grammar Specification

See [`em3.md`](./em3.md) (especially Sections 1.0, 2.1–2.5, 4.2b, 7.2–7.3, and 9.3), [`em3-operator-precedence.md`](./em3-operator-precedence.md), [`dsl/datalog.md`](./dsl/datalog.md), and [`libraries/time-and-finance.md`](./libraries/time-and-finance.md) for the core EM3 (`f658` `.em3`) language specification.

**Status**: `In Progress` (Normative Grammar & Semantic Architecture — Pending Tier 2 Implementation & Approved Short Dc / System-Block Lexicon Population)

---

## 0. Architectural Unification: One Language for Programs & Daily Speech

EM3 (`@EM3Syntax(Speakable 3.0 [Lang_*])`, `@EM3Syntax(SpeakableOnly 3.0 [Lang_*])`, `@EM3Syntax(Flexible 3.0)`, `@EM3Syntax(Strict 3.0)`, `speakable { ... }`, `t { ... }`, `reason { ... }`, `---`, `verb-,`, and `` `word `` / `semword <word>`) unifies algorithmic programming, UI localization, and everyday human communication into **one single Token Dc model and prefix VSO grammar**, allowing speakers and authors to discuss algorithms, domain facts, and everyday events seamlessly in daily speech without colliding with programming constructs:

1. **Four Pinned Grammatical Categories (`Noun`, `Function`, `Verb`, & `Adverbal Modifier`)**:
   - Rather than collapsing every callable word into an undifferentiated programming routine or guessing mood from argument count, the `@pin(...)` + `Lang_*` graph vocabulary assigns every semantic vocabulary entry a deterministic grammatical category (independent of return type or arity):

     | Lexical Category | Semantic & Grammatical Role | Framing & Invocation Rule | Examples |
     | :--- | :--- | :--- | :--- |
     | **Noun** | Denotes an entity, pronoun, variable/unknown, or quality (*"something that is X"*) | Atomic primary (or modified by 0-`par` determiners / `is ... par` refinement) | `water`, `handbook`, `good`, `I`, `we`, `za`, `zapre`, `they`, `thepre`, `cet`, `cel`, `oneself`, `ex`, `unknown` |
     | **Function** | **Applicative** operation: constructs a semantic value/reference, computes a result, or performs a `void` operation | Invoked bare (no tense/mood modifiers); closes with `par` when nested (`is`, `of`, `union`, `anyof`, routines) or consumes fixed operands with `0` `par`s (`count`, `nth`/`enth`, prepositions, comparatives) | `is` (in noun slots), `of`, `union`, `anyof`, `add`, `addku`, `logout`, `let`, `set`, user `fn`/`fun` routines |
     | **Verb** | **Predicative** clause head: describes an action, experience, state, or relationship | **Declarative general present by default** with explicit subject in Arg 1 (`see I you.`, `defend I good.`); modified by 0-`par` adverbal modifiers; closes with `stop`/`.` at top level or `par` when nested | `see`, `meet`, `defend`, `open`, `say`, `believe`, `deny`, `know`, `sorrow`, `rejoice`, `want`, `enjoy`, `exist`, `have`, `own`, `subtype`, `instance`, `same`, `imply`, `make`, `cause` |
     | **Adverbal Modifier** (*adverbal verb*) | Modifies a **Verb**'s clause interpretation, mood, modality, polarity, tense/aspect, or voice | Zero-`par` (`0` extra `par` levels); chains right-associatively $M_1(M_2(\dots V(\text{args})\dots))$ immediately before a Verb | `fact`, `hyp`, `act`, `quest`, `imp`, `please`, `dont`, `lets`, `not`, `might`, `can`, `may`, `should`, `must`, `would`, `doing`, `did`, `done`, `will`, `about-to`, `right-now`, `back`, `passive`, `incho` |

   - **Clean separation of describing, instructing, and invoking code**:
     - `delete noun Alice document.` — **declarative semantic Verb** asserting that Alice deletes a document (`Arg 1` = subject `Alice`).
     - `imp delete document.` — **imperative semantic Verb** (`imp` converts the declarative Verb into a directive command with implicit addressee).
     - `call delete var document par.` — **programmatic Function invocation** calling an in-scope `fn delete($document)` routine.
     - `logout.` — **applicative `void` Function**, invoked bare without `imp`.
2. **Arity-Independent Hierarchical VSO Framing (`em3.md` Section 2.4)**:
   - Parsing never consults a Verb's or Function's arity to find where a nested expression ends:
     - Outermost statement calls close `1` level at `.` / `;` / `stop` (or split `1` level at post-sentence vocative `voc` / `,` or stream `pipe`).
     - Every nested variadic Verb or Function call (`is`, `of`, `union`, `anyof`, `call`, `callon`, `list`, `dict`, `newtup`, `[spelled] multinoun ... par`) closes explicitly with `par` (or `par daun` / `par daun dato`).
     - Zero-`par` adverbal modifiers, 1-token noun sigils/determiners (`var`/`ref`/`mut`, `noun`, `semword`, `plural`/`singular`, `the`, `indef`, `kind`, `this`, `yon`, `portion`, `every`, `all`), and fixed-1-or-2-operand prefix constructors (`quote`, `count`, `nth`/`enth`, `measure`, `amount`, `opp`, `manner`, `more`, `less`, `equally`, `almost`, `most`, `least`, prepositions, and temporal/causal obliques) consume a fixed number of self-delimited `<expr>` operands and open **`0` `par` levels** of their own.
3. **Three Explicit Evaluation Contexts (Zero Hidden Ambient Discourse RAM)**:
   - Statements in EM3 **always evaluate to their consequence**—never self-quoting programming statements like `let u32 var tick 1 stop` into inert sentences:
     1. **Ordinary code execution (including `: out s` routines)**: Programming Functions and declarations (`let`, `set`, `if ... do ... end`, `addku`, `call`) execute normally (`void`, `u32`, etc.). Unquoted declarative natural-language Verb clauses (`did meet I noun Ronald.`) are **statically checked** across lexical recognition, grammatical admissibility, and semantic admissibility, bind 1-statement-back lexical **`that`** (as their reified `code` proposition if referenced by the immediately following statement in the same block), and lower at runtime to **`void` `nop` (`Dc 2455 "No-op"`)**—incurring **zero** ambient discourse-graph allocation in RAM and remaining valid inside `pure`, `halts`, and `noalloc` routines when talking through an algorithm.
     2. **Explicit semantic prose emission & AST quotation (`t { ... }` & `quote` / `` `{ ... } ``)**: Emitting or storing unlowered locale-independent semantic Dc prose (`s`) uses **`t { ... }`** (Speakable `t do ... end`, `fn t(code &ast): s`)—including inside `: out s` routines and template interpolations `?>{{ t { Did meet I noun Ronald. } }}<?` (since `?>...<?` itself emits literal character text rather than parsing semantic prose)—while **`quote <expr>`** (`quote do ... end` / `` `{ ... } ``) constructs a homoiconic **`code`** AST value.
     3. **Explicit scoped "computing with facts" (`reason { ... }` / `reason do ... end`)**: Backed by EM3's Datalog `derive`/`query` engine ([`dsl/datalog.md`](./dsl/datalog.md)), a `reason` block purposefully allocates a deterministic local in-memory fact arena for its lexical scope: asserted declarative clauses populate local facts, `imply hyp <P> par hyp <Q> par.` clauses register local derivation rules, and `quest` interrogative clauses evaluate as deterministic queries against the local arena + pinned graph snapshot.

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
     - **`dont`**: Prohibitive / negative 2nd-person imperative (`dont open the door.`, `dont talk to oneself.` — single contraction-free word in `SpeakableOnly 3.0`, avoiding collision with `do ... end` and boolean `not` `Dc 2532 "Boolean NOT"`).
     - **`lets`**: 1st-person inclusive cohortative (*"Let's..."*: `lets leave.`, `lets open the door.` — avoiding collision with `let` `Dc 2198 "Declare mutable binding"`).
3. **Interrogative Clauses (`quest` + Algebraic/Query Unknowns `var x` / `ex` vs. `unknown`)**:
   - Because `?` (`ku`) is reserved across all profiles for `Dc 2459 "Propagate error or absence operator"` (and banned in `SpeakableOnly 3.0`), **every** question clause begins with the 0-`par` adverbal modifier **`quest`** (terminated normally by `.` / `;` / `stop`):
     - **Polar (yes/no) questions** (zero unbound query unknowns in the `quest` clause):
       - `quest did open noun Bob the door.` (*"Did Bob open the door?"*)
       - `quest did open var x the door.` when `$x` (`var x`) is an **already-bound** variable in scope (*"Did `$x` open the door?"*).
       - `quest did open is unknown person par the door.` using existential **`unknown`** (`Dc 8 "Unknown value"`, *"Did someone [an unspecified person] open the door?"* — `unknown` asserts/queries existence without asking to identify who).
     - **Content (`wh-`) questions** (solving for one or more unbound unknowns in situ in VSO argument or oblique slots, unified with algebraic `sym` and `reason`/Datalog variables):
       - Use **`ex`** (1-word Speakable pronoun shorthand for a fresh queried unknown `$x` scoped to the `quest`) or an explicitly declared **uninitialized `let [Type] $x;` (`let [Type] var x stop`, or `relet` to shadow an outer `$x`)** when solving for multiple named unknowns (`var x`, `var y`):
         - *What* (entity identity): `quest is cet ex.` (*"What is this?"*)
         - *Who* (agent/person identity): `quest did open is ex person par the door.` (*"Who opened the door?"*)
         - *Whose* (possessor identity): `quest is cet of is ex person par book par.` (*"Whose book is this?"*)
         - *Where* (static location & motion goal): `quest is noun Bob at is ex place par.` / `quest doing go noun Bob to is ex place par.` (*"Where is Bob?"* / *"Where is Bob going?"*)
         - *How many* (cardinality): `quest have noun Alice count ex book.` (*"How many books does Alice have?"*)
         - *What kind of* (taxonomic subtype): `quest subtype cet is ex kind animal par.` / `quest is cet is ex kind animal par.` (*"What kind of animal is this?"*)
         - *How* (manner): `quest did walk noun Alice manner ex.` (*"How did Alice walk?"*)
4. **Semantically Transparent Sub-Clauses (`fact`, `hyp`, `act`) vs. Semantically Isolated Quotation (`quote`) — Freeing `to`**:
   - Embedded clauses split cleanly between **semantically isolated quotation** (`quote`) and **semantically transparent sub-clauses** (`fact`, `hyp`, `act`), retiring `to` as a clause nounifier so **`to` is 100% free for the directional/dative preposition *"to"*** (`.to()` conversion remains `tua`/`tuku`):
     - **1-operand 0-`par` `quote <expr>` (semantically isolated literal / direct speech / `code` AST)**:
       - `quote` consumes strictly **1** self-delimited `<expr>`—either a multi-statement `do ... end` block (`quote do ... end`, 1-to-1 with `` `{ ... } ``) or a single `par`-closed clause (`quote imp open the door par`, needing only that clause's `1` `par` even in Arg 1!).
       - Because `quote` produces a **semantically isolated** utterance/AST value (`code`), deictic pronouns (`I`, `you`), imperatives (`imp`), questions (`quest`), and variables inside `quote` are isolated from the outer scope (preserving the quoted speaker's own deictic center and illocutionary force unless explicitly spliced via `unquote` / `~$x`):
         - **Direct speech**: `did say noun Alice quote imp open the door par.` (*"Alice said, 'Open the door!'"*); `did say noun Alice quote did open I the door par.` (*"Alice said, 'I [= Alice] opened the door.'"*).
     - **Zero-`par` adverbal `fact`, `hyp`, & `act` (semantically transparent embedded sub-clauses)**:
       - Modify a nested Verb clause (`1` `par` closes the embedded Verb; explicit subject in `Arg 1`) while keeping outer variables (`$x` / `var x`) and outer speaker deictics (`I`, `you`) **live in the enclosing scope without unquoting**:
         1. **`fact`** (*factive* — presupposes/entails the embedded proposition): used for propositional subject/object reification (`is fact dipre noun Foobar handbook par good.` = *"The fact that Foobar is a handbook is good."* — `1` `par`!), factive cognition (`know noun Alice fact did open noun Bob the door par.`), and 2-place emotive factive Verbs (`sorrow noun Alice fact did leave noun Bob par.`, `rejoice noun Alice fact did back go noun Bob par.`).
         2. **`hyp`** (*non-factive / hypothetical* — mentions an unasserted proposition *"that / whether"* without entailing it): used for doxastic belief (`believe noun Alice hyp did open noun Bob the door par.`), negative attitude/denial (`deny noun Alice hyp did open noun Bob the door par.`), **indirect** speech (`did say noun Alice hyp did open I the door par.` where `I` = outer narrator!), open truth-value knowledge (`know noun Alice hyp did open is unknown person par the door par.` = *"Alice knows whether someone opened the door"*; `know noun Alice hyp quest did open is ex person par the door par.` = *"Alice knows who opened the door"*), and conditionals (`imply hyp ... par hyp ... par.`).
         3. **`act`** (*irrealis / eventive* — unrealized goal or directly witnessed event token): used for desideratives (`want noun Alice act open noun Bob the door par.` = *"Alice wants Bob to open the door"*; same-subject `want noun Alice act open oneself the door par.`), experiential activity (`enjoy noun Alice act doing talk oneself with noun Bob par.`), and direct event perception (`did see noun Alice act doing open noun Bob the door par.` vs. epistemic fact inference `did see noun Alice fact did open noun Bob the door par.`).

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
   - **Benefactive vs. autobenefactive (middle voice)**: expressed compositionally via 1-operand oblique **`for <beneficiary>`** vs. reflexive **`for oneself`** (`did build noun Alice house for noun Bob.` vs. `did build noun Alice house for oneself.`).
   - **Causative resultatives**: 3-place declarative Verb **`make <causer> <patient> <property>.`** (`did make noun Alice noun Bob happy.`, `did make noun Alice oneself opp happy.`) and general event causative **`cause <causer> act <clause> par.`** (`did cause noun Alice act did fall the book par.`).
4. **Propositional Conditionals (`imply`) & Inter-Clausal Subordinators**:
   - **`imply hyp <protasis> par hyp <apodosis> par.`** (2-clause declarative Verb): expresses conditional implication (*"If $P$, $Q$"*: `imply hyp did open noun Bob the door par hyp did sound the alarm par.`; counterfactual adds `would` on `<apodosis>`: `imply hyp did open noun Bob the door par hyp would did sound the alarm par.`). Preserves protasis-first order, asserts neither $P$ nor $Q$ unconditionally, lowers directly to a Datalog rule inside `reason { ... }`, and never collides with imperative `if <bool> do ... end` (`Dc 2448 "If conditional"`).
   - **1-operand 0-`par` temporal & causal oblique Functions** (attaching a `fact` / `hyp` / `act` sub-clause to a main Verb with `0` extra `par`s beyond the embedded Verb's `par`):
     - **`because <clause>`**: causal explanation (`did smile noun Alice because fact did back go noun Bob par.`).
     - **`during <clause>`**: cotemporal simultaneity (*"while"*, avoiding `while <bool> do ... end` `Dc 2449 "While loop"`).
     - **`till <clause>`**: durative terminal boundary (*"until"*, avoiding `seqfrom ... until`).
     - **`prior-to <clause>`** & **`after <clause>`**: sequential temporal ordering (keeping `prior-to` distinct from `seqfrom ... before` and spatial `in-front-of`).

---

## 3. Dual-Role `is` & Specific Ontological / Copular Verbs

1. **Historical Dual Role of `is A B [C ...]` (Zero Grammatical Ambiguity)**:
   - **In an unmodified nested noun/argument slot (`is <Head> <Mod1> [<Mod2> ...] par`)**: acts as the variadic **NP-refinement Semantic Construction Function** returning `<Head>` qualified by `<Mod1>, <Mod2>, ...`—unifying apposition (`is noun Foobar handbook par` = *"the handbook Foobar"*), variable domain constraints (`is ex person par` = *"who"*, `is unknown person par` = *"someone"*), single & stacked attributive adjectives (`is the house big red par` = *"the big red house"*), adnominal spatial phrases (`is the person on the mount par`), and restrictive relative clauses (`is the person fact did bark of rel dog par daun`).
   - **At statement head or immediately after any 0-`par` adverbal modifier** (`is that good.`, `is daun noun Foobar handbook par good.`, `did is noun Alice happy.`, `will is noun Alice here.`, `imp is kind.`, `quest is cet ex.`, `is fact dipre noun Foobar handbook par good.`): acts as the declarative **copular Verb** predicating properties, classifications, or locative states (`is noun Alice inside the house.`, `is noun Bob here.`).
2. **Dedicated Declarative Verbs for Non-Conflatable Ontological Relations**:
   - **`exist <entity>.`** (1-place existence Verb — `is` always requires $\ge 2$ arguments so an omitted predicate never silently parses as existence).
   - **`have <possessor> <possessum>.`** / **`own <owner> <item>.`** (2-place stative possession vs. ownership Verbs, distinct from the adnominal possessive Function `of`).
   - **`subtype <subClass> <superClass>.`** (`Dc 587 "Is a subtype of"` taxonomic subsumption: `subtype dog animal.`).
   - **`instance <entity> <class>.`** (`Dc 586 "Is an instance of"` class instantiation/exemplification: `instance count 1 animal dog.` = *"One animal is a dog"*).
   - **`same <A> <B>.`** (`Dc 585 "Is equal to"` equative identity & exhaustive set enumeration: `same the count 4 season union spring summer autumn winter par.`).

---

## 4. Noun Phrases, Determiners, Numerals, Proper Names, Coordination, & Relative Clauses

1. **Zero-`par` Determiners & Number-Neutral Demonstratives (`cet` / `cel`)**:
   - **Articles / specificity** (0-`par` 1-token noun modifiers): bare nouns stay unmarked general/indefinite (`handbook`, `plural handbook`, `water`); **`the`** marks definite specific referents (`the door`, `the plural door`); optional **`indef`** and **`kind`** disambiguate specific newly-introduced referents vs. generic species-level reference when needed.
   - **Demonstrative determiners vs. standalone pronouns** (keeping **`that`** 100% dedicated to 1-statement-back lexical reference and preventing VSO ambiguity in `is cet handbook.` vs. `is this handbook good.`):
     - **0-`par` adnominal determiners**: proximal **`this`** (`this door`, `this plural door` = *these doors*; OOP `$this` always carries `var this`) and distal **`yon`** (`yon door`, `yon plural door` = *those doors*).
     - **Standalone demonstrative pronouns**: proximal **`cet`** and distal **`cel`** (number-neutral, avoiding English `"-one"` count-singular bias and accepting optional `plural cet` / `singular cet` and `plural cel` / `singular cel`; e.g., `is cet handbook.`, `quest is cel ex.`).
2. **Collision-Free Quantifiers, Cardinals (`count`), Ordinals (`nth`/`enth`), & Elliptical `such`**:
   - **0-`par` quantifier determiners**: **`portion`** (unspecified nonzero mass/plural quantity *"some"*, avoiding `option` constructor `some` `Dc 2235 "Option some value"`), **`every`** (distributive), and **`all`** (universal/collective).
   - **Standalone indefinite & negative-polarity pronouns**: **`anything`**, **`nothing`**, **`anyone`**, **`no-one`** (avoiding dynamic type `any` `Dc 275 "Built-in type identifier: * (Object or any subtype)"` and `option` `none` `Dc 2234 "Option none value"`).
   - **Standalone elliptical count pro-noun**: **`such`** (*"one [of the contextually salient category]"*: `is of I house par the is such least big par.` = *"My house is the smallest one"*, avoiding ASR `"one"`/`1` homophony).
   - **Adnominal cardinals & 1-based ordinals** (2-operand 0-`par` prefix constructors, preventing VSO `<Verb> 2 dog` 2-arg vs. 1-arg ambiguity and accepting arbitrary numeric variables/expressions):
     - **`count <numExpr> <noun>`**: exact cardinal count (`the count 4 season`, `count var limit item`; suppresses redundant `plural`).
     - **`nth <numExpr> <noun>`** (or spoken vowel-spelled alias **`enth <numExpr> <noun>`**, avoiding `Ord` trait `ord`): **1-based** natural-language ordinal (`the nth 1 door` / `the enth 1 door` = *the first door*, `the nth var k item` = *the `$k`-th item* — explicitly 1-based, distinct from 0-based `get var xs 0 par` sequence indexing).
3. **Proper Names (`noun` & `[spelled] multinoun ... par`), Coordination (`union` / `anyof`), & Relative Clauses (`rel`)**:
   - **Proper names**: 1-word **`noun <Word>`** (`0` `par`s: `noun Alice`, `noun Ronald`) and multi-word/foreign/keyword-escaped **`[spelled] multinoun ... par`** (`multinoun ada lovelace par`, `multinoun ada lovelace lit par par`, or character/Dc-exact `spelled multinoun ... disi uni ... diyend ... par`)—keeping non-unique human/place proper names distinct from scope-resolved `Dc 270 "Begin identifier"`..`Dc 271 "End identifier"` programmatic identifiers (`ident ... endident`).
   - **Variadic $n$-ary coordination**: **`union A B [C ...] par`** (conjunction *"A, B, and C"*) and **`anyof A B [C ...] par`** (disjunction *"A, B, or C"*, avoiding short-circuit boolean `and`/`or` `Dc 2533 "Boolean AND"` / `Dc 2534 "Boolean OR"` and type `either` `Dc 516 "Type intersection"`), valid over both NPs and `hyp`/`fact` sub-clauses.
   - **Restrictive relative clauses**: expressed directly via **`is <Head> fact|hyp <clause-with-rel> par`**, where bound pronoun **`rel`** refers to the innermost enclosing `is` head `<Head>` (analogous to `Dc 639 "This element"`), handling every relativized role in situ without wh-movement:
     - Subject: `is the person fact did open rel the door par daun` (*"the person who opened the door"*)
     - Object: `is the book fact did read noun Alice rel par daun` (*"the book that Alice read"*)
     - Oblique: `is the person fact did give noun Alice the book to rel par daun` (*"the person to whom Alice gave the book"*)
     - Possessor: `is the person fact did bark of rel dog par par daun` (*"the person whose dog barked"*)

---

## 5. Genderless & Animacy-Free Pronouns, `-pre` Obviation, Reflexives, & `of` Framing

1. **Personal, Obviative, Reflexive, & Reciprocal Pronoun Table** (zero grammatical gender or animacy):

   | Role | Singular / Base | Plural / Variants | Notes |
   | :--- | :--- | :--- | :--- |
   | **1st person** | `I` | `we`, `we-inc`, `we-ex` | `we-inc` includes addressee(s); `we-ex` excludes addressee(s) |
   | **2nd person** | `you` (`singular you`) | `plural you` | Addressee(s) |
   | **3rd proximate (`-1`)** | **`za`** | **`they`** | Most recent non-reflexive 3rd-person antecedent (any animacy/gender; express gender/animacy explicitly via `is za person par` only when relevant) |
   | **3rd obviative (`-2`)** | **`zapre`** | **`thepre`** | Skips 1 antecedent back (matching `dipre` = `-2` ditto previous); beyond `-2`, use `noun <Name>`, `the <N>`, or `$var` rather than fragile numbered indices |
   | **Clause-mate reflexive** | **`oneself`** | **`oneself`** | Invariant across person/number; strictly binds to the innermost clause's subject (including implicit addressee/cohortative of `imp`/`dont`/`lets`, avoiding OOP `Self`/`self`) |
   | **Reciprocal** | — | **`each-other`** | Clause-mate mutual action (`did see plural friend each-other.`) |

   - **Three-way cross-clause coreference disambiguation example** (*"Alice told Carol that Bob visited [Bob's / Carol's / Alice's] house"*):
     - Bob's own house: `did tell noun Alice noun Carol fact did visit noun Bob of oneself house par par.`
     - Carol's (`-1`) house: `did tell noun Alice noun Carol fact did visit noun Bob of za house par par.`
     - Alice's (`-2`) house: `did tell noun Alice noun Carol fact did visit noun Bob of zapre house par par.`
2. **Uniform `par`-Closed Function Framing for `of`**:
   - `of <possessor> <possessum1> [<possessum2> ...]` remains a standard variadic Semantic Construction **Function**—closing with `par` whenever nested (`is of I water par good.`, `is of wismem place par grand.`, `of noun Alice book pen par`, `of noun Alice is the book most big par par`) and closing at `.` / `stop` only when outermost in the post-sentence `voc` slot (`is did meet par good, of I friend.`).

---

## 6. Spatial, Motion, & Participant Obliques (Zero-`par` Fixed-Operand Role Functions)

All spatial prepositions and participant-role markers are **fixed-operand 0-`par` role Functions** (consuming `1` self-delimited `<expr>` operand—or `2` operands for `between <X> <Y>`—and opening `0` `par` levels, chaining directly inside any Verb or `is <Head> ... par` refinement), paired with `0`-operand deictic/directional atoms:

1. **Zero-Operand Deictic, Quantified-Location, & Vector Atoms**:
   - Speaker-anchored & distance/state atoms: **`here`** (proximal location/goal), **`there`** (distal location), **`away`** (centrifugal departure), **`elsewhere`** (*somewhere else*), **`everywhere`** (distributive scatter), **`nearby`**, **`far-away`**, **`gone`** (absent/departed), **`together`** (*all together*).
   - Radial, vertical, & cardinal vectors: **`inward`** (centripetal), **`outward`** (centrifugal), **`upward`**, **`downward`**, **`northward`**, **`southward`**, **`eastward`**, **`westward`** (alongside cardinal nouns `north`, `south`, `east`, `west`).
2. **Topological, Boundary-Crossing, Path, & Projective Role Functions (`0` `par`s)**:
   - **Containment vs. boundary crossing** (avoiding `test ... in ... out` & `: out s`): **`inside <X>`** (static interior), **`outside <X>`** (static exterior), **`into <X>`** (ingressive entry), **`out-of <X>`** (egressive exit).
   - **Two distinct *"around"*s**: **`around <X>`** (exterior perimeter encircling) vs. **`throughout <X>`** (interior perambulatory roaming).
   - **Two distinct spatial *"by"*s vs. agentive `by`**: **`beside <X>`** (static proximity) vs. **`past <X>`** (dynamic translocation past a landmark) vs. **`by <agent>`** (passive oblique agent).
   - **Contact, verticality, medium, slope, & dyadic medial**: **`on <X>`** (upper-surface support/mount), **`over <X>`** (vertical arc/above without contact), **`under <X>`** (beneath), **`against <X>`** (lateral contact/counter-force), **`through <X>`** (medium penetration), **`up <incline>`**, **`down <incline>`**, and 2-operand **`between <X> <Y>`**.
   - **Goal, approach, source, & gaze**: **`to <destOrRecipient>`** (telic destination & dative recipient, freed by `quote`/`fact`/`hyp`/`act`), **`toward <X>`** (atelic vector), **`away-from <X>`** (ablative source, avoiding `from` `seq`), **`at <X>`** (gaze target / point location).
   - **Projective & geocentric offsets**: **`in-front-of <X>`** (distinct from temporal `prior-to`), **`behind <X>`**, **`left-of <X>`**, **`right-of <X>`** (defaulting to `<X>`'s **intrinsic orientation** when `<X>` has an inherent front, and viewer/speaker-relative when `<X>` is symmetric), plus **`north-of <X>`**, **`south-of <X>`**, **`east-of <X>`**, **`west-of <X>`**.
3. **Non-Spatial Participant & Purposive Role Functions (`0` `par`s)**:
   - **`with <partner>`** (comitative accompaniment / interlocutor) vs. **`using <tool>`** (instrument).
   - **`for <beneficiary>`** (benefactive, including `for oneself`) vs. **`seeking <resource>`** / **`purpose <act-clause>`** (purposive goal).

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

1. **Canonical Numerals & First-Class Units of Measure (`measure` / `amount`)**:
   - `SpeakableOnly 3.0` prose uses canonical decimal digits (`1`, `2`, `4`, `dec 19.05` / `19 point 05`) inside `count <numExpr> <noun>` and 1-based `nth` / `enth <numExpr> <noun>` (avoiding locale-specific multi-word number-word parsing in the compiler front end, while `t { ... }` formatters render small counts idiomatically in target `Lang_*` output).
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
| Distal demonstrative (*that N* / *that [over there]*) | `yon <N>` (0-`par` det) / `cel` (pronoun; proximal `this <N>` / `cet`) | `that` (1-statement-back lexical reference) |
| Transparent sub-clauses & direct speech (*that / whether / to / "..."*) | 0-`par` `fact`, `hyp`, `act` (transparent) & 1-op `quote <expr>` (isolated), freeing `to` for *"to"* | `.to()` uses `tua`/`tuku`; bare `do ... end` (`Dc 2213 "Begin code block"`) eagerly executes |
| Imperative, prohibitive, & cohortative | 0-`par` `imp`, `please`, `dont`, `lets` on Verbs (`logout.` Function bare) | `do ... end`, `not` (`Dc 2532 "Boolean NOT"`), `let` (`Dc 2198 "Declare mutable binding"`) |
| Polar & content (`wh-`) questions | 0-`par` `quest` + `ex` / unbound `var x` (vs. existential `unknown` `Dc 8 "Unknown value"`) | `?` / `ku` (`Dc 2459 "Propagate error or absence operator"`) |
| Propositional conditional (*If P, Q*) | `imply hyp <P> par hyp <Q> par.` (+ `would` for counterfactuals) | `if <bool> do ... end` (`Dc 2448 "If conditional"`) |
| Cotemporal, durative, & prior temporal obliques | 1-op 0-`par` `during`, `till`, `prior-to`, `after`, `because` | `while` (`Dc 2449 "While loop"`), `seqfrom ... until` / `before`, spatial `in-front-of` |
| Nominal/clausal conjunction & disjunction | Variadic `union ... par` & `anyof ... par` | Boolean `and` / `or` (`Dc 2533 "Boolean AND"`, `Dc 2534 "Boolean OR"`), type `either` (`Dc 516 "Type intersection"`) |
| Mass/plural *"some"*, *"anything/nothing"*, elliptical *"one"* | `portion <N>`, `anything`/`nothing`/`anyone`/`no-one`, `such` | `some` (`Dc 2235 "Option some value"`), `none` (`Dc 2234 "Option none value"`), type `any` (`Dc 275 "Built-in type identifier: * (Object or any subtype)"`), digit `1` |
| Cardinals & 1-based ordinals on nouns | 2-op 0-`par` `count <n> <N>` & `nth` / `enth <n> <N>` | Bare `<Verb> 2 dog` 2-arg ambiguity & `Ord` trait `ord` |
| Multi-word / keyword-escaped proper names | `[spelled] multinoun ... par` (alongside 1-word `noun <W>`) | `ident ... endident` (`Dc 270 "Begin identifier"` scope-unique symbols) |
| Genderless/animacy-free 3rd-person & reflexive | 3sg `za`/`zapre`, 3pl `they`/`thepre`, reflexive `oneself`, `each-other` | 3sg-vs-3pl `they` collision & OOP `Self`/`self` |
| Containment, exit, source, & equative comparison | `inside`/`outside`/`into`/`out-of`, `away-from`, `equally <P> <Y>` | `test ... in ... out`, `: out s`, `from` (`seq`), `use`/`foreach ... as` |
