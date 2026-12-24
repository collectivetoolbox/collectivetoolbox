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

# EM3 Standard Library: Property, Differential, & Stateful Verification (`std/verify`)

See [`../em3.md`](../em3.md) for the core EM3 language specification.

`std/verify` is a pure Tier 2 testing library used inside `test [label] { ... }` blocks with **zero** new language keywords (inspired by [Blood's `pkg/verify` library](https://github.com/anomalyco/blood/raw/refs/heads/dev/pkg/verify/README.md) and Hypothesis-style recorded choice-sequence shrinking). It complements—without overlapping—EM3's two built-in reasoning systems:
- **Compile-time `proof { have; calc; }` and `requires`/`ensures`** prove universal invariants statically over all inputs at zero runtime cost.
- **Scoped `reason { ... }` and `derive`** evaluate open-world relational facts to 4-valued `Truth`.
- **`std/verify`** exercises code that lies outside decidable static proof (such as `.em3 <-> Dc` parser/formatter round-trips, compression codecs, `std/float` transcendentals, `unverified` contracts from [`../em3.md`](../em3.md) Section 6.7, and multi-job `std/sync` interleavings) using deterministic input generation, automatic counterexample shrinking, and bounded state-machine exploration.

## 1. Five-Valued `VerifyVerdict`, Anti-Vacuity Checkpoints, & Planted-Bug Assertions
Rather than collapsing bounded searches, randomized trials, and filtered-out runs into a boolean `"passed"`, `std/verify` drivers produce an explicit 5-valued outcome (`VerifyVerdict`, named to avoid colliding with static `proof` or `reason`'s `Truth`):
- **`Exhausted`**: Every reachable state and transition of an exact finite state space was explored with zero violations.
- **`Bounded`**: Exploration stopped cleanly at a configured `maxStates` or `maxDepth` ceiling with zero violations found inside that bound (never reported as `Exhausted`).
- **`Sampled`**: $N > 0$ generated trials ran and satisfied all assertions and reachability checkpoints (empirical evidence, never reported as a universal proof).
- **`Violated`**: A concrete counterexample was found, carrying a shrunk failure witness and an encoded **replay token** string that reproduces the exact failing execution in a regression test.
- **`Vacuous`**: Returned (and failing by default in asserting `test` helpers) whenever `0` generated trials pass `assume(...)` preconditions, or whenever any predeclared `"must reach at least once"` branch checkpoint goes unhit across the campaign—preventing overly strict test filters or dead test branches from passing silently.
- **Planted-bug negative assertions (`assertBreaks`)**: To verify that a property or state-machine specification actually catches defects (without requiring a compiler/AST mutation-testing pass), `assertBreaks(...)` runs a check against an *explicitly supplied* faulty function or model variant and asserts that the resulting verdict is `Violated` (optionally pinning the expected failure tag).

## 2. Recorded Choice-Buffer (`Tape`) Generation, Shrinking, & Differential Oracles
- **Imperative generation without `Arbitrary` boilerplate**: Instead of requiring QuickCheck-style per-type generator traits and hand-written shrink trees, a property test receives a deterministic seeded `&mut Tape` cursor from which test code draws bounded integers, booleans, slices, or strings directly (`(&mut t).u64Span(0, 1000)`, `(&mut t).bytes(64)`, `(&mut t).assume($cond)`).
- **Choice-sequence shrinking**: Every draw on `Tape` is recorded as a flat sequence of bounded integer choices. When a trial fails, the runner reduces that recorded choice sequence toward **shorter choice sequences first, and numerically smaller values second** (attempting span deletion, zeroing, halving, and adjacent swaps within a bounded replay budget) and re-executes the test closure to report the smallest counterexample found alongside a portable replay token.
- **Differential testing (`compare`) & `unverified` contract fuzzing**: `compare` feeds identical `Tape`-generated inputs into a candidate implementation (`fast`) and a reference implementation (`oracle`), shrinking any input on which their outputs or errors diverge; the test runner also uses `Tape` campaigns to exercise routines carrying `unverified` contracts at runtime during `test` runs.

## 3. Finite-State `Model` Exploration & Deterministic `std/sync` Schedule Testing
- **Finite-state `Model/<State, Action>` checking**: A model defines `init() -> State`, `actions(&state, &mut out)` (enabled transitions), `step(&state, &action) -> option/<State>`, and `check(&state)` (safety invariants). `std/verify` explores reachable states via breadth-first search to check safety invariants, unexpected deadlocks (states with zero enabled actions), fair liveness cycles (via iterative Tarjan strongly connected components), and step-by-step conformance against a stateful implementation under test.
- **Deterministic concurrency interleaving exploration**: Paired with `sandbox(sync: DetScheduler(...))` ([`../em3.md`](../em3.md) Section 1.5), `std/verify` drives `DetScheduler`'s job and channel wake-order choices from either a `Tape` or a bounded schedule search tree, allowing multi-job `Channel`, `OptimisticCell`, `race`, and supervisor protocols to be stress-tested for race and deadlock bugs deterministically inside pure `test { ... }` blocks.

## 4. Zero-Config Out-of-the-Box Fuzzing & Post-Bootstrap In-Graph Tooling
- **Zero language-level configuration syntax or sidecar config files**: Automated fuzzing requires no new EM3 keywords, attributes, or `.toml` configuration files. Campaign budgets (`--trials`, `--max-compute`, `--seed`) belong strictly to invocation parameters rather than source code.
- **Two out-of-the-box fuzzing targets**:
  1. **`std/verify` `Tape` test promotion**: Any `test [label] { ... }` block that draws from a `std/verify` `Tape` runs quick deterministic smoke trials during ordinary unit test runs and automatically scales up to deep choice- and coverage-guided fuzzing campaigns under the fuzz runner.
  2. **AST/type-synthesized `Tape` drivers**: Because EM3 types, ownership tiers, capability signatures, `brand ... where` refinements, and `requires` / `ensures` / `unverified` contracts are stored as structured Token Dcs in the graph, the fuzz runner automatically synthesizes `Tape` drivers for pure routines without hand-written harnesses (checking for contract violations, unexpected errors, and round-trip or equivalence failures), and formats shrunk counterexamples directly as deterministic `test` regression cases.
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