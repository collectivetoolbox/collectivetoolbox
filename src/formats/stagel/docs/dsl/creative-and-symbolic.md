# EM3 Domain DSLs: Symbolic Algebra, Charts, & Vector Drawings (`std/math/sym`, `std/chart`, `std/draw`)

See [`../em3.md`](../em3.md) for the core EM3 language specification.

1. **Wolfram-Style Symbolic Algebra & Term Rewriting (`std/math/sym`)**:
   - Built directly on homoiconic `code` (`sym { sin($x) ^ 2 + cos($x) ^ 2 }` and `rules { $pat => $replacement }` via `f { ... }` trailing `code` blocks), supporting algebraic simplification, symbolic differentiation/solving, unit-aware symbolic expressions, and deterministic rule-based term rewriting without altering numeric operator semantics in ordinary code.
2. **Declarative Charts & Vector Drawings (`std/chart` & `std/draw`)**:
   - Pure Tier 2 builders (`Chart`, `Plot`, `Drawing`) parameterized by typed data columns and `unit`-typed coordinates, emitting semantic Document Character chart and vector-drawing frames (`s`) rendered deterministically bit-for-bit across `Teletype`, `Videoterminal`, `Web`, `Raster`, `Vector`, and `Print` targets at the document's pin.
