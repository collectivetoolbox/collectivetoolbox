# EM3 Domain DSL: COBOL-Style `pic` (`PICTURE`) Types, Edit Masks, & Declarative `report` Writer

See [`../em3.md`](../em3.md) for the core EM3 language specification.

## 1. Computational & Fixed-Width `pic` Value Types (`f214` `Fixed` & `f374` `DecimalNumeral`)
EM3 adopts COBOL's `PICTURE` (`PIC`) fixed-point decimal and bounded-character model while eliminating classic COBOL's silent truncation traps:

1. **Compile-time-validated `pic/<"...">` value types** (with shorthand `pic"..."` and Speakable `pic spelled plainst ... strend` / `pic plainst ... strend` or `pic gen ... par`):
   - **Exact base-10 fixed-point decimals (`pic"S9(7)V99"`, `pic"9(5)"`, `P` scaling)**:
     - `S` marks signed values; `9(n)` counts decimal digits; `V` marks the implied base-10 decimal point (`0` storage bytes).
     - Lowered directly to exact scaled StageR integers (`i64` for `<= 18` total digits, `i128` for `<= 38` digits, `int` above `38` digits, corresponding to `f214` `Fixed` and `f374` `DecimalNumeral`), with exact base-10 decimal literals (`12.34d`, `-0.05d`) and **zero** binary floating-point rounding (`0.10d +? 0.20d == 0.30d`).
     - **Fixed-width character & digit fields (`pic"X(20)"`, `pic"A(8)"`) vs. physical wire-unit layouts**:
     - Computational `pic"X(n)"` and `pic"A(n)"` are backed by validated `dcs` of exact compile-time **Document Character** width `n` (space-padded on the right when constructed from shorter strings; `A(n)` enforces alphabetic + space characters). Because external fixed-width files and binary record layouts may measure field widths in physical wire units (encoded bytes after conversion through Collective Toolbox's general character-encoding subsystem, code units, display columns, or packed/zoned BCD nibbles) rather than logical Document Characters, external wire-layout descriptors keep physical framing units strictly separate from computational `pic"X(n)"` character width (see [`./datalog.md`](./datalog.md) Section 6).
2. **Checked overflow, unsigned negation rejection, exact product widths, & explicit rounding (no silent COBOL truncation)**:
   - High-order digit overflow (e.g. `100.00d` into `pic"9(2)V99"`) and overlong strings for `X(n)` / `A(n)` **always** return `result` (`error:overflow`), never silently dropping leading digits or trailing characters (unless explicit `.padTrunc()` is called on `X(n)`).
   - Unary negation `-` is infallible on signed `pic"S..."` and is a **compile-time type error** on unsigned `pic"9(...)"` (convert explicitly via `.to/<pic"S...">()` first).
   - Same-scale `+` and `-` preserve scale (`pic"S9(7)V99" -> result/<pic"S9(7)V99", error>`); `*` widens both integral and fractional digit capacities exactly (`pic"[S]9(I1)V9(F1)" * pic"[S]9(I2)V9(F2)" -> result/<pic"S9(I1+I2)V9(F1+F2)", error>` when either operand is signed, or unsigned `pic"9(I1+I2)V9(F1+F2)"` when both are unsigned); narrowing integral or fractional digits (or dividing into a fixed scale) requires an explicit rounding/conversion method—`.roundHalfEven/<"S9(7)V99">()?`, `.roundHalfUp/<"...">()?`, or `.trunc/<"...">()?`.

## 2. Separated Edited Display Masks (`.formatPic(...)`)
- Display/edit masks (`"$$$,$$9.99CR"`, `"Z,ZZ9.99"`, `"999-99-9999"`) are decoupled from computational `pic` storage and applied via `.formatPic(mask)` (callable via UFCS on any `pic`, `int`, `rat`, fixed-width integer, or `s`) and `report` column specifications.
- Formatting honors optional locale currency, grouping, and decimal-point Document Characters so arithmetic types stay fast and locale-independent.

## 3. Declarative COBOL-Style Report Writer (`report Name over Row { ... }`)
EM3 modernizes COBOL's `REPORT SECTION` as a pure, streaming, multi-target declarative report construct:

1. **Declarative hierarchical control breaks & rolling accumulators**:
   - `control final, $row.region, $row.dept;` declares hierarchical control-break keys from coarsest (`final` whole-report summary) to finest.
   - Supports `reportHeading`, `pageHeading` (with optional `pageLimit:` hint for paginated targets), `controlHeading($key)`, `detail`, `controlFooting($key)`, `pageFooting`, and `reportFooting`.
   - Built-in streaming aggregators (`sum($row.amount)`, `count()`, `min(...)`, `max(...)`) accumulate across `detail` rows in `O(1)` fixed-scale space per break level—**accumulating `sum(...)` in a widened exact `int`-backed decimal at the operand's fractional scale** (with checked conversion to the column's presentation/storage `pic:` type on break emission, so summing millions of `pic"S9(7)V99"` line items never overflows an intermediate accumulator)—automatically rolling subtotals up to parent break levels and resetting child accumulators at each control break.
   - Column definitions support `pic:` edit masks, alignment, and `groupIndicate` (suppressing repeated control-key values on consecutive detail rows until the next control break or page break).
2. **Pure streaming execution, explicit collation, & monotonic-key check**:
   - Invoked via pipe or UFCS (`$sales | DeptSalesReport` or `$sales.runReport(DeptSalesReport)` -> `result/<s, error>`) over any `Iterable/<Row>` (`l/Row`, `SortedBy/<Row, ...>`, lazy `seq/<Row>`, or `stream/<Row>`) without stateful global `INITIATE`/`GENERATE`/`TERMINATE` cursor variables.
   - By default, streaming verifies that incoming `control` keys are monotonically non-decreasing under the report's declared collation comparator (matching the `Collation` policy used to sort input rows—binary, case-insensitive, locale, natural numeric, or custom—and skipping the runtime check when the input carries a proven `SortedBy/<Row, ...>` refinement; returning an `error` if unsorted rows arrive out of order, with explicit `order: groupAdjacent` or `order: preSort` options when intended), preventing COBOL's classic duplicate-subtotal bug.
3. **Semantic Dc output (`s`) across Teletype/Print and Web/GUI**:
   - Emits structured semantic Document Character report/table/group frames (`s`): **Teletype / Videoterminal / Print** renderers produce classic fixed-column `PIC`-aligned text with paginated headers/footers, while **Web / GUI Workspace** renderers present interactive semantic tables with collapsible control-break groups and subtotals.

## 4. Declarative Schema Mapping (`mapping Src to Dst`), Verified `decision` Tables, & Replay-Backed Calculation Provenance
1. **Compile-time-checked row mappings (`mapping LegacyCustomer to Customer { ... }`)**:
   - Macro DSL built atop `.d.ts` `keyof`/`Pick`/`Omit` record operators, raw-node derivers ([`./datalog.md`](./datalog.md) Section 6), and [`../libraries/validation-and-patches.md`](../libraries/validation-and-patches.md), statically verifying that every required target field is assigned exactly once with a compatible type, flagging unknown fields, lossy conversions, or unrounded precision narrowing, and optionally warning on unmapped source columns.
2. **Dual-presentation verified `decision` tables**:
   - Representing business rules (`decision DiscountPolicy(Customer &c, Usd $amt): TaxRate policy Unique { ... }`) in semantic Token Dcs allows the **same underlying graph node** to be viewed and edited either as `Strict 3.0` code or as an interactive tabular decision grid in the workspace, supporting explicit hit policies (`First`, `Unique`, `All`, `Priority`, `Collect`) and invoking Tier 2's decidable `!` verifier to flag overlapping rules, unreachable rows, missing cases, or violated `where` output ranges.
3. **Opt-in calculation provenance & zero-overhead replay explanations**:
   - Opt-in provenance boundaries (`explain { calculateInvoice(&invoice)? }` and provenance-linked `report` totals) attach lightweight semantic links from each output figure (invoice total, subtotal, tax line, rounding adjustment) back to its contributing source `Node`s/rows, routine `: @dc`, business-policy revision, and `@pin(...)` snapshot.
   - Normal production runs incur **zero** instruction-level tracing overhead: whenever a developer or auditor drills deeper into *why* a historical figure took a specific value, the workspace deterministically replays the calculation at its recorded `@pin(...)` and inputs so the user can inspect or step through every intermediate operation on demand.
