# Canonical EM3 Standard Library (`src/`)

This directory is reserved strictly for canonical `@EM3Syntax(Strict 3.0)` `.em3` standard-library modules (`std/*`):
- `.wat`, `.sl3`, and `.sr3` bootstrap sources live under `bootstrap/stage1/`..`bootstrap/stage4/` and are forbidden in `src/`.
- Modules in `src/` (and user `.em3` documents) must never import `bootstrap/*` modules; porting a module from `bootstrap/stage4/` into `src/` preserves its existing System-block `l<id>` entity IDs (superseding `Dc 611 "Canonical decomposition"` in place) and builds strictly on language built-ins, capabilities, and already-ported `src/*.em3` modules.
- Once the Tier 2 EM3 compiler is active, Tier 1 compiles Tier 2 and Tier 2 recompiles and verifies 100% of `src/*.em3` (`A -> B -> C` fixed-point verification).
