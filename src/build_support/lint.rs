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

//! Linting and source verification tools for Collective Toolbox.

pub mod cert_packages;
pub mod deny_config;
pub mod format_log;
pub mod headers;
pub mod helper;
pub mod insecure_curl;
pub mod patches;
pub mod runner;
pub mod stagel;
#[rustfmt::skip]
#[path = "lint/stagel_linter.generated.rs"]
pub mod stagel_linter;
pub mod test_boilerplate;
pub mod unwrap_or;
pub mod vendor_versions;
pub mod workspace_crates;
