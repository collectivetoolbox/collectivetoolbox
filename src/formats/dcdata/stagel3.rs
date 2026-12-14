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

use std::sync::atomic::{AtomicUsize, Ordering};

pub mod ast;
pub mod dc_tokens;
pub mod eval;
pub mod parser;
pub mod seed_linker;
#[rustfmt::skip]
#[path = "stagel3/stager_host_bridge.generated.rs"]
pub mod stager_host_bridge;
pub mod stager_runner;
pub mod validator;

static STAGER_HOST_BRIDGE_FORBIDDEN_DEPTH: AtomicUsize = AtomicUsize::new(0);

struct StagerHostBridgeForbiddenGuard;

impl Drop for StagerHostBridgeForbiddenGuard {
    fn drop(&mut self) {
        STAGER_HOST_BRIDGE_FORBIDDEN_DEPTH.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Returns `true` when [`with_stager_host_bridge_forbidden_for_test`] is active.
#[must_use]
#[inline]
pub fn is_stager_host_bridge_forbidden() -> bool {
    STAGER_HOST_BRIDGE_FORBIDDEN_DEPTH.load(Ordering::SeqCst) != 0
}

/// Aborts the current test if any pre-baked `stager_host_bridge` wrapper is
/// invoked while [`with_stager_host_bridge_forbidden_for_test`] is active.
#[inline]
#[allow(
    clippy::panic,
    reason = "Intentional test-only poison guard enforcing zero pre-baked stager_host_bridge execution across all threads during pure-WASM cold-boot tests"
)]
pub fn check_stager_host_bridge_allowed() {
    if is_stager_host_bridge_forbidden() {
        panic!(
            "Pre-baked stager_host_bridge execution is forbidden in pure-WASM full-source bootstrap mode"
        );
    }
}

/// Runs `run` with process-wide enforcement (including spawned worker threads)
/// that zero pre-baked `stager_host_bridge` routines execute.
pub fn with_stager_host_bridge_forbidden_for_test<R>(
    run: impl FnOnce() -> R,
) -> R {
    STAGER_HOST_BRIDGE_FORBIDDEN_DEPTH.fetch_add(1, Ordering::SeqCst);
    let _guard = StagerHostBridgeForbiddenGuard;
    run()
}
