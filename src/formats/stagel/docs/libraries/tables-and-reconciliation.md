# EM3 Standard Library: Relational Tables, Reconciliation, & Change Sets (`std/table`, `std/reconcile`)

See [`../em3.md`](../em3.md) for the core EM3 language specification and [`../dsl/report.md`](../dsl/report.md) for `report` and `pic`.

## 1. Spreadsheet & Relational Table Pipelines (`std/table`)
Built in Tier 2 EM3 atop nominal `struct`s, `r/{...}` closed record shapes, `.d.ts` `keyof`/`Pick`/`Omit` shape operators, Units of Measure, and trailing-block `code` macros (`Table/<Row>` and `sheet { ... }` reactive DAG column/cell formulas) with **zero** extra core grammar keywords, piping directly into `report` and `std/chart` and serializing as semantic Dc table frames (`s`).

1. **Cardinality-checked joins (preventing silent duplicate-key row multiplication)**:
   - Joins (`innerJoin`, `leftJoin`, `rightJoin`, `fullJoin`) require or default to an explicit expected **`JoinCardinality`** (`OneToOne`, `OneToMany`, `ManyToOne`, `ManyToMany`):
     ```text
     const $enriched = $orders.leftJoin(
         &customers,
         on: "customerId",
         cardinality: ManyToOne
     )?;
     ```
   - If `&customers` contains unexpected duplicate `"customerId"` keys under `ManyToOne` or `OneToOne`, the join returns a structured `DuplicateJoinKey` error listing the offending keys and row provenance rather than silently duplicating order amounts; deliberate Cartesian/many-to-many joins must write `cardinality: ManyToMany`.
2. **Core enterprise wrangling & window operations**:
   - Set & audit joins: `antiJoin` (records missing from target system), `semiJoin` (records present in target system), `fullJoin` (two-way reconciliation), and temporal `asOfJoin` (matching the latest effective historical record at each event's `Date`/`Instant`).
   - Grouping, deduplication, & reshaping: `groupBy`, `distinctBy`, `duplicatesBy` (extracting unexpected duplicate-key clusters for review), `partition` (splitting valid vs. exception rows), `pivot` / `unpivot`, `runningTotal` (ledger/inventory balances), `lag` / `lead`, and `diffBy`.
3. **Zero-copy table refinement views (`UniqueBy` & ordered-tuple `SortedBy`)**:
   - `UniqueBy/<Row, Keys>` and `SortedBy/<Row, KeySpecTuple, CollationPolicy = Collation::Binary>` wrap `Table/<Row>` with zero physical copy after validation or sorting: `SortedBy` encodes its sort keys as an **ordered tuple of singleton field-name/direction types** (`SortedBy/<ReconciledExceptionRow, ("region", "id")>` or `("region", ("id", SortDir::Desc))`, **never** an unordered `A|B` union so `("region", "id")` and `("id", "region")` remain distinct) paired with the comparator/collation policy, allowing `OneToOne` / `ManyToOne` joins and `report` monotonic control-break checks to discharge their preconditions statically only when key order, direction, and collation match.

## 2. First-Class Dataset Reconciliation (`reconcile`)
`reconcile(&leftTable, &rightTable, key: ..., policy: &cmpPolicy)?` compares two exports or snapshots and produces typed per-key `Difference/<K, T>` records (`OnlyLeft(K, T)`, `OnlyRight(K, T)`, `Changed(K, T, T, FieldDiff[])`, `Equal(K, T)`) renderable directly as side-by-side semantic Dc exception reports:
- **Explicit `ComparisonPolicy` (preserving strict core `==`)**: Configures case/whitespace/trailing-padding normalization, monetary rounding tolerance, date/timestamp precision truncation, `Omit` volatile audit columns, and legacy code equivalence maps explicitly on the reconciliation policy without weakening EM3's byte-exact `==` operator.

## 3. Previewable `ChangeSet/<T>`, Optimistic Concurrency, & Idempotency
1. **Plan -> Preview -> Approve -> Commit (`ChangeSet/<T>`)**:
   - Bulk mutations compute an immutable `ChangeSet/<T> { T[] $inserts; Update/<T>[] $updates; T[] $deletes; Conflict[] $conflicts; Pin $baseRevision; }` whose `.renderReport()` produces an interactive semantic Dc diff summary for human review before any graph or external write occurs.
2. **Optimistic concurrency against the append-only graph**:
   - `applyChanges(&changes, expectedRevision: $changes.baseRevision)?` verifies atomically that touched entities have not been superseded since `$baseRevision`, returning structured `Conflict` records rather than silently clobbering concurrent edits.
3. **Operation idempotency keys**:
   - Standard external-connector interfaces thread explicit typed `IdempotencyKey` business-operation identities (`postInvoice(&invoice, idempotencyKey: $opId)?`) backed by in-graph operation-ledger deduplication so retried integrations after dropped acknowledgements do not double-post side effects where target connectors support deduplication.
