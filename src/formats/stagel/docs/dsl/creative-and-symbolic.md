# EM3 Domain DSLs: Symbolic Algebra, Charts, Vector/Font Outlines, 3D Scenes, & Music (`std/math/sym`, `std/chart`, `std/draw`, `std/scene3d`, `std/music`)

See [`../em3.md`](../em3.md) for the core EM3 language specification.

Because EM3's trailing-block `f { ... }` call sugar (`fn f(code &ast): ...`), homoiconic `code` macros, Raku-style `grammar`s, `unit`-typed quantities, and `Affine` `stream`s require **zero** hardcoded compiler keywords per domain, the exact same macro-and-semantic-Dc architecture used by `report` and `sheet` generalizes cleanly to mathematical, visual, spatial, and musical domain DSLs:

1. **Wolfram-Style Symbolic Algebra & Term Rewriting (`std/math/sym`)**:
   - Built directly on homoiconic `code` (`sym { sin($x) ^ 2 + cos($x) ^ 2 }` and `rules { $pat => $replacement }` via `f { ... }` trailing `code` blocks), supporting algebraic simplification, symbolic differentiation/solving, unit-aware symbolic expressions, and deterministic rule-based term rewriting without altering numeric operator semantics in ordinary code.
2. **Declarative Charts, Vector Graphics, & Font-Glyph Outlines (`std/chart` & `std/draw`)**:
   - Pure Tier 2 builders (`Chart`, `Plot`, `Drawing`, `GlyphOutline`) parameterized by typed data columns and `unit`-typed coordinates (`Pixel`, `Em`, `Millimeter`), supporting cubic/quadratic Bézier and Spiro contours, boolean path operations, variable-axis font outlines, and semantic Document Character chart/vector frames (`s`) rendered deterministically bit-for-bit across `Teletype`, `Videoterminal`, `Web`, `Raster`, `Vector`, and `Print` targets at the document's pin.
3. **Parametric 3D Scenes & Spatial Documents (`std/scene3d`)**:
   - Trailing-block scene and CSG/mesh builders emitting semantic `n`-D / 3D Document Character trees (`s`) with `unit`-checked physical dimensions, materials, cameras, and deterministic projection down to 2D `Raster`, `Vector`, or interactive workspace viewports.
4. **Music Engraving, Pattern Combinators, MIDI, & Signal/Event Graphs (`std/music`)**:
   - Designed so a single unified DSL family over `code` blocks, exact `rat` metric time, `unit`s (`Hz`, `Db`, `Beat`), and `noalloc conststack` / `stream` kernels can express:
     - **Score & notation engraving** (LilyPond-style pitch/duration/voice blocks compiling to semantic musical-score Document Characters renderable both as engraved sheet music and interactive playable widgets).
     - **Live-coding cyclic pattern combinators & MIDI/event streams** (TidalCycles-style subdivisions, Euclidean rhythms, and polyrhythmic `rat`-timed event transformations).
     - **Deterministic patcher & low-latency multitrack DAW signal/control graphs** (Max/MSP-style typed event + `noalloc conststack halts` audio-buffer node graphs compiled to zero-heap-allocation, constant-stack StageL/WASM kernels—paired with `std/music`'s real-time callback restrictions against `sleep`, unpreloaded shard fetches, `O(N)` drops, and unbounded per-buffer work).
