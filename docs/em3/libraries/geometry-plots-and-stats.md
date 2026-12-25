# EM3 Standard Library: Geometry, Mathematical & Financial Plots, & Statistics (`std/geom`, `std/chart`, `std/draw`, `std/stats`)

See [`../em3.md`](../em3.md) for the core EM3 language specification, [`../dsl/creative-and-symbolic.md`](../dsl/creative-and-symbolic.md) for `std/math/sym` / `std/draw` / `std/scene3d`, and [`./time-and-finance.md`](./time-and-finance.md) for `std/time` and `std/money`.

## 1. Exact Analytic & Synthetic Geometry & Geometric Diagrams (`std/geom`, `std/draw`)
1. **Ring- & field-generic geometric primitives**:
   - Core 2D/3D/$n$-D types (`Point2/<T>`, `Vec2/<T>`, `Segment2/<T>`, `Line2/<T>`, `Ray2/<T>`, `Circle2/<T>`, `Triangle2/<T>`, `Polygon2/<T>`, `Point3/<T>`, `Vec3/<T>`, `Plane3/<T>`, `AffineMap/<T, N>`) are parameterized over exact `int`, `rat`, `Algebraic`, approximate `f64`, or `unit`-typed `Num/<UnitExpr>` (`Algebraic/<Millimeter>`, `f64/<Meter>`).
2. **Proof-friendly polynomial invariants & exact ruler-and-compass constructions**:
   - Predicates and invariants prioritize root-free polynomial formulations over `T`—`distSq(&p, &q)`, `signedArea2(&a, &b, &c)` (twice signed triangle area), `dot(&u, &v)`, `cross2(&u, &v)`, `collinear(&a, &b, &c)` (`signedArea2 == 0`), `perpendicular(&u, &v)` (`dot == 0`), `parallel(&u, &v)` (`cross2 == 0`), and `onCircle(&p, &circle)`—alongside rational/algebraic centers (`midpoint`, `centroid`, `circumcenter`, `orthocenter`, `footOfPerpendicular`) and exact quadratic intersections (`intersectLineLine`, `intersectLineCircle`, `intersectCircleCircle` over `Algebraic`).
   - Because these relations expand to polynomial/rational equations over `int`, `rat`, or `Algebraic`, Euclidean geometry theorems (Pythagoras, Thales' semicircle right-angle theorem, tangent-radius perpendicularity, triangle median concurrency, and Euler-line collinearity) discharge directly via `proof { calc { ... } }` with `~ring()` / `~fieldSimp()`.
3. **Labeled geometric diagrams (`std/draw::geomDiagram`)**:
   - Renders `std/geom` points, segments, lines, circles, and polygons directly into deterministic semantic `Drawing` (`s`) frames with right-angle markers, congruence tick marks, angle arcs, dashed auxiliary construction lines, and exact/symbolic `Sym` or text labels across `Teletype`, `Videoterminal`, `Web`, `Vector`, `Raster`, and `Print`.

## 2. 2D Mathematical Plots & 3D / Higher-Dimensional Projected Plots (`std/chart`)
1. **2D function, parametric, polar, implicit, & calculus plots (`Chart::plot2d`)**:
   - Composes typed coordinate axes (`LinearScale`, `LogScale`, `SymLogScale`, `UnitScale/<U>`) with mathematical layers: `Series::function` (adaptive curvature- and discontinuity-aware sampling over `fn(f64): option/<f64>`, `rat -> rat`, or `Sym`), `Series::parametric` (`t -> (x, y)`), `Series::polar`, `Series::implicitZero` ($F(x, y) = 0$ contour extraction), `Series::vectorField`, `Series::shadedRegion` (definite-integral / inequality fills), and `Series::points` / `Series::tangentLine` (highlighting roots, extrema, and intersections).
2. **3D & $n$-dimensional projected plots (`Chart::plot3d`, `ProjectionNd`)**:
   - Projects 3D surfaces $z = f(x, y)$, parametric space curves, 3D scatter/vector clouds, contour/heatmap slices, and higher-dimensional datasets (via orthographic, isometric, or perspective `Camera3`, parallel-coordinate axes, pair-plot grids, or `std/stats::pcaProject` 2D/3D projections) into deterministic depth-ordered 2D semantic vector/chart Dcs (`s`) at the document's `@pin(...)` with zero GPU or display-server runtime dependency.

## 3. Pinned Time-Series & Exact-Scale Financial Charts (`std/chart`, `std/time`, `std/money`)
1. **Calendar- & trading-session-aware temporal axes**:
   - Temporal axes accept `Date`, `Instant`, `ZonedDateTime`, `IsoWeek`, and `FiscalPeriod` directly, supporting `BusinessCalendar` session compression (omitting non-trading weekends/holidays without distorting bar widths), pinned DST-safe tick boundaries, and `DateRange` regime/event bands.
2. **Exact `Decimal` / `pic` / `Money` financial series**:
   - Financial layers—`Series::candlestick` / `Series::ohlc`, volume & market-profile bars, `vwap` / moving-average overlays, indexed/log cumulative-return curves, drawdown underwater plots, and variance waterfall charts—compute aggregations, tick bounds, and variance bridges in exact `Decimal`, `rat`, or nominal `pic` currency brands (`Usd`) before final viewport mapping, statically/dynamically rejecting mixed-currency `Money` series unless explicitly converted via `ExchangeRate`.

## 4. Exact, Streaming, & Table-Integrated Statistics (`std/stats`)
1. **Exact & `O(1)`-memory streaming descriptive summaries**:
   - Provides exact mean/variance/median/IQR/quantiles over finite `int`/`rat`/`Decimal` slices alongside `noalloc conststack halts` single-pass streaming accumulators (`WelfordStats` numerically stable count/mean/variance/skewness, covariance `CovAccumulator`, and bounded-memory quantile sketches) usable over `stream/<T, E>` and `std/table` `groupBy`.
2. **Distributions, regression, & uncertainty visualization**:
   - Pure deterministic distributions (`Normal`, `StudentT`, `ChiSquared`, `Binomial`, `Poisson`, `Empirical`), ordinary/weighted least-squares & polynomial regression (`fitLinear`, `fitPoly` returning coefficients, $R^2$, standard errors, residuals, and confidence/prediction intervals), correlation/rank metrics, and direct `std/chart` layers (`Series::histogram`, `Series::ecdf`, `Series::boxPlot`, `Series::qqPlot`, `Series::errorBars`, `Series::confidenceBand`).
