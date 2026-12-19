# EM3 Standard Library: Accumulating Validation, Patch Semantics, & Data Policies (`std/validate`, `std/patch`)

See [`../em3.md`](../em3.md) for the core EM3 language specification.

While `?` propagation short-circuits on the first failure in procedural code, enterprise imports, ERP integrations, and bulk spreadsheets require **accumulating every independent field/row error in a single pass** and distinguishing absent, cleared, blank, and invalid inputs without a universal `null`:

## 1. Accumulating Validation (`Validation/<T, E>` & `validate { ... }`)
1. **`Validation/<T, E>` sum type**:
   ```text
   enum Validation/<T, E> {
       Valid(T),
       Invalid(NonEmpty/<E>)
   }
   ```
2. **Applicative `validate { ... }` macro builder (without category-theory ceremony)**:
   - Evaluates independent field/record validations (`result/<F, E>` or `Validation/<F, E>`) without short-circuiting, returning `Valid(Target(...))` when all succeed or `Invalid($allIssues)` preserving deterministic field/row order when one or more fail:
     ```text
     fn validateCustomer(RawCustomer &row): Validation/<Customer, ImportIssue> {
         return validate {
             Customer(
                 id: parseCustomerId(&row.id),
                 name: parseName(&row.name),
                 email: parseEmail(&row.email),
                 region: parseRegion(&row.region)
             )
         };
     }
     ```
   - **Dependent `const` bindings inside `validate { ... }` (zero duplicate parsing or placeholder fallbacks)**: A `validate { ... }` block may bind validated intermediate values (`const $date = parseEffectiveDateCell($doc, $idx, &raw.effectiveFromIso);`) ahead of the final record constructor (`effectiveFrom: $date, intakeIsoWeek: $date.isoWeek()`): if `$date` fails validation, its `ImportIssue` is accumulated and any downstream field expression referencing `$date` is automatically skipped without producing spurious secondary errors—while all unrelated independent field validations in the same `validate { ... }` block still run and accumulate their diagnostics. `.toResult()` converts `Validation/<T, E> -> result/<T, NonEmpty/<E>>`.
3. **Graph- & document-linked structured diagnostics (`ImportIssue`)**:
   - Standard diagnostic records link directly to the originating graph `Node`, sheet/table, row index, cell/field path, validation rule `: @dc`, raw input value, optional proposed fix, and `@pin(...)` snapshot—allowing the Collective Toolbox workspace to render validation failures as clickable inline annotations directly on the source spreadsheet or import preview.

## 2. Explicit Missing, Unchanged, Clear, Blank, Invalid, & Unknown Types
Instead of conflating distinct business states under `null`, `std/patch` provides composable value types:
1. **`Patch/<T>` & structural `PatchOf/<Record>`**:
   - `enum Patch/<T> { Unchanged, Clear, Set(T) }` separates *"field omitted from update payload (`Unchanged`)"* from *"explicitly clear field (`Clear`)"* and *"set new value (`Set($v)`)"* (including `Set("")` or `Set(0)`).
   - `PatchOf/<Record>` derives a typed update shape over `struct` / `r/{...}` fields using `.d.ts` compile-time record operators (`Patch/<U>` on clearable `option/<U>` fields, and `Unchanged | Set(F)` on non-clearable required fields).
2. **Raw tabular import cells (`Cell/<T>`, Speakable/Flexible alias `Zell/<T>`)**:
   - `enum Cell/<T> { Missing, Blank, Value(T), Invalid(s) }` (canonical `Cell` in `Strict 3.0`, with `Zell` / `zell` as its `Speakable`/`Flexible` alias avoiding `sel`/`sell` homophony) preserves the distinction between a missing column, whitespace-only cell, parsed value, and unparseable raw cell text during staging and reconciliation.
3. **Domain-level unknown vs. inapplicable attributes (`FieldPresence/<T>`)**:
   - `enum FieldPresence/<T> { Known(T), Unknown, NotApplicable }` models domain attributes where *"a real-world value exists but is not currently known (`Unknown`)"* must stay distinct from *"this attribute does not apply to this entity category (`NotApplicable`, e.g. spouse tax ID on a corporate vendor)"*—preventing `option/<T>::none` from conflating missing knowledge with structural inapplicability in joins, linkage evidence, and regulatory reports.
4. **Forward-compatible external enumerations (`ExternalValue/<E>`)**:
   - `enum ExternalValue/<E> { Known(E), Unknown(s) }` preserves unrecognized future status/category codes from external ERP systems losslessly across import/export round-trips instead of rejecting whole documents.

## 3. External Identifiers, Versioned Normalization, Collation, & `Sensitive` Metadata
1. **Type-safe non-numeric external identifiers**:
   - Identifiers that contain digits without supporting arithmetic (`brand CustomerNumber = pic"X(10)";`, `brand PostalCode = pic"X(12)";`, `brand Sku = pic"X(18)";`) preserve leading zeros, significant fixed-width padding, and nominal type safety.
2. **Explicit, pinned normalization & collation policies**:
   - Domain normalizers (`normalizeName`, `normalizeAddress`, `normalizePhone($raw, $country)`) and explicit `Collation` comparators (`Binary`, `CaseInsensitive`, `Locale(Lang_*)`, `NaturalNumeric` ordering `"Item2"` before `"Item10"`, and custom business orderings) are pure, versioned graph routines whose behavior is frozen by `@pin(...)` and shared directly between `std/table` sorting and `report` monotonic control-break checks.
3. **Declarative `Sensitive` field metadata (distinct from `Secret/<T>`)**:
   - Whereas `Secret/<T>` (`Affine`, non-copyable, non-serializable, zeroized) protects credentials and cryptographic keys, copyable enterprise PII/PHI fields (`SSN`, tax IDs, bank account numbers, salaries) use `Ordinary` values annotated with schema-level `Sensitive` metadata governing default workspace masking, audit logging, and export redaction without breaking value copying or table joins.
