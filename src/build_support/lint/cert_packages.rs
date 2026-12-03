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

//! Lint verifying that bundled root CA certificate packages in `Cargo.lock`
//! (such as `webpki-root-certs` and `webpki-roots`) are always up to date
//! with the latest stable releases on crates.io.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use semver::Version;
use toml::{Table, Value};

use super::vendor_versions::fetch_crates_io_version;

/// Canonical list of crates.io certificate-bundle packages whose locked
/// versions must stay current with upstream CA root updates.
pub const CERTIFICATE_PACKAGES: &[&str] =
    &["mozilla-root-store", "webpki-root-certs", "webpki-roots"];

/// A certificate package entry discovered in `Cargo.lock`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct LockedCertPackage {
    pub crate_name: String,
    pub locked_version: String,
}

/// A certificate package whose locked version is older than crates.io's latest
/// stable release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutdatedCertPackage {
    pub crate_name: String,
    pub locked_version: String,
    pub crates_io_version: String,
}

/// Aggregated result of checking locked certificate packages against crates.io.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct CertPackageReport {
    pub checked_count: usize,
    pub outdated: Vec<OutdatedCertPackage>,
    pub unreachable: Vec<String>,
}

/// Extracts all locked versions of tracked [`CERTIFICATE_PACKAGES`] from
/// `Cargo.lock` contents.
pub fn find_locked_cert_packages(
    lockfile_content: &str,
) -> Result<Vec<LockedCertPackage>> {
    let table: Table = lockfile_content
        .parse()
        .context("failed to parse Cargo.lock as TOML")?;
    let mut found = Vec::new();

    if let Some(packages) = table.get("package").and_then(Value::as_array) {
        for pkg in packages {
            let Some(pkg_table) = pkg.as_table() else {
                continue;
            };
            let Some(name) = pkg_table.get("name").and_then(Value::as_str)
            else {
                continue;
            };
            if !CERTIFICATE_PACKAGES.contains(&name) {
                continue;
            }
            let Some(version) =
                pkg_table.get("version").and_then(Value::as_str)
            else {
                continue;
            };
            found.push(LockedCertPackage {
                crate_name: name.to_string(),
                locked_version: version.to_string(),
            });
        }
    }

    found.sort();
    found.dedup();
    Ok(found)
}

/// Compares `locked` certificate packages against latest versions returned by
/// `fetch_latest`.
pub fn evaluate_cert_packages<F>(
    locked: &[LockedCertPackage],
    mut fetch_latest: F,
) -> CertPackageReport
where
    F: FnMut(&str) -> Option<String>,
{
    let mut report = CertPackageReport::default();
    let mut latest_cache: BTreeMap<String, Option<String>> = BTreeMap::new();

    for entry in locked {
        let latest_opt = latest_cache
            .entry(entry.crate_name.clone())
            .or_insert_with(|| fetch_latest(&entry.crate_name))
            .clone();

        let Some(latest_str) = latest_opt else {
            if !report.unreachable.contains(&entry.crate_name) {
                report.unreachable.push(entry.crate_name.clone());
            }
            continue;
        };

        report.checked_count = report.checked_count.saturating_add(1);

        let Ok(locked_semver) = Version::parse(&entry.locked_version) else {
            continue;
        };
        let Ok(latest_semver) = Version::parse(&latest_str) else {
            continue;
        };

        if latest_semver > locked_semver {
            report.outdated.push(OutdatedCertPackage {
                crate_name: entry.crate_name.clone(),
                locked_version: entry.locked_version.clone(),
                crates_io_version: latest_str,
            });
        }
    }

    report
}

/// Checks all tracked certificate packages in `<workspace_root>/Cargo.lock`
/// against crates.io.
pub fn check_workspace(workspace_root: &Path) -> Result<CertPackageReport> {
    let lock_path = workspace_root.join("Cargo.lock");
    let content = fs::read_to_string(&lock_path).with_context(|| {
        format!("failed to read lockfile {}", lock_path.display())
    })?;
    let locked = find_locked_cert_packages(&content)?;
    Ok(evaluate_cert_packages(&locked, fetch_crates_io_version))
}

/// Runs the certificate package freshness lint.
pub fn run(workspace_root: &Path, offline: bool) -> Result<()> {
    if offline {
        println!(
            "Skipping certificate package freshness check (--offline specified)."
        );
        return Ok(());
    }

    let report = check_workspace(workspace_root)?;

    if !report.unreachable.is_empty() {
        println!(
            "WARNING: Could not reach crates.io to verify freshness for certificate package(s): {}",
            report.unreachable.join(", ")
        );
    }

    if !report.outdated.is_empty() {
        eprintln!(
            "certificate package freshness lint failed: outdated root certificate package(s) in Cargo.lock:"
        );
        for pkg in &report.outdated {
            eprintln!(
                "  - {}: locked version {} (crates.io latest stable: {})",
                pkg.crate_name, pkg.locked_version, pkg.crates_io_version
            );
        }
        eprintln!(
            "Run `cargo update -p <crate>` (and re-vendor) so bundled root certificates stay current."
        );
        bail!(
            "{} certificate package(s) in Cargo.lock are outdated",
            report.outdated.len()
        );
    }

    println!(
        "certificate package freshness lint passed ({} locked certificate package(s) verified up to date)",
        report.checked_count
    );
    Ok(())
}

#[cfg(test)]
#[allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::unwrap_in_result,
    clippy::panic_in_result_fn,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "Standard repository test boilerplate"
)]
mod tests {
    use super::*;

    const SAMPLE_LOCK: &str = r#"
version = 4

[[package]]
name = "anyhow"
version = "1.0.95"

[[package]]
name = "webpki-root-certs"
version = "1.0.10"

[[package]]
name = "webpki-roots"
version = "1.0.12"
"#;

    #[test]
    fn test_find_locked_cert_packages_filters_and_sorts() {
        let locked = find_locked_cert_packages(SAMPLE_LOCK).unwrap();
        assert_eq!(
            locked,
            vec![
                LockedCertPackage {
                    crate_name: String::from("webpki-root-certs"),
                    locked_version: String::from("1.0.10"),
                },
                LockedCertPackage {
                    crate_name: String::from("webpki-roots"),
                    locked_version: String::from("1.0.12"),
                },
            ]
        );
    }

    #[test]
    fn test_evaluate_cert_packages_detects_outdated_and_unreachable() {
        let locked = find_locked_cert_packages(SAMPLE_LOCK).unwrap();
        let report = evaluate_cert_packages(&locked, |name| match name {
            "webpki-root-certs" => Some(String::from("1.0.12")),
            "webpki-roots" => Some(String::from("1.0.12")),
            _ => None,
        });
        assert_eq!(report.checked_count, 2);
        assert!(report.unreachable.is_empty());
        assert_eq!(
            report.outdated,
            vec![OutdatedCertPackage {
                crate_name: String::from("webpki-root-certs"),
                locked_version: String::from("1.0.10"),
                crates_io_version: String::from("1.0.12"),
            }]
        );

        let report_unreachable = evaluate_cert_packages(&locked, |_| None);
        assert_eq!(report_unreachable.checked_count, 0);
        assert!(report_unreachable.outdated.is_empty());
        assert_eq!(
            report_unreachable.unreachable,
            vec![
                String::from("webpki-root-certs"),
                String::from("webpki-roots"),
            ]
        );
    }
}
