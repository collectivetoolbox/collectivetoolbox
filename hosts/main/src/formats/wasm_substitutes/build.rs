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

//! Build script wiring `.gitignore`d `built/graph-substitutes/umbrella/mod.generated.rs`
//! when present and falling back cleanly to an empty registry on fresh clones.

use std::env;
use std::fs;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo::rustc-check-cfg=cfg(ctb_has_generated_substitutes)");
    println!("cargo::rerun-if-env-changed=CTB_DISABLE_GENERATED_SUBSTITUTES");

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);
    let repo_root = manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .and_then(|p| p.parent())
        .and_then(|p| p.parent())
        .and_then(|p| p.parent())
        .ok_or("Expected hosts/main/src/formats/wasm_substitutes under repository root")?;
    let gen_dir = repo_root.join("built/graph-substitutes/umbrella");
    let gen_mod = gen_dir.join("mod.generated.rs");
    let gen_stamp = gen_dir.join("domain.stamp");

    println!("cargo::rerun-if-changed=build.rs");
    if gen_mod.is_file() {
        println!("cargo::rerun-if-changed={}", gen_mod.display());
    }
    if gen_stamp.is_file() {
        println!("cargo::rerun-if-changed={}", gen_stamp.display());
    } else {
        let mut ancestor = gen_dir.as_path();
        while !ancestor.exists() {
            let Some(parent) = ancestor.parent() else {
                break;
            };
            ancestor = parent;
        }
        println!("cargo::rerun-if-changed={}", ancestor.display());
    }

    if env::var_os("CTB_DISABLE_GENERATED_SUBSTITUTES").is_none()
        && gen_mod.is_file()
    {
        let out_dir = PathBuf::from(env::var("OUT_DIR")?);
        let bridge = format!(
            "#[path = {:?}]\nmod generated_umbrella;\npub use generated_umbrella::*;\n",
            gen_mod
        );
        fs::write(out_dir.join("umbrella_bridge.rs"), bridge)?;
        println!("cargo::rustc-cfg=ctb_has_generated_substitutes");
    }
    Ok(())
}
