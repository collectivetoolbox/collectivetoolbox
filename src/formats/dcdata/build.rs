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

//! Build script generating `dc.generated.rs` and `syntax/role.generated.rs`
//! from the authoritative system graph in `assets/data/graph/`.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace crate prelude"
)]
pub(crate) use ctb_utilities::*;

fn main() -> Result<()> {
    println!("cargo:rerun-if-changed=../../../assets/data/graph");
    println!("cargo:rerun-if-changed=dc.generated.rs");
    println!("cargo:rerun-if-changed=data-src/stage_1_impls/std/dc_val.sl3");
    println!("cargo:rerun-if-changed=data-src/stage_1_impls/std/dc.generated.sl3");
    println!("cargo:rerun-if-changed=data-src/stage_1_impls/std/format.generated.sl3");
    println!("cargo:rerun-if-changed=data-src/stage_1_impls/std/wasm.generated.sl3");
    println!("cargo:rerun-if-changed=syntax/role.generated.rs");

    let repo_root = ctb_build_support::find_repository_root()?;
    let index =
        ctb_build_support::graph_index::BuildGraphIndex::from_repo_root(
            &repo_root,
        )?;
    ctb_build_support::dc_codegen::generate_dc_file_from_index(
        &repo_root, &index,
    )?;
    let dc_sl3_path = repo_root
        .join("src/formats/dcdata/data-src/stage_1_impls/std/dc.generated.sl3");
    if !dc_sl3_path.exists()
        || !index
            .stagel_namespace_export_ids(&["std", "dc"])?
            .is_empty()
    {
        ctb_build_support::dc_codegen::generate_stagel_dc_file_from_index(
            &repo_root, &index,
        )?;
    }
    let fmt_sl3_path = repo_root.join(
        "src/formats/dcdata/data-src/stage_1_impls/std/format.generated.sl3",
    );
    if !fmt_sl3_path.exists()
        || !index
            .stagel_namespace_export_ids(&["std", "format"])?
            .is_empty()
    {
        ctb_build_support::dc_codegen::generate_stagel_format_file_from_index(
            &repo_root, &index,
        )?;
    }
    let wasm_sl3_path = repo_root
        .join("src/formats/dcdata/data-src/stage_1_impls/std/wasm.generated.sl3");
    if !wasm_sl3_path.exists()
        || !index
            .stagel_namespace_export_ids(&["std", "wasm"])?
            .is_empty()
    {
        ctb_build_support::dc_codegen::generate_stagel_wasm_file_from_index(
            &repo_root, &index,
        )?;
    }
    ctb_build_support::dc_codegen::generate_role_file_from_index(
        &repo_root, &index,
    )?;
    Ok(())
}
