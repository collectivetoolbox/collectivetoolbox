# EM3 Domain DSL: COBOL-Style `pic` (`PICTURE`) Types, Edit Masks, & Declarative `report` Writer

See [`../em3.md`](../em3.md) for the core EM3 language specification.

## 1. Computational & Fixed-Width `pic` Value Types (`f214` `Fixed` & `f374` `DecimalNumeral`)
EM3 adopts COBOL's `PICTURE` (`PIC`) fixed-point decimal and bounded-character model while eliminating classic COBOL's silent truncation traps:

1. **Compile-time-validated `pic/<"...">` value types** (with shorthand `pic"..."` and Speakable `pic spelled plainst ... strend` / `pic plainst ... strend` or `pic gen ... par`):
   - **Exact base-10 fixed-point decimals (`pic"S9(7)V99"`, `pic"9(5)"`, `P` scaling)**:
     - `S` marks signed values; `9(n)` counts decimal digits; `V` marks the implied base-10 decimal point (`0` storage bytes).
     - Lowered directly to exact scaled StageR integers (`i64` for `<= 18` total digits, `i128` for `<= 38` digits, `int` above `38` digits, corresponding to `f214` `Fixed` and `f374` `DecimalNumeral`), with exact base-10 decimal literals (`12.34d`, `-0.05d`) and **zero** binary floating-point rounding (`0.10d +? 0.20d == 0.30d`).
   - **Fixed-width character & digit fields (`pic"X(20)"`, `pic"A(8)"`)**:
     - Backed by validated `dcs` of exact compile-time character width `n` (space-padded on the right when constructed from shorter strings; `A(n)` enforces alphabetic + space characters).
2. **Checked overflow & explicit rounding (no silent COBOL truncation)**:
   - High-order digit overflow (e.g. `100.00d` into `pic"9(2)V99"`) and overlong strings for `X(n)` / `A(n)` **always** return `result` (`error:overflow`), never silently dropping leading digits or trailing characters (unless explicit `.padTrunc()` is called on `X(n)`).
   - Same-scale `+` and `-` preserve scale (`pic"S9(7)V99" -> result/<pic"S9(7)V99", error>`); `*` widens fractional scale (`V99 * V99 -> V9(4)`); narrowing fractional scale (or dividing into a fixed scale) requires an explicit rounding method—`.roundHalfEven/<"S9(7)V99">()?`, `.roundHalfUp/<"...">()?`, or `.trunc/<"...">()?`.

## 2. Separated Edited Display Masks (`.formatPic(...)`)
- Display/edit masks (`"$$$,$$9.99CR"`, `"Z,ZZ9.99"`, `"999-99-9999"`) are decoupled from computational `pic` storage and applied via `.formatPic(mask)` (callable via UFCS on any `pic`, `int`, `rat`, fixed-width integer, or `s`) and `report` column specifications.
- Formatting honors optional locale currency, grouping, and decimal-point Document Characters so arithmetic types stay fast and locale-independent.

## 3. Declarative COBOL-Style Report Writer (`report Name over Row { ... }`)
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
