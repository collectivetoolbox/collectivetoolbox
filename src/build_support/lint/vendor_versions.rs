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

//! Lint tool to check if vendored packages in `vendor/` (excluding
//! `vendor/ctb-vendored/` and `vendor/upstream-for-reference/`) have newer
//! versions available on crates.io than the versions the patched packages are
//! based on.

use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result};
use semver::Version;
use serde::Deserialize;
use toml::{Table, Value};

#[derive(Deserialize)]
struct CrateResponse {
    #[serde(rename = "crate")]
    crate_info: CrateInfo,
}

#[derive(Deserialize)]
struct CrateInfo {
    max_version: Option<String>,
    max_stable_version: Option<String>,
}

#[derive(Debug)]
pub struct OutdatedPackage {
    pub crate_name: String,
    pub local_version: String,
    pub crates_io_version: String,
}

/// Discovers vendored crates and checks their latest versions on crates.io.
pub fn check_outdated_packages(
    workspace_root: &Path,
) -> Result<Vec<OutdatedPackage>> {
    let vendor_dir = workspace_root.join("vendor");
    if !vendor_dir.is_dir() {
        return Ok(Vec::new());
    }

    let vendored_crates = find_vendored_crates(&vendor_dir)?;
    let mut outdated = Vec::new();

    for (crate_name, local_ver_str) in vendored_crates {
        let Some(crates_io_ver_str) = fetch_crates_io_version(&crate_name)
        else {
            continue;
        };

        let Ok(local_semver) = Version::parse(&local_ver_str) else {
            continue;
        };
        let Ok(crates_io_semver) = Version::parse(&crates_io_ver_str) else {
            continue;
        };

        if crates_io_semver > local_semver {
            outdated.push(OutdatedPackage {
                crate_name,
                local_version: local_ver_str,
                crates_io_version: crates_io_ver_str,
            });
        }
    }

    Ok(outdated)
}

/// Runs vendor versions check.
pub fn run(workspace_root: &Path, offline: bool) -> Result<()> {
    if offline {
        println!(
            "================================================================================"
        );
        println!(
            "==================== VENDORED PACKAGE VERSION CHECK SKIPPED ===================="
        );
        println!(
            "================================================================================"
        );
        println!(
            "Skipping crates.io version check for vendored packages (--offline specified)."
        );
        println!(
            "================================================================================"
        );
        println!(
            "================================================================================"
        );
        return Ok(());
    }

    let outdated = check_outdated_packages(workspace_root)?;

    if outdated.is_empty() {
        println!(
            "vendored package version lint passed (all vendored packages up to date)"
        );
        return Ok(());
    }

    println!(
        "================================================================================"
    );
    println!(
        "==================== VENDORED PACKAGE VERSION CHECK WARNING ===================="
    );
    println!(
        "================================================================================"
    );
    println!(
        "WARNING: The following vendored packages in vendor/ have newer versions available on crates.io:\n"
    );
    for pkg in &outdated {
        println!(
            "  - {}: local version {} (crates.io latest stable: {})",
            pkg.crate_name, pkg.local_version, pkg.crates_io_version
        );
    }
    println!();
    println!(
        "Please consider updating these patched dependencies when appropriate."
    );
    println!(
        "================================================================================"
    );
    println!(
        "================================================================================"
    );

    Ok(())
}

/// Discovers vendored crates directly inside `vendor/`, excluding
/// `ctb-vendored` and `upstream-for-reference`.
pub fn find_vendored_crates(
    vendor_dir: &Path,
) -> Result<Vec<(String, String)>> {
    let mut results = Vec::new();
    let entries = fs::read_dir(vendor_dir).with_context(|| {
        format!("failed to read directory {}", vendor_dir.display())
    })?;

    for entry in entries {
        let entry = entry?;
        let file_name = entry.file_name();
        let name_str = file_name.to_string_lossy();

        if name_str == "ctb-vendored" || name_str == "upstream-for-reference" {
            continue;
        }

        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let cargo_toml = path.join("Cargo.toml");
        if !cargo_toml.is_file() {
            continue;
        }

        if let Ok(manifest) = parse_manifest(&cargo_toml) {
            if let Some(pkg_table) =
                manifest.get("package").and_then(Value::as_table)
            {
                let name = pkg_table
                    .get("name")
                    .and_then(Value::as_str)
                    .map(ToString::to_string);
                let version = pkg_table
                    .get("version")
                    .and_then(Value::as_str)
                    .map(ToString::to_string);

                if let (Some(name), Some(version)) = (name, version) {
                    results.push((name, version));
                }
            }
        }
    }

    results.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(results)
}

fn parse_manifest(path: &Path) -> Result<Table> {
    let text = fs::read_to_string(path).with_context(|| {
        format!("failed to read manifest {}", path.display())
    })?;
    text.parse::<Table>()
        .with_context(|| format!("failed to parse TOML in {}", path.display()))
}

/// Fetches the latest stable version for `crate_name` from crates.io API.
pub(crate) fn fetch_crates_io_version(crate_name: &str) -> Option<String> {
    let url = format!("https://crates.io/api/v1/crates/{crate_name}");
    let output = Command::new("curl")
        .args([
            "-s",
            "-f",
            "--connect-timeout",
            "5",
            "--max-time",
            "15",
            "-H",
            "User-Agent: ctoolbox-lint (crates-io-version-check)",
            &url,
        ])
        .output();

    let Ok(output) = output else {
        return None;
    };

    if !output.status.success() {
        return None;
    }

    let Ok(resp) = serde_json::from_slice::<CrateResponse>(&output.stdout)
    else {
        return None;
    };

    resp.crate_info
        .max_stable_version
        .or(resp.crate_info.max_version)
}
