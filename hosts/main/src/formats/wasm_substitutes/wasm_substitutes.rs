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

//! Umbrella registry for Guix-style native safe-Rust System-graph substitutes
//! across overlaid `std/<domain>` crates, standalone computable Dc nodes, and
//! test-allowlisted historical snapshot pins.

use ::std::sync::OnceLock;

#[cfg(ctb_has_generated_substitutes)]
include!(concat!(env!("OUT_DIR"), "/umbrella_bridge.rs"));

#[cfg(not(ctb_has_generated_substitutes))]
fn register_umbrella_substitutes() {}

static SUBSTITUTES_REGISTERED: OnceLock<()> = OnceLock::new();

fn register_all_substitutes() {
    ctb_sub_std_core::register_domain_substitutes();
    ctb_sub_std_formats::register_domain_substitutes();
    ctb_sub_std_renderer::register_domain_substitutes();
    ctb_sub_std_runtime::register_domain_substitutes();
    register_umbrella_substitutes();
}

/// Registers all auto-discovered native System-graph substitutes with
/// [`ctb_wasm_substitute_rt`] once per process.
pub fn ensure_registered() {
    SUBSTITUTES_REGISTERED.get_or_init(register_all_substitutes);
}
