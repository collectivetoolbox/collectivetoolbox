# Rust Style Guide

### Rust Idioms, Lints, and Testing
- **Clippy errors** are important to resolve. **Clippy warnings** have proven impossible to turn off for CLI compilation without breaking their display in rust-analyzer; their output is mostly noise and may be disregarded. Nightly-only options in rustfmt.toml are in anticipation of stabilization; don't use nightly.
- **No `as` casts**: `as` is strictly disallowed by the linter. Use `try_from` / `from`, or `utilities::math` for fallible exact and approximate float/int conversions.
- **Checked arithmetic & safe indexing**: Clippy denies infix math operators (`+`, `-`, `*`, `/`, `%`) and panicking slice/index operations. Use checked or saturating arithmetic methods and safe indexing (`.get(...)`).
- **Addressing lints**: Fix the underlying cause of lint errors rather than suppressing them. Never place `#[allow(...)]` or `#![allow(...)]` at the top level of a crate or file; attach overrides to the specific method/item where relevant.
- **Lint bypass comments**: Comments and `reason` strings on `expect`, `unwrap_or`, or `allow` must explain *why* the lint's concern does not apply in that specific case—never merely restate *what* the code does.
- **Standard module preludes**:
  - Main crate files (other than `ctb_utilities`) start with:
    ```rust
    #[allow(unused_imports, clippy::wildcard_imports, reason = "Standard workspace crate prelude")]
    pub(crate) use ctb_utilities::*;
    ```
  - Submodules start with:
    ```rust
    #[allow(unused_imports, clippy::wildcard_imports, reason = "Standard workspace module prelude")]
    use crate::utilities::*;
    ```
  - Do not remove these preludes. They import `anyhow::{self, Result, Context, bail}`, `tracing`, and the workspace logging macros (`log!`, `log_fmt!`, `warn!`, `warn_fmt!`, etc.). Always use those macros rather than calling `tracing` directly.
- **Tests**:
  - Always use `#[crate::ctb_test]` or `#[crate::ctb_test("tokio")]`—never `#[test]` or `#[tokio::test]` (except when patching vendor code).
  - Any important or nontrivial code must have test coverage.
  - Never add `#[ignore]` or conditional ignore attributes to bypass failing, broken, or inconvenient tests; fix them or report the blocker. New intentional exclusions require operator approval. Preserve the approved exception: `test_bootstrap_ts_compilation`, the very slow full-from-source TypeScript bootstrap test, remains ignored in routine suites.
  - Disregard Clippy warnings about panics/unwrapping in tests when avoiding them would make the test more complex; the standard test boilerplate allows them.
- **Docblocks & comments**:
  - Wrap docblocks at 80 columns (`//!` for modules, `///` for functions/items).
  - Do not wrap proper nouns or tool names (e.g., MathML, StageL) in backticks just to satisfy Clippy; add them to `clippy.toml` instead. Use backticks only for actual code and identifiers.
  - Write self-explanatory code; add comments only where logic is non-obvious.
  - Never alter or remove existing comments, docblocks, `TODO`s, or `FIXME`s unless specifically invalidated or resolved by your edits.

