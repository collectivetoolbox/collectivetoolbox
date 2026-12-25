`SPDX-License-Identifier: AGPL-3.0-or-later AND MIT`
```
This file is part of Collective Toolbox, a database and document workspace and utilities.
Copyright (C) 2026 Collective Toolbox Developers
Contact: info@collectivetoolbox.com

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version.

This program is distributed in the hope that it will be useful, but WITHOUT ANY
WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR
A PARTICULAR PURPOSE.  See the GNU Affero General Public License for more details.

You should have received a copy of the GNU Affero General Public License along
with this program.  If not, see <https://www.gnu.org/licenses/>.
```

# EM3 Standard Library: Randomized, Reference-Comparison, & State-Machine Testing (`std/verify`)

See [`../em3.md`](../em3.md) for the core EM3 language specification.

`std/verify` is a standard testing library used inside `test [label] { ... }` blocks with **zero** new language keywords (inspired by [Blood's `pkg/verify` library](https://github.com/anomalyco/blood/raw/refs/heads/dev/pkg/verify/README.md) and Hypothesis-style draw-log shrinking). It complements—without overlapping—EM3's two built-in reasoning systems:
- **Compile-time `proof { have; calc; }` and `requires`/`ensures`** prove universal invariants statically over all inputs at zero runtime cost.
- **Scoped `reason { ... }` and `derive`** evaluate relational rules over partial knowledge to 4-valued `Truth`.
- **`std/verify`** tests code that cannot practically be proved statically at compile time (such as `.em3 <-> Dc` parser/formatter round-trips, compression codecs, `std/float` transcendentals, `unverified` contracts from [`../em3.md`](../em3.md) Section 6.7, and multi-job `std/sync` interleavings) using deterministic input generation, automatic failure minimization ("shrinking"), and bounded state-machine exploration.

## 1. Five-Valued `VerifyOutcome`, Reachability Checkpoints, & Fault-Detection Checks
Rather than collapsing exhaustive checks, bounded searches, randomized runs, and accidentally skipped tests into a single boolean `"passed"`, `std/verify` runners return an explicit 5-valued outcome (`VerifyOutcome`, named to avoid colliding with `result`, `Validation`, or `reason`'s `Truth`):
- **`Exhausted`**: Every reachable state and transition of a finite state space was checked with zero failures.
- **`Bounded`**: Exploration stopped cleanly at a configured `maxStates` or `maxDepth` limit with zero failures inside that bound (never reported as `Exhausted`).
- **`Sampled`**: One or more generated trials ran and passed all assertions and reachability checkpoints (empirical test coverage, never reported as a universal proof).
- **`Failed`**: A concrete failing case was found, carrying a minimized failing input and an encoded **replay token** string that reproduces the exact failure in a regression test.
- **`Unreached`**: Returned (and treated as a test failure by default) whenever `0` generated trials pass `assume(...)` preconditions, or whenever any declared `mustReach(...)` branch checkpoint goes unhit across the test run—preventing overly strict test filters or dead test branches from passing silently.
- **Verifying that a test catches bugs (`assertFails`)**: To confirm that a property check or state-machine model isn't too weak to catch real bugs (without requiring compiler-level AST mutation testing), `assertFails(...)` runs the check against an *explicitly supplied* buggy function or model variant and asserts that the outcome is `VerifyOutcome::Failed` (optionally matching an expected failure tag).

## 2. Replayable Input Generation (`TestGen`), Automatic Minimization, & Reference Comparison
- **Direct input drawing without per-type generator boilerplate**: Instead of requiring QuickCheck-style `Arbitrary` traits and hand-written shrinkers for every type, a randomized test receives a deterministic seeded `&mut TestGen` generator (`use std/verify: TestGen;`) from which test code draws bounded numbers, booleans, byte slices, or strings directly (`(&mut g).u64Range(0, 1000)`, `(&mut g).bytes(64)`, `(&mut g).assume($cond)`, `(&mut g).mustReach("overflow-branch")`).
- **Automatic failure minimization via the recorded draw log**: Every call on `TestGen` logs its draw as part of a flat sequence of bounded numbers. When a trial fails, the runner minimizes that recorded draw log toward **fewer draws first, and smaller numbers second** (trying chunk deletion, zeroing, halving, and adjacent swaps within a bounded replay budget) and re-runs the test closure to report the smallest failing input found alongside a portable replay token.
- **Reference comparison (`compare`) & `unverified` contract testing**: For differential testing, `compare` feeds identical `TestGen`-drawn inputs into a `reference` implementation (e.g., a simple, obviously correct algorithm) and a `candidate` implementation (e.g., an optimized or streaming version), automatically minimizing any input where their outputs or errors differ. The test runner also uses `TestGen` runs to exercise routines carrying `unverified` contracts at runtime during `test` execution.

## 3. Finite-State `Model` Exploration & Deterministic `std/sync` Schedule Testing
- **Finite-state `Model/<State, Action>` checking**: A state-machine model defines `init() -> State`, `actions(&state, &mut out)` (valid next actions), `step(&state, &action) -> option/<State>`, and `check(&state)` (invariants that must hold in every state). `std/verify` explores reachable states via breadth-first search to check state invariants, unexpected deadlocks (states with zero valid actions), stuck loops that fail to make required progress (liveness cycles, detected via iterative Tarjan strongly connected components), and step-by-step agreement between the model and a real stateful implementation under test.
- **Deterministic concurrency schedule testing**: Paired with `sandbox(sync: DetScheduler(...))` ([`../em3.md`](../em3.md) Section 1.5), `std/verify` drives `DetScheduler`'s job and channel wake-order decisions from either a `TestGen` generator or a bounded schedule search tree, allowing multi-job `Channel`, `OptimisticCell`, `race`, and supervisor protocols to be tested for race conditions and deadlocks deterministically inside ordinary `test { ... }` blocks.

## 4. Zero-Config Out-of-the-Box Fuzzing & Post-Bootstrap In-Graph Tooling
- **Zero language-level configuration syntax or sidecar config files**: Automated fuzzing requires no new EM3 keywords, attributes, or `.toml` configuration files. Run budgets (`--trials`, `--max-compute`, `--seed`) are passed strictly as runner invocation flags rather than embedded in source code.
- **Two out-of-the-box fuzzing modes**:
  1. **Scaling up `TestGen` unit tests**: Any `test [label] { ... }` block that draws from `std/verify::TestGen` runs quick deterministic smoke trials during normal `test` runs and automatically scales up to deep coverage- and draw-guided fuzzing runs under `fuzz`.
  2. **Auto-generated `TestGen` fuzzers from routine signatures and contracts**: Because EM3 types, ownership tiers, capability signatures, `brand ... where` refinements, and `requires` / `ensures` / `unverified` contracts are stored as structured Token Dcs in the graph, `fuzz` can automatically generate `TestGen` harnesses for `pure` routines without hand-written test code (checking for contract failures, unexpected errors, and round-trip or equivalence mismatches), formatting minimized failing inputs directly as deterministic `test` regression cases.
- **Pure in-graph EM3 standard-library developer tooling (post-bootstrap only, zero custom Rust CLI wrappers)**: Developer tools (`check`, `lint`, `fmt`, `test`, `fuzz`, and the interactive language-service / `rust-analyzer` equivalent) are implemented exclusively in-graph in the EM3 standard library (available after EM3 bootstrapping completes), interacting with files and editors through standard host capability requests (`Dc 2616 "Request host capability"`, such as `Dc 1957 "Host filesystem operation"`) with **no** bespoke Rust stdio/filesystem CLI wrapper layer.


```
MIT License

Copyright (c) 2026 Anomaly

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```