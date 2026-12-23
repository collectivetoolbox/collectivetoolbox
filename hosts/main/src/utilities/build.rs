// SPDX-License-Identifier: AGPL-3.0-or-later AND MIT
// SPDX-License-Identifier for parts derived from workspace-filter: MIT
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

// Parts of this code are adapted from the workspace-filter crate:

// Copyright 2025 Ossian Mapes

// See additional licensing details at end of file.

//! Build script for ctb-utilities code generation and version metadata.

use anyhow::{Result, bail};
use cargo_metadata::MetadataCommand;

fn main() -> Result<()> {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")?;
    let manifest_dir = std::path::PathBuf::from(manifest_dir);
    let metadata = MetadataCommand::new().exec()?;
    ctb_build_support::ipc_codegen::generate_workspace_ipc_methods_with_metadata(
        &manifest_dir,
        &metadata,
    )?;
    ctb_build_support::ipc_codegen::generate_ipc_service_boilerplate_with_metadata(
        &manifest_dir,
        &metadata,
    )?;

    println!("cargo:rerun-if-changed=../../../../assets/data/graph");
    println!(
        "cargo:rerun-if-changed=../formats/dcdata/syntax/role.generated.rs"
    );
    println!("cargo:rerun-if-changed=../formats/dcdata/dc.generated.rs");
    let repo_root = ctb_build_support::find_repository_root_from(&manifest_dir)?;
    let index =
        ctb_build_support::graph_index::BuildGraphIndex::from_repo_root(
            &repo_root,
        )?;
    ctb_build_support::format_id_codegen::generate_format_id_file_from_index(
        &repo_root, &index,
    )?;
    ctb_build_support::dc_codegen::generate_dc_file_from_index(
        &repo_root, &index,
    )?;
    ctb_build_support::dc_codegen::generate_role_file_from_index(
        &repo_root, &index,
    )?;
    ctb_build_support::extension_codegen::generate_extension_data_file_from_index(
        &repo_root, &index,
    )?;
    ctb_build_support::encoding_codegen::generate_encoding_file_from_index(
        &repo_root, &index,
    )?;
    ctb_build_support::format_support_codegen::generate_format_support_file_from_index(
        &repo_root, &index,
    )?;

    let filter = workspace_filter_build::build();
    if filter.is_err() {
        let Some(err) = filter.err() else {
            bail!("Failed to build workspace filter: unknown error");
        };
        bail!("Failed to build workspace filter: {err}");
    }

    // get the main ctoolbox package version
    let ctb_version = metadata
        .workspace_packages()
        .into_iter()
        .find(|p| p.name == "ctoolbox");
    let ctb_version = match ctb_version {
        Some(pkg) => pkg.version.to_string(),
        None => "ERROR GETTING CTOOLBOX VERSION".to_string(),
    };

    println!("cargo:rustc-env=CTB_VERSION={ctb_version}");

    let workspace_root = if let Some(src_dir) = manifest_dir.parent() {
        if let Some(root) = src_dir.parent() {
            root.to_string_lossy().to_string()
        } else {
            src_dir.to_string_lossy().to_string()
        }
    } else {
        manifest_dir.to_string_lossy().to_string()
    };
    println!("cargo:rustc-env=CTB_HOST_WORKSPACE_ROOT={workspace_root}");

    // Reason for fallback: optional test root environment variable defaults to empty string if unset
    let win_root = std::env::var("CTB_WIN_TEST_ROOT").unwrap_or_default();
    println!("cargo:rustc-env=CTB_WIN_TEST_ROOT={win_root}");

    Ok(())
}

/*

// From workspace-filter:

Copyright 2025 Ossian Mapes

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the “Software”), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
*/
