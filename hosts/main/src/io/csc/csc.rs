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

//! Checksummed Copy (`csc`): Attempts to provide high-integrity, crash-safe, verified, resumable file tree copying. Not yet ready for production use. Has some caveats around its use - see docs/csc-safety.md. In particular, other applications modifying the source or target directory trees can completely mess it up.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace crate prelude"
)]
pub(crate) use ctb_utilities::*;

pub mod archive;
pub mod args;
pub mod cli;
pub mod copy_engine;
pub mod diff_engine;
pub mod index_engine;
pub mod index_meta;
pub mod journal;
pub mod move_engine;
pub mod path_resolution;
pub mod search_engine;
mod section;
pub mod verifier;

#[cfg(all(test, unix))]
pub(crate) fn run_permission_test_unprivileged(
    test_path: &str,
) -> Result<bool> {
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::process::CommandExt;
    if nix::unistd::geteuid().as_raw() != 0 {
        return Ok(false);
    }
    let child_tmp = tempfile::tempdir()?;
    std::fs::set_permissions(
        child_tmp.path(),
        std::fs::Permissions::from_mode(0o1777),
    )?;
    let output = std::process::Command::new(std::env::current_exe()?)
        .arg("--exact")
        .arg(test_path)
        .arg("--nocapture")
        .env("TMPDIR", child_tmp.path())
        .env_remove("CTB_TEST_STORAGE_DIR")
        .uid(65534)
        .gid(65534)
        .output()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    anyhow::ensure!(
        output.status.success() && stdout.contains("1 passed"),
        "Unprivileged permission test failed: {stdout}\n{stderr}"
    );
    Ok(true)
}
