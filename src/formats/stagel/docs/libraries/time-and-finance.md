# EM3 Standard Library: Dates, Business Calendars, & Financial Arithmetic (`std/time`, `std/money`)

See [`../em3.md`](../em3.md) for the core EM3 language specification and [`../dsl/report.md`](../dsl/report.md) for `pic` fixed-point types.

## 1. Deterministic Dates, Times, & Pinned Business Calendars (`std/time`)
`std/time` keeps all calendar, timezone, and fiscal-period arithmetic **`pure` and `@pin(...)`-reproducible**, requiring `impure with clock` strictly when querying the live host clock (`now()`, `today()`):

| Type | Semantics |
| :--- | :--- |
| `Date` | Proleptic ISO-8601 calendar date (`YYYY-MM-DD`) without time or timezone |
| `Time` | Wall-clock time of day (`00:00:00..23:59:59.999999999`) without date |
| `LocalDateTime` | Unzoned calendar `Date` + wall-clock `Time` |
| `Instant` | Unambiguous point on the physical timeline (`i128` nanoseconds from epoch) |
| `ZonedDateTime` | `Instant` paired with an immutable, graph-pinned IANA timezone definition |
| `Duration` | Exact physical elapsed time (`24` hours != `1` calendar day across DST transitions) |
| `Period` | Calendar-relative delta (`months`, `days`) with explicit `MonthEndPolicy` (`ClampEnd`, `OverflowNextMonth`, `Reject`) |
| `DateRange` | Half-open `[start, end)` calendar validity interval (used by `asOfJoin` and bitemporal `validAt`) |
| `IsoWeek` | ISO-8601 week-numbering date (`isoYear`, `week` `1..=53`, `weekday` `1..=7` Mon..Sun; explicitly distinct from calendar `Date.year` around Jan 1 / Dec 31 boundaries) |
| `BusinessCalendar` | Immutable value encoding weekend rules, pinned holiday schedules, and ad-hoc closure/working-day exceptions |
| `FiscalPeriod` | Accounting year/quarter/period (`4-4-5`, calendar-month, custom cutoff) under a `BusinessCalendar` |

- **Explicit DST gap/fold & month-end policies**: Converting `LocalDateTime` into `ZonedDateTime` requires an explicit `DstDisambiguation` (`Earlier`, `Later`, `RejectAmbiguousAndGap`) so spring-forward gaps and fall-back folds never pick arbitrary offsets silently; adding months to `Jan 31` requires an explicit `MonthEndPolicy` (`addMonths(1, ClampEnd)`).
- **Pinned historical reproducibility**: Because timezone databases, holiday calendars, and tax/payroll schedules are immutable graph nodes covered by `@pin(...)`, re-running a historical payroll or due-date calculation (`$invoiceDate.addBusinessDays(30, &companyCalendar)?`) always uses the exact calendar rules in force when it was recorded.

## 2. Financial Rounding Policies, Exact Allocation, & Multi-Currency `Money` (`std/money`)
Complementing compile-time nominal currency brands (`brand Usd = pic"S9(7)V99" deriving (Add, Sub, Ord, Eq);`), `std/money` provides enterprise accounting primitives passed as explicit immutable policy values (never mutable global config):

1. **Explicit rounding mode, stage-driven `scaleLines` aggregation, & scalar `scaleAmount` provenance**:
   - Separates *how* to round (`HalfEven`, `HalfUp`, `HalfDown`, `Floor`, `Ceiling`, `TowardZero`) from ***when* rounding occurs** (`enum RoundingStage { PerUnit, PerLine, PerGroup, PerInvoice }`), making per-line vs. invoice-level tax/discount differences explicit, versioned, and auditable.
   - **Stage-driven batch aggregation (`scaleLines(&lines, $rate, &roundingPolicy)? -> Amt` & `scaleGroupedLines(&groups, $rate, &roundingPolicy)? -> Amt`)**: Interprets `roundingPolicy.stage` **behaviorally**—`PerUnit` rounds `(unitPrice * $rate)` before multiplying by integer quantity and summing; `PerLine` scales and rounds each line individually to `Amt` under `roundingPolicy.mode` before summing; `PerGroup` sums exact unrounded scaled values per group, rounds once per group, and sums the rounded groups; and `PerInvoice` sums exact unrounded `(line * $rate)` products across the entire batch in widened exact decimal precision before rounding **once** at the end (so three `$0.05` items at `10%` under `HalfEven` yield `$0.00` `PerLine` vs. `$0.02` `PerInvoice`).
   - **Scalar `scaleAmount($amount, $rate, &roundingPolicy)? -> Amt`**: Multiplies a single nominally branded `pic` monetary amount (`Usd`) by a dimensionless `pic` or `rat` rate (`RateFraction`, `TaxRate`) in widened exact decimal precision and **rounds that scalar immediately** to `Amt` under `roundingPolicy.mode`, recording `roundingPolicy.stage` strictly as descriptive **`explain { ... }` provenance metadata** (never deferring rounding across separate scalar calls).
2. **Sum-preserving proportional allocation (`allocate`)**:
   - Splits an exact `pic` or `Money` total across weighted buckets (`allocate(Usd(100.00d), [1_u32, 1_u32, 1_u32], method: LargestRemainder)?` -> `[Usd(33.34d), Usd(33.33d), Usd(33.33d)]`) with deterministic index-order tie-breaking, explicit zero-weight handling (rejecting all-zero weight vectors with `err`), sign-symmetric negative/refund allocation, and the postcondition `sum(&shares) == $total`.
3. **Runtime-currency `Money` & provenance-carrying `ExchangeRate`**:
   - For multi-currency ERP ledgers where currency codes come from runtime data:
     ```text
     struct Money {
         CurrencyId $currency;
         Decimal $amount;
     }
     ```
   - `Money +? Money` and `Money -? Money` statically return `result/<Money, CurrencyMismatch|error>`, rejecting cross-currency arithmetic unless converted explicitly via `convertCurrency($money, &exchangeRate, &roundingPolicy)?`, where `ExchangeRate` records source/target `CurrencyId`, exact `rat`/`pic` rate, effective `Date`/`Instant`, rate-table `Node` provenance, and rounding mode.
   - **Checked dynamic-to-static `CurrencyBrand` boundary (`$money.to/<Usd>()?`)**: Implementing `CurrencyBrand` (`static fn currencyId(): CurrencyId halts`) for a nominal `pic` currency brand (`impl CurrencyBrand for Usd`) associates that static brand with its graph-backed `CurrencyId` without magic type-name sniffing—enabling infallible `$usd.toMoney() -> Money` and checked **`$money.to/<Usd>()?`** (`result/<Usd, CurrencyMismatch|error>`), which verifies **both** `$money.currency == Usd::currencyId()` (returning `err(CurrencyMismatch)` if a non-USD `Money` or wrong `ExchangeRate` was supplied) **and** exact `pic` scale/range bounds.
