# EM3 Standard Library: Relational Tables & Spreadsheets (`std/table`)

See [`../em3.md`](../em3.md) for the core EM3 language specification.

1. **Spreadsheet & Relational Table Pipelines (`std/table`)**:
   - Built in Tier 2 EM3 atop nominal `struct`s, `r/{...}` closed record shapes, `.d.ts` `keyof`/`Pick`/`Omit` shape operators, Units of Measure, and trailing-block `code` macros (`Table/<Row>` and `sheet { ... }` reactive DAG column/cell formulas) with **zero** extra core grammar keywords, piping directly into `report` ([`../dsl/report.md`](../dsl/report.md)) and `std/chart` ([`../dsl/creative-and-symbolic.md`](../dsl/creative-and-symbolic.md)) and serializing as semantic Dc table frames (`s`).
