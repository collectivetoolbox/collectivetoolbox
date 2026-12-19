# EM3 Natural-Language & Speakable Grammar Capabilities Roadmap

See [`em3.md`](./em3.md) (especially Sections 1.0, 2.1, 2.2, 2.4, 2.5, 4.2b, and 9.3), [`dsl/datalog.md`](./dsl/datalog.md), and [`libraries/time-and-finance.md`](./libraries/time-and-finance.md) for the current EM3 (`f658` `.em3`) specification.

**Status**: `Design Preparation` (Requirements & Gap/Collision Analysis for Natural-Language Grammar Expansion)

---

## 0. Purpose & Architectural Constraints

EM3's Speakable Mode (`@EM3Syntax(Speakable 3.0 [Lang_*])`, `@EM3Syntax(SpeakableOnly 3.0 [Lang_*])`, `speakable { ... }`, `t { ... }`, `---`, `verb-,`, and `` `word `` / `semword <word>`) is designed so that executable programs, UI localization spans, and structured natural-language propositions share **one unified Token Dc model and prefix VSO grammar** rather than bolting on an ad-hoc natural-language DSL:

1. **Arity-independent hierarchical VSO parsing (`em3.md` Section 2.4)**:
   - Outermost statements close `1` prefix level at `.` / `;` / `stop` (or split `1` level at `voc` / `,` and `pipe`).
   - Every nested prefix call closes explicitly with `par` (or `par daun` / `par daun dato`), independent of dictionary/routine arity.
   - Zero-`par` adverbal modifiers (`doing`, `did`, `to`, ...) and fixed-operand noun modifiers/sigils (`plural`, `noun <Name>`, `var`/`ref`/`mut`) bind deterministically without opening extra `par` levels.
2. **Normative `SpeakableOnly 3.0` invariants (`em3.md` Section 9.3)**:
   - Every natural-language construct must have a canonical punctuation-free, lowercase `SpeakableOnly 3.0` form that is **100% whitespace/newline-independent**, round-trips losslessly through Token Dcs, renders deterministically across `Lang_*` target locales (`t { ... }`), and freezes its lexical/grammatical category assignments under `@pin(...)`.
3. **Strict separation of assertion, mention, quotation, and execution (`em3.md` Sections 1.0 & 2.5)**:
   - Asserting an event/statement into an `: out s` document or graph context must be structurally distinct from **mentioning** an unasserted proposition (`to ... par`), **embedding** it under a non-factive attitude or modal/conditional operator, **quoting** a speech act, or **querying** it in an interrogative.

### Baseline: What `em3.md` Already Specifies for Semantic Prose

| Capability | Current EM3 Construct (`em3.md` Section 2.5) | Current Scope & Limitations |
| :--- | :--- | :--- |
| Copula & apposition | `is A B` | Overloads attributive/appositional NP (`is noun Foobar handbook par` = *"the handbook Foobar"*) and main-clause adjectival predication (`is ... good.`). Does not yet distinguish pure existence, taxonomic subsumption, class instantiation, locative predication, or exhaustive set enumeration. |
| Clause reification | `to <verb-call>` (0-`par` adverbal modifier) | Reifies a verb call into an unasserted propositional NP (`is to dipre noun Foobar handbook par good.`). Needs clean separation from directional/recipient preposition *"to"* and irrealis/infinitival control complements. |
| Ongoing & completed aspect | `doing <verb>`, `did <verb>` (0-`par` adverbal modifiers) | Covers ongoing (`doing`) and completed (`did`) aspect; lacks prospective/intentional, immediate/urgent inceptive, future, anterior perfect vs. simple past, and restitutive (*"back"*). |
| Possession | `of <possessor> <possessum...>` | Prefix possessive (`of I water`); interaction with nested `par` closing, determiners, superlatives, and cross-clause 3rd-person coreference is not yet specified. |
| Entity coordination | `union A B` | Binary set combination (*"both A and B"*); general $n$-ary list coordination, disjunction, and distinction from boolean `and` (`&&`) need specification. |
| Number | `plural <noun>` (1-token modifier) | Indefinite pluralizer; interaction with definiteness, demonstratives, and cardinal numerals is unspecified. |
| Pronouns & proper names | `I`, `you`, `they` (3sg person), `unknown`, `that` (1-stmt-back), `noun <Name>` | Lacks 1pl, 2pl, 3pl, 3sg inanimate, gendered 3sg options, reflexives, demonstrative pronouns/determiners, negative-polarity pronouns, and multi-token foreign proper names. |
| Direct address | `, <NP>` / `voc <NP>` | Post-sentence vocative slot before `.` / `stop`. |
| Property words & action nouns | Adjective-y nouns (`good`, `grand`) & verbs-as-nouns | Adjective-y nouns denote *"something that is X"* in noun slots (`Defend I good.`); lacks general manner-adverb derivation, degree comparison, and productive antonymy. |

---

## 1. Speech Acts, Illocutionary Force, & Clause Framing

Natural-language discourse requires distinguishing the illocutionary force of a top-level (or directly quoted) clause from its propositional core:

1. **Declarative Assertion vs. Reified Proposition Mention**:
   - **Asserted event/state**: e.g., asserting a completed transitive event (`Alice opened the door.`). Evaluates/emits as an asserted statement in the active discourse or graph context.
   - **Unasserted proposition value**: An embedded or standalone proposition (`that Alice opened the door`) carrying truth-conditional participants and tense/aspect without asserting that the event occurred in the base world.
2. **Imperative, Prohibitive, & Cohortative Directives**:
   - **Positive 2nd-person imperative**: Direct command to the addressee (`Open the door.` / `Leave!`). Currently top-level `logout stop` uses a bare verb with omitted subject; transitive and intransitive imperatives need a clear rule distinguishing omitted-subject commands from declarative VSO clauses (or an explicit imperative mood marker/pronoun convention).
   - **Prohibitive (negative imperative)**: Direct command *not* to perform an action (including reflexive/oblique arguments). Must not collide syntactically with boolean prefix `not <bool-expr>` (`Dc 2532 "Boolean NOT"`).
   - **Hortative / 1st-person inclusive cohortative**: Suggesting or requesting joint action by speaker and addressee(s) (*"Let's ..."*).
3. **Interrogative Clauses (Polar & Content Questions)**:
   - **Polar (yes/no) questions**: Querying the truth of a copular classification or a verbal/possessive predication without asserting it. Note that punctuation-free `SpeakableOnly 3.0` cannot rely on `?` (which is reserved for `Dc 2459 "Propagate error or absence operator"` / `ku` in code mode and banned in `SpeakableOnly`), so interrogative force requires a spoken mood particle or interrogative verb/modifier.
   - **Content (`wh-`) questions** (binding one queried gap/variable inside an open proposition):
     - **Static location** (*where* an entity is located) and **directional goal** (*where* a moving entity is headed).
     - **Cardinality / count** (*how many* instances of a count noun satisfy a predicate).
     - **Taxonomic subtype** (*what kind/sort of* superordinate category an entity belongs to).
     - **Entity identity** (*what* an entity is).
     - **Agent / subject identity** (*who* satisfies a transitive or possessive predicate, including with superlative object NPs).
     - **Possessor identity** (*whose* possessed noun a demonstrative entity is).
4. **Direct Quotation vs. Indirect Speech**:
   - **Direct speech quotation**: Framing an attributed utterance whose payload preserves its own deictic center and illocutionary force—such as quoting an imperative command (`Alice said, “Open the door.”`)—distinct from indirect propositional reporting (`Alice said that ...`) and from inert string literals (`string ... strend`) if the quoted speech itself is meant to remain locale-independent semantic Dc prose rather than frozen raw English text.

---

## 2. Propositional Attitudes, Modality, Negation Scope, & Conditionals

The free minimal set and broader verbal-modification requirements demand clean scope ordering across attitude verbs, modals, aspect, negation, and conditionals:

1. **Non-Factive, Negative, Factive, & Control Attitude Complements**:
   - **Doxastic / epistemic belief** (`Alice believes that Bob opened the door.`): Matrix experiencer holds a propositional attitude toward an embedded finite/tensed proposition $P$ **without** entailing $P$ in the outer world.
   - **Negative propositional attitude / denial** (`Alice denies that Bob opened the door.`): Asserts rejection or asserted falsehood of $P$ by the matrix agent (raising the design choice between a dedicated negative-attitude verb vs. compositional speech/attitude + embedded negation, while preserving non-entailment of $P$).
   - **Emotive factive complement**: Matrix experiencer holds an affective state (*happy*, *sad*, etc.) toward proposition $P$, typically presupposing $P$ (contrasting with causal *"happy because $P$"*).
   - **Desiderative / irrealis subject-disjoint complement** (`Alice wants Bob to open the door.`): Matrix experiencer desires an unrealized future/potential event with an explicit embedded agent (`Bob`), distinct from tensed epistemic `that` complements.
   - **Same-subject experiential / activity complement**: Matrix experiencer enjoys or prefers performing an ongoing or habitual activity (e.g., enjoying conversing with another participant), where the matrix subject controls the unexpressed subject of the embedded activity verb.
   - **Direct event perception complement**: Matrix perceiver directly witnesses an event token in progress or to completion (witnessing an agent perform an action, as opposed to inferring the fact *that* it occurred).
2. **Epistemic, Deontic, Dynamic, & Advisory Modality + Negation Scope**:
   - **Epistemic possibility over anterior event** (`Bob might have opened the door.`): Epistemic modal scoping *outside* anterior/past aspect ($\Diamond_{\text{epistemic}}(\text{PAST}(P))$). Note `.Semantic` already has `Dc 467 "Maybe value"` and `Dc 348 "Ambiguous values"` for uncertain values; clause-level epistemic modality must compose cleanly with `did`/anterior aspect.
   - **Four non-epistemic modal flavors & their exact interaction with negation**:
     - **Deontic / strong obligation** (*must*): Under negation (*must not*), natural language scopes obligation **over** negation ($\Box_{\text{deontic}} \neg P$, prohibition), *not* $\neg \Box P$ (mere absence of obligation).
     - **Deontic permission** (*may*): Granting or stating permission ($\Diamond_{\text{deontic}} P$); under negation (*may not*), negation scopes **over** permission ($\neg \Diamond_{\text{deontic}} P$, denial of permission).
     - **Dynamic / intrinsic ability** (*can*): Stating capability ($\Diamond_{\text{ability}} P$); under negation (*can not*), negation scopes **over** ability ($\neg \Diamond_{\text{ability}} P$, inability).
     - **Advisory / weak obligation** (*should* / *should not*): Normative recommendation scoping **over** negation ($\Box_{\text{advisory}} \neg P$).
   - **Architectural lesson for EM3 prefix modifiers**: Because adverbal modifiers chain left-to-right before the verb (`[modifier...] verb`), placing a spoken clausal negation particle before vs. after a modal adverbal modifier (`not may <verb>` vs. `must not <verb>`) can make modal-negation scope **100% compositional and unambiguous** instead of reproducing English's irregular scope inversion!
3. **Clausal Negation & Negative-Polarity / Universal Negation**:
   - **Declarative event and copular negation**: Negating past/present verbal events and locative/possessive copular states without colliding with StageR boolean `not <bool-expr>` (`Dc 2532 "Boolean NOT"`).
   - **Universal negation / negative-polarity arguments**: Expressing zero-occurrence over an open domain under negated ability/event predicates (e.g., an inanimate subject being unable to perceive *anything* $\equiv \neg \Diamond \exists x.\,\text{perceive}(s, x)$).
4. **Conditional / Hypothetical Propositions**:
   - **Event/propositional implication** (`If Bob opened the door, the alarm sounded.`): Links a protasis proposition $P$ (potentially past/counterfactual/open) to an apodosis proposition $Q$ without asserting $P$.
   - **Collision with programming `if`**: In EM3 code/Speakable control flow, `if <bool-expr> do ... end` (`Dc 2448 "If conditional"`) branches imperative execution on a `bool`. A natural-language conditional proposition asserts a semantic implication/dependency between two propositions rather than branching program control flow.

---

## 3. Copular, Existential, Taxonomic, & Enumerative Predications

Currently `em3.md` Section 2.5 gives `is A B` two roles: main-clause adjectival predication (`is ... good.`) and nested appositional/attributive modification (`is noun Foobar handbook par` = *"the handbook Foobar"*). Full semantic coverage requires distinguishing six distinct non-verbal/copular predication types (several of which already map directly onto `.Semantic:Relationship` Dcs):

1. **Pure Existential Predication (1-Place)**:
   - Asserting that a specific entity exists (1-argument predicate over an NP, distinct from 2-argument `is A B` and from existential quantification *"there exists an $x$ such that..."*).
2. **Taxonomic Subsumption & Generic Class Membership**:
   - Stating that every member (or a generic exemplar) of species/subtype $A$ belongs to superordinate class $B$ (corresponding in the graph ontology to `Dc 587 "Is a subtype of"`, or `Dc 586 "Is an instance of"` when classifying an individual entity).
3. **Class Instantiation / Exemplification**:
   - Stating that at least one (or a counted `1`) member of superordinate class $B$ is an instance of subtype $A$ (inverting subject/predicate specificity relative to generic subsumption).
4. **Property / Adjectival Attribution**:
   - Predicating an intrinsic or transient property (color, size, distance, age, affective state) of an entity (`Dc 584 "Has a"` / `Dc 610 "Has value"`, or 2-place `is <entity> <property>`).
   - **Disambiguation requirement**: When `is A B par` is nested inside an argument slot, EM3 must distinguish whether it denotes a **modified noun phrase** (*"the $B$-ish $A$"*, as in `is noun Foobar handbook par`) vs. a **reified proposition** (*"that $A$ is $B$"*, currently distinguished by prefixing `to`: `to is A B par`).
5. **Locative & Deictic-State Predication**:
   - Predicating where an entity is located—either via a spatial relation phrase (containment, proximity, support) or a 1-place deictic/locative predicate (proximal, distal, elsewhere, scattered everywhere, distant, absent/departed, gathered together).
   - **Design choice**: Whether spatial prepositions/locatives act directly as main-clause verbs in VSO position (eliminating a vacuous copula) or attach as second argument to a locative/general copula.
6. **Equative & Exhaustive Set Enumeration**:
   - Identifying a definite, cardinality-specified collection (*"the $N$ members of category $C$"*) with an exhaustive conjoined list of $N$ named members (`Dc 585 "Is equal to"`).

---

## 4. Nominal Reference, Determiners, Quantifiers, Proper Names, & NP Modification

1. **Definiteness, Specificity, & Generic Reference**:
   - Current Speakable prose leaves bare nouns unmarked (`handbook`, `plural handbook`). Natural-language test coverage requires distinguishing:
     - **Definite specific** singular and plural referents (*the* contextually unique or previously introduced entity/group, e.g., `the door` and `the alarm` in the free minimal set).
     - **Indefinite specific** singular and plural referents (introducing a new discourse referent).
     - **Generic / kind-level** reference (referring to a species or class as a whole).
2. **Demonstrative Determiners & Standalone Demonstrative Pronouns**:
   - **Four-way proximal/distal $\times$ singular/plural contrast**:
     - Adnominal demonstrative determiners modifying a head noun (*this $N$*, *that $N$*, *these $N$s*, *those $N$s*).
     - Standalone demonstrative pronouns in subject/object position (*this*, *that*, especially in copular identification and classification questions).
   - **Critical keyword collision with `that` (`em3.md` Section 2.5)**: `that` is currently reserved in Speakable and Flexible modes as the **deterministic 1-statement-back lexical result/proposition reference**. Distal demonstrative determiners (*"that $N$"*) and distal demonstrative pronouns (*"what is that?"*) require separate dedicated lexemes so `that` remains 100% deterministic.
3. **Quantifiers, Numerals, & Pro-Forms**:
   - **Adnominal cardinal numerals**: Exact integer counts (`1`, `2`, `4`, ...) modifying count nouns, both in main clauses and inside relative clauses or equative headers (raising whether Speakable semantic NPs use bare digits `2`, typed integers, or spoken cardinal words, and whether an explicit numeral suppresses or co-occurs with `plural`).
   - **Partitive / mass indefinite quantifier**: Unspecified nonzero quantity of a mass or plural noun (*some*)—**collides** with the `option` variant constructor keyword `some` (`Dc 2235 "Option some value"`) in Speakable code!
   - **Universal & collective quantification**: Distributive universal (*all*) vs. collective/group togetherness (*all together*).
   - **Negative-polarity / free-choice indefinite pronoun**: Open-domain inanimate indefinite (*anything*) under negation, modals, or questions (distinct from `any`, the spoken keyword for `Dc 275 "Built-in type identifier: * (Object or any subtype)"`).
   - **Elliptical nominal pro-form (*"one"*)**: Headless or anaphoric count-noun placeholder modified by an adjective or superlative (e.g., *"my X is the smallest one"*) recovering its noun category from discourse context without repeating the head noun.
4. **Proper Names & Unassimilated Foreign Names**:
   - Currently `noun <Name>` (`em3.md` Sections 2.2 & 2.4) consumes **1** following word token (`noun Alice`, `noun Bob`, `noun Ronald`).
   - Grammar coverage requires:
     - **Multi-word personal/historical names** (given name + surname, titles, or names with spaces/diacritics/non-native phonology) without forcing programmatic `$ident ... endident` variable sigils.
     - **Safe escape when a proper name collides with an EM3 reserved word or `Lang_*` keyword** (`stop`, `par`, `daun`, `do`, `end`).
     - **Nominal coordination**: Binary and $n$-ary conjunction of proper names and NPs (`union` currently takes two operands; list-level NP conjunction for 2, 3, or 4+ items must stay distinct from boolean `and` `Dc 2533 "Boolean AND"`).
5. **Internal Noun-Phrase Modification & Stacking**:
   - **Single & stacked attributive adjectives**: Modifying a noun simultaneously by multiple gradable/non-gradable properties (e.g., size + color on a definite noun) with deterministic scoping and no ambiguity against predicative `is`.
   - **Adnominal spatial / prepositional modifiers**: Restricting a head noun by its static spatial relation to another landmark NP (e.g., *"the person on the mount"* acting as a single transitive subject argument).
   - **Restrictive relative clauses**: Modifying a head noun by an embedded finite clause in which the head noun fills a syntactic/semantic role (subject, object, possessor, oblique)—requiring an explicit relativizer + gap/resumptive-pronoun mechanism (analogous to `Dc 639 "This element"` or a relative pronoun) closed deterministically with `par`.

---

## 5. Pronouns, Possession, Reflexivity, & Coreference Disambiguation

1. **Expanded Personal Pronoun Paradigm**:
   - Current Speakable prose (`em3.md` Section 2.5) defines only `I` (1sg), `you` (2sg), `they` (3sg animate/person, used even where English uses *"it"*), and `unknown`.
   - Full corpus expressiveness requires addressing:
     - **Person $\times$ Number**: 1st singular vs. **1st plural** (*we*, plus whether inclusive vs. exclusive 1pl is distinguished); 2nd singular vs. **2nd plural** (*you all*); 3rd singular vs. **3rd plural** (*they [pl]*, currently colliding with 3sg `they`!).
     - **3rd-Person Animacy & Gender**: Whether EM3 provides optional/explicit 3sg masculine, 3sg feminine, 3sg gender-neutral animate/person, and 3sg inanimate/non-person pronouns (or modifiers on a base 3rd-person pronoun) so translations from gendered or animacy-distinguishing discourse preserve referent tracking losslessly.
2. **Reflexive (& Reciprocal) Anaphors**:
   - Dedicated locally bound reflexive arguments across person/number (1sg, 2sg, 3sg, 1pl, 2pl, 3pl) capable of filling:
     - Direct object position (e.g., perceiving oneself in a reflective medium).
     - Indirect object / recipient position in ditransitives.
     - Oblique / addressee position (including under prohibitive imperatives).
     - Small-clause / causative patient position (causing oneself/themselves to enter a state).
3. **Adnominal & Predicative Possession**:
   - **Adnominal genitives**: Both full lexical possessor NPs (with determiners) and the complete pronominal possessor paradigm modifying singular/plural possessum nouns—including composition with superlative modifiers (*"the owner's largest item"*).
   - **Prefix arity & `par` rule for `of`**: `em3.md` Section 2.5 mentions `of I water` and `of A B C` (*"A's B and C"*); when an `of` phrase appears as the first argument of a multi-argument verb, fixed-2-operand `of <possessor> <possessum>` (0 `par`, using `union` when possessing multiple items) vs. variadic `of ... par` must be fixed unambiguously!
   - **Verbal possession predicate (*"have"*)**: Transitive stative possession verb (asserted, negated, questioned in polar and *"how many"* questions, and relativized).
4. **Cross-Clausal 3rd-Person Coreference Disambiguation (Obviation / Binding)**:
   - When a matrix clause with a 3rd-person subject embeds a perception, speech, or attitude complement with a *second* distinct 3rd-person subject, an adnominal 3rd-person possessor inside the embedded clause is notoriously ambiguous in English (referring either to the **matrix subject** or to the **embedded clause subject**).
   - EM3 must provide a **zero-ambiguity** grammatical mechanism—such as proximate vs. obviative/fourth-person pronouns, logophoric/clause-mate vs. matrix-bound possessives, or lightweight spoken discourse-referent tags—so both readings have distinct, unambiguous `SpeakableOnly` representations.

---

## 6. Tense, Aspect, Aktionsart, Voice, & Valency Alternations

1. **Fine-Grained Aspectual & Temporal Modifiers**:
   - Beyond `doing` (ongoing progressive) and `did` (completed past), the required verbal system distinguishes:
     - **Ongoing / progressive present**: Event currently underway at utterance time.
     - **Prospective / intentional near-future**: Event planned or imminently about to begin (*"about to / intending to"*).
     - **Immediate / urgent inceptive**: Expressing immediacy or urgency of departure/action right now.
     - **Stative / habitual / general present**: Unmarked or stative present for perception, location, possession, and generic truths.
     - **Simple past vs. anterior / experiential perfect**: Distinguishing a bounded past event (`did`) from current relevance / anterior perfect (*"has seen"*), plus composition under epistemic modals (`might have opened`).
     - **Future tense**: Predictive or scheduled future events (*"will"*).
     - **Restitutive / reditive directional-aspectual modifier (*"back"*)**: Returning to an earlier location or restoring a prior state (composing with motion verbs in temporal and causal clauses).
2. **Voice, Valency, Benefactives, & Causatives**:
   - **Monotransitive & ditransitive frames**: Standard `[verb, agent, patient]` (e.g., `Alice opened the door.`) and 3-participant transfer `[give, agent, theme, recipient]` (or oblique recipient marker).
   - **Passive voice (with explicit agent)**: Promoting the patient to subject while expressing the agent obliquely (*"was seen by X"*), or deciding how EM3 represents passive voice vs. canonical active propositions with information-structure focus metadata.
   - **Benefactive vs. autobenefactive (middle voice)**: Distinguishing performing a constructive/transfer action **for another beneficiary** vs. **for one's own benefit** (classic Indo-European/Greek middle-voice distinction).
   - **Causative resultatives**: Causing a patient (another participant or a reflexive self) to transition into an adjectival property state (*"make X [un]happy"*).

---

## 7. Deictic Locations, Spatial Relations, Motion Paths, & Inter-Clausal Subordination

A major portion of natural-language clause structure lies in spatial, directional, participant-role, and temporal/causal modifiers—including sharp distinctions where English reuses a single surface preposition for two or more distinct semantic relations:

1. **Deictic & Quantified Spatial State/Goal Predicates**:
   - **Speaker-anchored deictics**: Proximal static location (*here* = at speaker's location), proximal motion goal (*here* = approaching speaker), distal location (*there* / *over there*), centrifugal motion away from deictic center (*away*).
   - **Indefinite, universal-distributive, distance, & absence states**: Unspecified alternative location (*somewhere else*), distributive scatter across space (*everywhere*), scalar proximity/remoteness (*near*, *far away*), absence/departure state (*gone*), and collective co-location (*all together*).
2. **Topological, Boundary-Crossing, & Path Relations**:
   - **Containment vs. boundary crossing**:
     - Static interior containment (*in* — **note** `in` is an inline-test keyword `test ... in ... out ...` in EM3!).
     - Static exterior exclusion (*outside of* / not inside).
     - Ingressive boundary-crossing motion (*into* = entering an enclosure).
     - Egressive boundary-crossing motion (*out of* = exiting/leaving an enclosure — **note** `out` is a return-stream keyword `: out s` in EM3!).
   - **Two distinct *"around"* relations (must not be conflated)**:
     - **Circumferential / exterior path**: Moving along an outside perimeter encircling a landmark.
     - **Perambulatory / interior roaming**: Moving about aimlessly or throughout the interior of an enclosed landmark.
   - **Static adjacency vs. dynamic passage (*"by"*)**:
     - **Static proximity**: Located near or adjacent to a landmark.
     - **Translocation past a landmark**: Passing/moving past an explicit landmark or implicit deictic observer.
   - **Verticality, surface contact, & medium traversal**:
     - Upper-surface contact/support (*on* / *upon*, including riding/mounted support).
     - Vertical traversal without contact (*over* = arcing/jumping above an obstacle).
     - Inferior vertical position/path (*under* = beneath a landmark).
     - Lateral contact / counter-force (*against* = standing/leaning in contact with a vertical landmark).
     - Medium penetration (*through* = traversing a substance or volume).
     - Slope / elevation vectors: Ascending an incline (*up*) vs. descending an incline (*down*).
     - Dyadic medial position (*between $X$ and $Y$* = taking a 2-landmark coordinate/pair).
3. **Vector Orientation, Frames of Reference, Geocentric Axes, & Radial Motion**:
   - **Goal, approach, & source vectors**:
     - Telic destination goal (*to* a destination — **collides** with `to` clause nounifier in `em3.md` Section 2.5!).
     - Atelic directional vector (*toward* a landmark).
     - Ablative source departure (*away from* a landmark — **note** `from` is a destructuring/sequence keyword in EM3!).
     - Perceptual / gaze orientation (*at* = directing visual attention toward a target).
   - **Longitudinal & lateral projective frames** (requiring clarity on intrinsic landmark orientation vs. viewer-relative perspective):
     - Spatial anterior (*in front of* / spatial *before* — must be kept distinct from temporal *before*!).
     - Spatial posterior (*behind*).
     - Lateral sinistral (*to the left of*) and dextral (*to the right of*).
   - **Geocentric / cardinal directions**:
     - Static cardinal offset (*to the north [of anchor]*) vs. dynamic cardinal motion vector (*northward*, generalizable across all cardinal axes).
   - **Multipolar radial vectors**:
     - Centripetal convergence (*inward* = moving toward a center from one or many directions) vs. centrifugal divergence (*outward* = moving away from a center).
4. **Non-Spatial Participant & Purposive Obliques**:
   - **Recipient** (dative target of transfer), **Benefactive** (*for* the use or benefit of an entity), **Purposive resource/goal** (*for* obtaining an object or achieving an end — **note** `for` is used in `impl Interface for Type` and `pattern ... for Type`), and **Comitative / Interlocutor** (*with* an accompanying co-participant or conversational partner — **note** `with` is used in `impure with ...`!).
5. **Temporal, Coincident, & Causal Inter-Clausal Subordinators**:
   - **Sequential temporal ordering**: Event $A$ occurring *before* event $B$ vs. *after* event $B$ in time.
   - **Durative terminal boundary (*"until"*)**: Matrix state/activity persists up to the onset of boundary event $B$ (**collides** with `seqfrom ... until` in `Speakable`!).
   - **Simultaneity / cotemporality (*"while"*)**: Event $A$ occurs concurrently during ongoing activity $B$ (**collides** with `while <cond> do ... end` loop!).
   - **Causal explanation (*"because"*)**: Event or affective state $A$ holds as a causal consequence of fact/event $B$.

---

## 8. Gradability, Antonymy, Manner Modification, & Comparison

1. **Productive Property Polarity / Antonymy**:
   - Deriving contrary or privative property predicates (e.g., *happy* $\leftrightarrow$ *unhappy*) either via a productive antonym modifier/prefix in the semantic lexicon or explicit paired graph concepts, distinct from mere clausal negation (*"not happy"* vs. *"unhappy"*).
2. **Manner Adverbs vs. Adverbal Aspect/Modal Modifiers**:
   - `em3.md` Section 2.5 explicitly notes that adjective-y nouns in noun slots mean *"something that is X"* (`Defend I good.` = defending that which is good, **not** *"defending well"*), and existing 0-`par` adverbal modifiers (`doing`, `did`, `to`) are closed grammatical aspect/reification operators.
   - Natural-language verb modification requires a clean way to turn gradable property concepts (such as speed: *slow* $\to$ *slowly*, *quick* $\to$ *quickly*) into **event-manner modifiers** without confusing them with core verb arguments or requiring a combinatorial explosion of separate adverb lexemes.
3. **Gradable Comparison Constructions**:
   - **Equative degree**: Subject $X$ possesses gradable property $P$ to the same degree as standard $Y$ (*"as $P$ as $Y$"* — **note** `as` is used in `use ... as ...` and `foreach ... as ...`).
   - **Approximative equative degree**: Degree modifier scoping over an equative (*"almost as $P$ as $Y$"*).
   - **Comparative degree**: Subject $X$ exceeds (or falls below) standard $Y$ along dimension $P$ (*"more $P$ than $Y$"* / *"$P$-er than $Y$"*).
   - **Superlative degree**: Selecting the unique extremum along dimension $P$ within an explicit comparison domain—composing both with **possessives + explicit head nouns** (*"the person's most-$P$ category"*) and with **elliptical pro-forms** (*"the most-$P$ one"*).

---

## 9. Lexical, Numeric, Measurement, Temporal, & Color Systems in EM3

Standard typological evaluations of a language also examine five foundational domain systems—most of which already have concrete substrates in Collective Toolbox and `em3.md` that Speakable natural-language prose should connect to directly rather than reinventing:

1. **Numeral Base & Spoken Number Words**:
   - **Existing substrate**: Binary Dc numbers use base-64 `f358` (`DcNumberB64Int`) inside `Dc 6 "Begin number"`..`Dc 7 "End number"`, while `.em3` source literals default to **base-10 (decimal)** (`f374` `DecimalNumeral`, alongside `0x` hex `f375`, `0o` octal `f373`, `0b` binary `f372`, and general `f350` `BaseNNumeral`).
   - **Open Speakable grammar question**: How natural-language cardinal and ordinal words (*one*, *two*, *four*, *first*, ...) in `SpeakableOnly 3.0` prose relate to bare decimal digits (`1`, `2`, `4`) and typed numeric literals (`u32 2`).
2. **Weights, Measures, & Dimensional Quantities**:
   - **Existing substrate**: `em3.md` Section 4.2b already defines first-class graph-backed **Units of Measure** (`unit Meter;`, `unit Second = @f488@;`, `Num/<UnitExpr>`), with SI/ISO base and derived units stored as pinned graph entities.
   - **Open Speakable grammar question**: Surface phrasing for natural-language measure phrases (*"three meters of..."*, *"five kilograms"*) in Speakable prose and whether they construct typed `Num/<UnitExpr>` values or semantic quantity spans.
3. **Time Measurement, Clocks, Calendars, & Seasons**:
   - **Existing substrate**: `std/time` ([`libraries/time-and-finance.md`](./libraries/time-and-finance.md)) specifies proleptic ISO-8601 `Date`, `Time`, `Instant` (`i128` ns), `ZonedDateTime` (pinned IANA tz), `Duration`, `Period`, `DateRange`, and `IsoWeek`, backed by `Dc 9 "Gregorian calendar identifier"`, `Dc 390 "Begin time moment description"`..`Dc 391 "End time moment description"`, `Dc 393 "Begin date magnitude description"`..`Dc 394 "End date magnitude description"`, and `Dc 395 "Begin date duration description"`..`Dc 396 "End date duration description"`.
   - **Open Speakable lexicon item**: Seasonal cycle concepts (temperate 4-season cycle and/or regional/astronomical calendar divisions) and natural-language temporal expressions in the pinned semantic dictionary.
4. **Color Space & Basic Color Terms**:
   - **Existing substrate**: `src/formats/dcdata/data-src/categories/colors.csv` already allocates the six opponent-process primary `.Colors` Document Characters: `Dc 288 "Red"`, `Dc 289 "Green"`, `Dc 290 "Blue"`, `Dc 291 "Yellow"`, `Dc 292 "Black"`, and `Dc 293 "White"` (plus platform label palettes).
   - **Open Speakable lexicon question**: How the semantic dictionary partitions perceptual color space beyond the six opponent primaries (basic named color terms vs. compositional hue/lightness/chroma modifiers or continuous color coordinates).
5. **Core Semantic Lexicon Coverage Checklist**:
   - Beyond structural combinators, full test-corpus coverage requires pinned System-block concept entries (`l<id>` graph entities with `Lang_*` lexicalizations) across:
     - **Modals**: ability, permission, strong obligation, weak/advisory obligation, epistemic possibility.
     - **Core event & state verbs**: existence/copula, possession, perception, locomotion (general motion, walking, jumping, entering, departing), posture, transfer, consumption (eating, drinking), construction, causation, communication, cognition/belief, desire, denial, affection/preference.
     - **Spatial & deictic terms**: proximal/distal places, universal/indefinite locations, lateral/longitudinal/vertical/cardinal axes, radial vectors.
     - **Determiners, quantifiers, & connectives**: proximal/distal demonstratives, definite/indefinite articles or markers, universal/partitive/negative-polarity quantifiers, nominal/clausal conjunction & negation.
     - **Core nouns & gradable adjectives**: basic animate/human, domestic/natural fauna & flora, landscape/shelter/substance nouns, and core gradable dimensions (size, distance, age, affect, speed, color).

---

## 10. Keyword Collisions & Agenda for the `/grill-me` Design Session

Several high-frequency English grammatical words already have reserved meanings in `@EM3Syntax(Speakable 3.0)` / `@EM3Syntax(SpeakableOnly 3.0)` / `@EM3Syntax(Flexible 3.0)`:

| Natural-Language Function Needed | Colliding EM3 Token (`em3.md`) | Current EM3 Meaning |
| :--- | :--- | :--- |
| Distal demonstrative (*that $N$*, *what is that?*) & finite complementizer (*believes that...*) | `that` | Deterministic 1-statement-back lexical result/proposition reference (`em3.md` Section 2.5); `to` is currently the clause nounifier |
| Motion destination & dative recipient (*to*) | `to` | Zero-`par` adverbal clause nounifier (`to <verb-call>`) |
| Conditional proposition (*if $P$, $Q$*) | `if` | Imperative boolean branch `if <bool-expr> do ... end` (`Dc 2448 "If conditional"`) |
| Clausal / verbal / constituent negation | `not` | 1-operand boolean `not <bool-expr>` (`Dc 2532 "Boolean NOT"`) |
| Nominal & clausal conjunction | `and`, `or` | Short-circuit boolean `&&` / `\|\|` (`Dc 2533 "Boolean AND"`, `Dc 2534 "Boolean OR"`); `union` is binary set combination |
| Cotemporal subordinator (*while*) | `while` | Imperative loop `while <bool-expr> do ... end` (`Dc 2449 "While loop"`) |
| Durative boundary subordinator (*until*) | `until` | Lazy sequence stop predicate `seqfrom ... until` |
| Partitive / mass quantifier (*some*) | `some` | `option/<T>` constructor `some <expr>` (`Dc 2235 "Option some value"`) |
| Spatial/ablative/purposive/comitative/equative prepositions (*in*, *out*, *from*, *with*, *for*, *as*) | `in`, `out`, `from`, `with`, `for`, `as` | Inline `test ... in ... out`, `: out s`, `let ... from` / `seqfrom`, `impure with`, `impl ... for`, `use ... as` / `foreach ... as` |
| 3rd-person plural vs. singular pronoun | `they` | Currently defined as 3rd-person *singular* with person connotation (`em3.md` Section 2.5) |
| Interrogative punctuation (`?`) | `?` / `ku` | Error/absence propagation (`Dc 2459 "Propagate error or absence operator"`); `?` banned in `SpeakableOnly 3.0` |

### Suggested Walkthrough Order for the Next `/grill-me` Session

1. **Semantic Representation Target**: What type and Token Dc representation does a Speakable natural-language sentence evaluate to (reified proposition/event value vs. `: out s` document span vs. graph statement triples), and how are **asserted** top-level clauses distinguished from **mentioned/embedded** propositions, **questions**, and **imperatives/quotes**?
2. **Copula (`is`) Decomposition**: Should `is` remain polysemous or split across existence, taxonomic subsumption (`Dc 587 "Is a subtype of"`), instance classification (`Dc 586 "Is an instance of"`), property attribution, locative predication, and set enumeration (`Dc 585 "Is equal to"`)—and how are attributive NPs distinguished from clauses?
3. **Verb Spine (Tense, Aspect, Modality, Negation, & Voice)**: Compositional ordering of 0-`par` adverbal modifiers (`doing`, `did`, perfect, future, prospective, urgent, modals, clausal negation, restitutive *back*, passive/middle/causative) so modal-negation scope (`must not` vs. `may not` / `can not`) is 100% transparent.
4. **Clause Embedding, Direct Speech, Conditionals, & Subordinators**: Framing epistemic/doxastic (`believes`/`denies`), emotive (`sad that`), desiderative/control (`wants X to...`, `likes V-ing`), direct perception (`saw X V`), direct speech (`said, “...”`), conditional (`If P, Q`), and temporal/causal (`until`, `while`, `before`, `after`, `because`) clauses without colliding with `if`/`while`/`until`/`to` keywords.
5. **Noun Phrases, Determiners, Numerals, Proper Names, & Relatives**: Definiteness, proximal/distal demonstratives (avoiding `that` collision), `some`/`all`/`anything`/`one`, cardinal numerals + `plural`, multi-word foreign proper names (`noun ...`), stacked adjectives, and restrictive relative clauses.
6. **Pronouns, Possession (`of` Arity), Reflexives, & Obviation**: Complete person/number/animacy/gender pronoun table, reflexive anaphors, fixed vs. variadic `of`, and the exact zero-ambiguity mechanism for cross-clause 3rd-person coreference disambiguation.
7. **Spatial/Oblique Relations, Manner Adverbs, & Comparatives**: Prepositional/oblique attachment in VSO (`par` framing vs. fixed-arity role markers), manner derivation from property words, and equative/approximative/comparative/superlative syntax.
8. **Numbers, Units, Time/Seasons, & Color Space**: Connecting `SpeakableOnly` number words, `unit`, `std/time`, and `.Colors` Dcs (`Dc 288 "Red"`..`Dc 293 "White"`) to the natural-language lexicon, and confirming whether **all** new lexical items can live as System-block `l<id>` entities (requiring **zero** unapproved Short Dc allocations unless a new core syntactic Token Dc is explicitly desired and approved).
