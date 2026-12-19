# EM3 Standard Library: Deterministic Software Floating-Point (`std/float`)

See [`../em3.md`](../em3.md) for the core EM3 language specification.

Floating-point (`f16`, `f32`, `f64`, `f128` anchored to `f213` `Float` and `f348` `FloatIeee754`) is **intentionally a pure StageR 3 standard-library module (`std/float`)**, **not** a StageL 3, StageR 3, or EM3 hardware/WASM built-in:

1. **Definitive bit-exact software reference**:
   - Implemented entirely over StageR integer bit patterns (`u16`, `u32`, `u64`, `u128`) so hardware differences—x86/ARM/PowerPC/WASM `NaN` sign/payload non-determinism, 80-bit x87 extended precision, implicit FMA fusion, and `libm` ULP variations—can **never** cause divergent results across machines or historical graph snapshots.
   - Every `NaN`-producing IEEE operation normalizes its result to a **single canonical quiet-`NaN` bit pattern** (e.g. `0x7FF8_0000_0000_0000` for `f64`). Elementary arithmetic and `sqrt` are correctly rounded under the selected IEEE-754 rounding mode (`<= 0.5 ULP` under `RoundNearestEven` / `RoundNearestAway`; exact adjacent representable neighbor `< 1 ULP` under directed rounding modes `RoundTowardZero`, `RoundUp`, and `RoundDown`), and software transcendentals (`sin`, `cos`, `tan`, `exp`, `log`, `pow`, staged with `f64`/`f32` first and `f16`/`f128` extended) are specified by their pinned deterministic StageR 3 reference algorithms.
2. **Bitwise structural `==` vs. IEEE-754 numerical `ieeeEq`**:
   - Matching EM3's universal byte/structural equality invariant, **`$a == $b`** compares `std/float` bit patterns structurally (`+0.0_f64 != -0.0_f64` under `==`, and on `ieeeF64` the single canonical quiet `NaN` compares `==` to itself), ensuring reflexive `Eq`, total `Ord`, deterministic `match` arms, and hash-consistent `r/<K, V>` map keys.
   - Explicit **`ieeeEq($a, $b)`**, `ieeeLt`, `ieeeLe`, and `ieeeTotalCmp` provide IEEE-754 numerical comparisons (`ieeeEq(+0.0_f64, -0.0_f64) == true` and `ieeeEq($nan, $nan) == false`).
3. **Optional verified runtime acceleration (`ctb-wasm-substitutes` & native backends)**:
   - Because every `std/float` routine has a permanent `: @dc l<id>` graph node ID, runtimes and native backends may substitute hardware floating-point instructions **only** when proven bit-for-bit identical to the canonical `std/float` StageR 3 implementation (including canonical `NaN` normalization where needed).
4. **Explicit float suffixes & checked-finite default (`ieee*` for `NaN`/`Inf` propagation)**:
   - Unsuffixed `12.34` literals are rejected at compile time—callers write `12.34d` for exact base-10 decimal/`pic`, `12.34r` for exact `rat`, or `12.34_f64` / `1.5e-3_f32` (parsed via exact round-to-nearest-even when `std/float` is in scope)—so binary-float rounding (`0.1 + 0.2 != 0.3`) never occurs silently.
   - Default `f16`/`f32`/`f64`/`f128` infix `+`, `-`, `*`, `/` are **checked finite** (`-> result/<f64, error>`, returning `err` on `+-Inf` overflow or `NaN` domain errors such as `0.0_f64 / 0.0_f64`, mirroring integer `add` vs `wrapAdd` so finite `f64` satisfies full reflexive `Eq` and total `Ord`).
   - Explicit `ieeeAdd`, `ieeeSub`, `ieeeMul`, `ieeeDiv`, `ieeeSqrt` (and `ieeeF64` wrapper types) provide full IEEE-754 `+-Inf` and canonical-`NaN` propagation when desired.
