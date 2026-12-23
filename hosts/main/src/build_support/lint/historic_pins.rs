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

//! Linter rule enforcing the weekly historic-pin replay capture policy under
//! `src/formats/dcstring/tests/fixtures/historic_pin_replay/<YYYY>/<YYYYMMDD>_<short_commit>/`.
//!
//! Verifies:
//! 1. Year-folder layout (`<YYYY>/<YYYYMMDD>_<short_commit>/<case>/snapshot.json`)
//!    and consistency between folder date prefixes and `snapshot.json`'s
//!    `commit_date`.
//! 2. No gap greater than [`MAX_HISTORIC_PIN_GAP_DAYS`] (7 days) between
//!    consecutive captured commit dates.
//! 3. When running in a Git checkout, `HEAD`'s commit date (`git log -1 --format=%cs HEAD`)
//!    is at most [`MAX_HISTORIC_PIN_GAP_DAYS`] (7 days) newer than the most
//!    recent captured pin snapshot (deterministic across historical checkouts).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;

/// Maximum permitted gap in calendar days between consecutive historic-pin
/// snapshots and between the latest snapshot and `HEAD`.
pub const MAX_HISTORIC_PIN_GAP_DAYS: i64 = 7;

#[derive(Deserialize)]
struct SnapshotDateOnly {
    commit_date: String,
    commit_short: String,
}

fn is_leap_year(year: i64) -> bool {
    (year.rem_euclid(4) == 0 && year.rem_euclid(100) != 0)
        || year.rem_euclid(400) == 0
}

fn days_in_month(year: i64, month: i64) -> Option<i64> {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
        4 | 6 | 9 | 11 => Some(30),
        2 => Some(if is_leap_year(year) { 29 } else { 28 }),
        _ => None,
    }
}

/// Converts a validated `(year, month, day)` proleptic Gregorian date to days
/// since `1970-01-01` (Howard Hinnant's civil-from-days inverse algorithm).
fn civil_to_epoch_days(year: i64, month: i64, day: i64) -> Option<i64> {
    let max_day = days_in_month(year, month)?;
    if !(1..=max_day).contains(&day) {
        return None;
    }
    let y_adj = if month <= 2 {
        year.checked_sub(1)?
    } else {
        year
    };
    let era = y_adj.div_euclid(400);
    let yoe = y_adj.checked_sub(era.checked_mul(400)?)?;
    let m_shift = if month > 2 {
        month.checked_sub(3)?
    } else {
        month.checked_add(9)?
    };
    let doy = m_shift
        .checked_mul(153)?
        .checked_add(2)?
        .div_euclid(5)
        .checked_add(day)?
        .checked_sub(1)?;
    let doe = yoe
        .checked_mul(365)?
        .checked_add(yoe.div_euclid(4))?
        .checked_sub(yoe.div_euclid(100))?
        .checked_add(doy)?;
    era.checked_mul(146_097)?
        .checked_add(doe)?
        .checked_sub(719_468)
}

/// Parses an ISO `YYYY-MM-DD` date string into `(compact_yyyymmdd, epoch_days)`.
pub fn parse_iso_date(date_str: &str) -> Result<(String, i64)> {
    let parts: Vec<&str> = date_str.split('-').collect();
    let [y_str, m_str, d_str] = parts.as_slice() else {
        bail!("Invalid ISO date '{date_str}': expected YYYY-MM-DD");
    };
    ensure!(
        y_str.len() == 4
            && m_str.len() == 2
            && d_str.len() == 2
            && y_str.bytes().all(|b| b.is_ascii_digit())
            && m_str.bytes().all(|b| b.is_ascii_digit())
            && d_str.bytes().all(|b| b.is_ascii_digit()),
        "Invalid ISO date '{date_str}': expected 4-2-2 ASCII digits"
    );
    let year: i64 = y_str.parse().context("Invalid year")?;
    let month: i64 = m_str.parse().context("Invalid month")?;
    let day: i64 = d_str.parse().context("Invalid day")?;
    let Some(days) = civil_to_epoch_days(year, month, day) else {
        bail!("Out-of-range calendar date '{date_str}'");
    };
    Ok((format!("{y_str}{m_str}{d_str}"), days))
}

fn query_git_head_iso_date(workspace_root: &Path) -> Option<String> {
    if !workspace_root.join(".git").exists() {
        return None;
    }
    let output = Command::new("git")
        .arg("-C")
        .arg(workspace_root)
        .args([
            "-c",
            "safe.directory=*",
            "log",
            "-1",
            "--format=%cs",
            "HEAD",
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let s = String::from_utf8(output.stdout).ok()?;
    let trimmed = s.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

/// Validates historic-pin replay directory layout, consecutive snapshot gaps,
/// and optional `head_iso_date` recency (`<= 7` days).
///
/// Returns `(commit_snapshot_count, violations)`.
pub fn check_fixture_root(
    fixture_root: &Path,
    head_iso_date: Option<&str>,
) -> Result<(usize, Vec<String>)> {
    let mut violations = Vec::new();
    if !fixture_root.is_dir() {
        violations.push(format!(
            "missing historic pin replay fixture root {}",
            fixture_root.display()
        ));
        return Ok((0, violations));
    }

    // Map `<YYYYMMDD>_<short_commit>` -> `(iso_date, epoch_days)`
    let mut commit_dates: BTreeMap<String, (String, i64)> = BTreeMap::new();

    for year_res in fs::read_dir(fixture_root)
        .with_context(|| format!("failed to read {}", fixture_root.display()))?
    {
        let year_entry = year_res?;
        if !year_entry.file_type()?.is_dir() {
            continue;
        }
        let Ok(year_name) = year_entry.file_name().into_string() else {
            violations.push(format!(
                "non-UTF-8 directory under {}",
                fixture_root.display()
            ));
            continue;
        };
        if year_name.len() != 4 || !year_name.bytes().all(|b| b.is_ascii_digit())
        {
            violations.push(format!(
                "expected 4-digit year folder under {}, found '{year_name}'",
                fixture_root.display()
            ));
            continue;
        }

        let year_path = year_entry.path();
        for commit_res in fs::read_dir(&year_path)
            .with_context(|| format!("failed to read {}", year_path.display()))?
        {
            let commit_entry = commit_res?;
            if !commit_entry.file_type()?.is_dir() {
                continue;
            }
            let Ok(commit_dir_name) = commit_entry.file_name().into_string()
            else {
                violations.push(format!(
                    "non-UTF-8 commit directory under {}",
                    year_path.display()
                ));
                continue;
            };
            if !commit_dir_name.starts_with(&year_name) {
                violations.push(format!(
                    "commit folder '{commit_dir_name}' does not match year folder '{year_name}'"
                ));
                continue;
            }
            let Some((folder_yyyymmdd, folder_short)) =
                commit_dir_name.split_once('_')
            else {
                violations.push(format!(
                    "commit folder '{commit_dir_name}' must be named <YYYYMMDD>_<short_commit>"
                ));
                continue;
            };

            let commit_path = commit_entry.path();
            let mut saw_case = false;
            let mut recorded_date: Option<(String, i64)> = None;
            for case_res in fs::read_dir(&commit_path).with_context(|| {
                format!("failed to read {}", commit_path.display())
            })? {
                let case_entry = case_res?;
                if !case_entry.file_type()?.is_dir() {
                    continue;
                }
                saw_case = true;
                let snap_path = case_entry.path().join("snapshot.json");
                let Ok(snap_raw) = fs::read_to_string(&snap_path) else {
                    violations.push(format!(
                        "missing snapshot.json in {}",
                        case_entry.path().display()
                    ));
                    continue;
                };
                let meta: SnapshotDateOnly = match serde_json::from_str(&snap_raw)
                {
                    Ok(m) => m,
                    Err(err) => {
                        violations.push(format!(
                            "invalid snapshot.json in {}: {err}",
                            snap_path.display()
                        ));
                        continue;
                    }
                };
                if meta.commit_short != folder_short {
                    violations.push(format!(
                        "{}: commit_short '{}' does not match folder suffix '{folder_short}'",
                        snap_path.display(),
                        meta.commit_short
                    ));
                }
                match parse_iso_date(&meta.commit_date) {
                    Ok((compact, days)) => {
                        if compact != folder_yyyymmdd {
                            violations.push(format!(
                                "{}: commit_date '{}' does not match folder prefix '{folder_yyyymmdd}'",
                                snap_path.display(),
                                meta.commit_date
                            ));
                        }
                        if let Some((ref prev_iso, _)) = recorded_date {
                            if prev_iso != &meta.commit_date {
                                violations.push(format!(
                                    "{}: inconsistent commit_date '{}' vs '{prev_iso}' within {commit_dir_name}",
                                    snap_path.display(),
                                    meta.commit_date
                                ));
                            }
                        } else {
                            recorded_date = Some((meta.commit_date, days));
                        }
                    }
                    Err(err) => violations.push(format!(
                        "{}: {err}",
                        snap_path.display()
                    )),
                }
            }

            if !saw_case {
                violations.push(format!(
                    "commit folder '{}' contains zero case directories",
                    commit_path.display()
                ));
            } else if let Some(date_pair) = recorded_date {
                commit_dates.insert(commit_dir_name, date_pair);
            }
        }
    }

    if commit_dates.is_empty() {
        violations.push(format!(
            "no historic pin replay snapshots found under {}",
            fixture_root.display()
        ));
        return Ok((0, violations));
    }

    let mut ordered: Vec<(&str, &str, i64)> = commit_dates
        .iter()
        .map(|(dir, (iso, days))| (dir.as_str(), iso.as_str(), *days))
        .collect();
    ordered.sort_by(|a, b| a.2.cmp(&b.2).then_with(|| a.0.cmp(b.0)));

    let mut prev_opt: Option<(&str, &str, i64)> = None;
    for &(dir, iso, days) in &ordered {
        if let Some((prev_dir, prev_iso, prev_days)) = prev_opt
            && let Some(gap) = days.checked_sub(prev_days)
            && gap > MAX_HISTORIC_PIN_GAP_DAYS
        {
            violations.push(format!(
                "gap of {gap} days between historic pin snapshots {prev_dir} ({prev_iso}) and {dir} ({iso}) exceeds {MAX_HISTORIC_PIN_GAP_DAYS} days; backfill an intermediate pin per notes/skills/historic-pin-replay.md"
            ));
        }
        prev_opt = Some((dir, iso, days));
    }

    if let Some(head_iso) = head_iso_date {
        match parse_iso_date(head_iso) {
            Ok((_compact, head_days)) => {
                if let Some(&(latest_dir, latest_iso, latest_days)) =
                    ordered.last()
                    && let Some(staleness) = head_days.checked_sub(latest_days)
                    && staleness > MAX_HISTORIC_PIN_GAP_DAYS
                {
                    violations.push(format!(
                        "latest historic pin snapshot {latest_dir} ({latest_iso}) is {staleness} days behind HEAD ({head_iso}), exceeding the {MAX_HISTORIC_PIN_GAP_DAYS}-day maximum; capture new pin fixtures per notes/skills/historic-pin-replay.md"
                    ));
                }
            }
            Err(err) => violations.push(format!(
                "failed to parse git HEAD commit date '{head_iso}': {err}"
            )),
        }
    }

    Ok((commit_dates.len(), violations))
}

/// Checks the workspace's historic-pin replay fixtures against `HEAD`.
pub fn check_workspace(workspace_root: &Path) -> Result<(usize, Vec<String>)> {
    let fixture_root = workspace_root
        .join("src")
        .join("formats")
        .join("dcstring")
        .join("tests")
        .join("fixtures")
        .join("historic_pin_replay");
    let head_iso = query_git_head_iso_date(workspace_root);
    check_fixture_root(&fixture_root, head_iso.as_deref())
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

    fn write_mock_snapshot(
        root: &Path,
        year: &str,
        folder: &str,
        commit_short: &str,
        commit_date: &str,
    ) {
        let case_dir = root.join(year).join(folder).join("sample_case");
        fs::create_dir_all(&case_dir).unwrap();
        fs::write(
            case_dir.join("snapshot.json"),
            format!(
                r#"{{"name":"sample_case","commit_short":"{commit_short}","commit_date":"{commit_date}"}}"#
            ),
        )
        .unwrap();
    }

    #[test]
    fn test_parse_iso_date_and_day_deltas() {
        let (c1, d1) = parse_iso_date("2026-11-26").unwrap();
        let (c2, d2) = parse_iso_date("2026-12-02").unwrap();
        assert_eq!(c1, "20261126");
        assert_eq!(c2, "20261202");
        assert_eq!(d2 - d1, 6);
        assert!(parse_iso_date("2026-02-29").is_err());
        assert!(parse_iso_date("2024-02-29").is_ok());
    }

    #[test]
    fn test_check_fixture_root_enforces_seven_day_gap_and_head_staleness() {
        let tmp = std::env::temp_dir().join(format!(
            "ctb_lint_historic_pins_test_{}",
            std::process::id()
        ));
        if tmp.exists() {
            fs::remove_dir_all(&tmp).unwrap();
        }
        write_mock_snapshot(
            &tmp,
            "2026",
            "20261201_aaaaaaaaa",
            "aaaaaaaaa",
            "2026-12-01",
        );
        write_mock_snapshot(
            &tmp,
            "2026",
            "20261208_bbbbbbbbb",
            "bbbbbbbbb",
            "2026-12-08",
        );

        let (count, ok_violations) =
            check_fixture_root(&tmp, Some("2026-12-15")).unwrap();
        assert_eq!(count, 2);
        assert!(ok_violations.is_empty(), "{ok_violations:?}");

        let (_count, stale_violations) =
            check_fixture_root(&tmp, Some("2026-12-16")).unwrap();
        assert_eq!(stale_violations.len(), 1);
        assert!(stale_violations[0].contains("8 days behind HEAD"));

        write_mock_snapshot(
            &tmp,
            "2026",
            "20261217_ccccccccc",
            "ccccccccc",
            "2026-12-17",
        );
        let (_count, gap_violations) =
            check_fixture_root(&tmp, Some("2026-12-17")).unwrap();
        assert_eq!(gap_violations.len(), 1);
        assert!(gap_violations[0].contains("gap of 9 days"));

        fs::remove_dir_all(&tmp).unwrap();
    }
}
