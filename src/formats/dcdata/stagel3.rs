// SPDX-License-Identifier: AGPL-3.0-or-later
/*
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
*/

//! Core StageL 3 (`f656` `.sl3`) AST, parser, static validator, Token-Dc codec,
//! and deterministic reference evaluator shared across `ctb-formats-dcdata` and
//! `ctb-formats-stagel`.

pub mod ast;
pub(crate) mod cold_inspect;
pub mod dc_tokens;
pub mod eval;
pub mod parser;
pub mod seed_linker;
pub mod stager_host_bridge;
pub mod stager_runner;
pub mod validator;

std::thread_local! {
    static STAGER_HOST_BRIDGE_FORBIDDEN_DEPTH: std::cell::Cell<usize> =
        const { std::cell::Cell::new(0) };
}

/// RAII guard restoring the current thread's `stager_host_bridge` poison depth on drop.
pub struct StagerHostBridgeForbiddenGuard(());

impl Drop for StagerHostBridgeForbiddenGuard {
    fn drop(&mut self) {
        STAGER_HOST_BRIDGE_FORBIDDEN_DEPTH
            .with(|d| d.set(d.get().saturating_sub(1)));
    }
}

/// Pushes a thread-local `stager_host_bridge` poison guard (used to propagate
/// [`with_stager_host_bridge_forbidden_for_test`] onto pooled WASM session workers
/// without poisoning unrelated test threads).
#[must_use]
pub fn push_stager_host_bridge_forbidden_for_worker()
-> StagerHostBridgeForbiddenGuard {
    STAGER_HOST_BRIDGE_FORBIDDEN_DEPTH
        .with(|d| d.set(d.get().saturating_add(1)));
    StagerHostBridgeForbiddenGuard(())
}

/// Returns `true` when [`with_stager_host_bridge_forbidden_for_test`] is active
/// on the current thread (or inherited by a pooled worker job).
#[must_use]
#[inline]
pub fn is_stager_host_bridge_forbidden() -> bool {
    STAGER_HOST_BRIDGE_FORBIDDEN_DEPTH.with(|d| d.get() != 0)
}

/// Aborts the current test if any pre-baked `stager_host_bridge` wrapper is
/// invoked while [`with_stager_host_bridge_forbidden_for_test`] is active.
#[inline]
#[allow(
    clippy::panic,
    reason = "Intentional test-only poison guard enforcing zero pre-baked stager_host_bridge execution during pure-WASM cold-boot tests"
)]
pub fn check_stager_host_bridge_allowed() {
    if is_stager_host_bridge_forbidden() {
        panic!(
            "Pre-baked stager_host_bridge execution is forbidden in pure-WASM full-source bootstrap mode"
        );
    }
}

/// Runs `run` with thread-scoped enforcement (propagated into spawned WASM
/// session worker jobs) that zero pre-baked `stager_host_bridge` routines execute.
pub fn with_stager_host_bridge_forbidden_for_test<R>(
    run: impl FnOnce() -> R,
) -> R {
    let _guard = push_stager_host_bridge_forbidden_for_worker();
    run()
}
