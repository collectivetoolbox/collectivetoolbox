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

//! CLI entry point for `ctb-macho-ld`.

use std::env;

use anyhow::Result;
use ctb_build_support::macho_ld::{LinkerConfig, run_linker};

fn main() -> Result<()> {
    let raw_args: Vec<String> = env::args().skip(1).collect();
    let config = LinkerConfig::parse_args(&raw_args)?;
    run_linker(&config)
}
