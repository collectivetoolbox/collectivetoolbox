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

//! Regenerates `stagel_linter.generated.rs` and `stager_host_bridge.generated.rs`
//! from the StageL 3 / StageR 3 standard-library sources.

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let check_only = args.iter().any(|a| a == "--check");
    let stage1_only = args.iter().any(|a| a == "--stage1");
    let bootstrap = args.iter().any(|a| a == "--bootstrap");
    let repo_root = match ctb_formats_dcdata::find_repository_root() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("Error locating repository root: {e:#}");
            return ExitCode::FAILURE;
        }
    };
    let res = if stage1_only {
        ctb_formats_stagel::stagel3::stager_codegen::sync_stage1_compiler_rust_file(
            &repo_root,
            check_only,
        )
    } else {
        ctb_formats_stagel::stagel3::stager_codegen::sync_generated_stager_rust_files_with_options(
            &repo_root,
            check_only,
            bootstrap,
        )
    };
    match res {
        Ok(updated) => {
            if check_only {
                println!("Generated StageL/StageR Rust support modules are up to date.");
            } else {
                println!("Updated {updated} generated StageL/StageR Rust support file(s).");
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("Error generating StageL/StageR Rust support modules: {e:#}");
            ExitCode::FAILURE
        }
    }
}
