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

//! Native desktop webview embedding and window integration.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

/// Opens an `http://` or `https://` URL in the user's default web browser.
pub fn open_browser_url(url: &str) -> Result<()> {
    #[cfg(not(target_os = "macos"))]
    {
        webbrowser::open(url).map_err(|err| anyhow::anyhow!("{err}"))
    }

    #[cfg(target_os = "macos")]
    {
        anyhow::ensure!(
            url.starts_with("http://") || url.starts_with("https://"),
            "Refusing to open non-HTTP(S) URL: {url}"
        );
        let status = std::process::Command::new("/usr/bin/open")
            .arg("--")
            .arg(url)
            .status()
            .context("Failed to execute /usr/bin/open")?;
        anyhow::ensure!(
            status.success(),
            "/usr/bin/open exited with status {status}"
        );
        Ok(())
    }
}

pub fn start_webview(url: String) {
    if open_browser_url(&url).is_err() {
        eprintln!("Failed to open web browser to URL: {url}");
    }
}
