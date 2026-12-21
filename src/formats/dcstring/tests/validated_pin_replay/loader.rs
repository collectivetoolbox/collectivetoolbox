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

//! Fixture loader and weekly snapshot continuity checks for
//! `validated_pin_replay`.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Integration test submodule prelude"
)]
use ctb_utilities::*;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};

pub const MAX_SNAPSHOT_GAP_DAYS: i64 = 7;

#[derive(Debug, Clone, serde::Deserialize)]
pub struct ReplaySnapshotMeta {
    pub name: String,
    pub commit: String,
    pub commit_short: String,
    pub commit_date: String,
    pub pin: u128,
    pub evaluation_mode: String,
    #[serde(default)]
    pub shared_case_id: Option<String>,
    #[serde(default)]
    pub path2_in_graph_narrowing: bool,
    #[serde(default)]
    pub binary_output_payload_hex: Option<String>,
    #[serde(default)]
    pub expected_error_substring: Option<String>,
    #[serde(default)]
    pub verify_compiled_input_hex: Option<String>,
    #[serde(default)]
    pub verify_compiled_output_hex: Option<String>,
    pub description: String,
}

pub struct LoadedReplayFixture {
    pub commit_dir_name: String,
    pub case_dir: PathBuf,
    pub meta: ReplaySnapshotMeta,
    pub doc_bytes: Vec<u8>,
    pub input_bytes: Vec<u8>,
    pub expected_output_bytes: Option<Vec<u8>>,
}

pub struct SharedCaseBaseline {
    pub origin_label: String,
    pub pin: u128,
    pub doc_bytes: Vec<u8>,
    pub input_bytes: Vec<u8>,
    pub output_bytes: Option<Vec<u8>>,
    pub count: usize,
}

pub fn decode_hex_bytes(hex: &str) -> Result<Vec<u8>> {
    ensure!(
        hex.len().checked_rem(2) == Some(0),
        "Hex string has odd length {}",
        hex.len()
    );
    let mut out = Vec::with_capacity(hex.len().saturating_div(2));
    let bytes = hex.as_bytes();
    let mut idx = 0usize;
    while idx < bytes.len() {
        let pair = hex
            .get(idx..idx.saturating_add(2))
            .context("Hex slice out of bounds")?;
        let b = u8::from_str_radix(pair, 16)
            .with_context(|| format!("Invalid hex byte '{pair}'"))?;
        out.push(b);
        idx = idx.saturating_add(2);
    }
    Ok(out)
}

pub fn encode_hex_bytes(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(bytes.len().saturating_mul(2));
    for &b in bytes {
        let _ = write!(out, "{b:02x}");
    }
    out
}

pub fn fixture_root_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("historic_pin_replay")
}

fn parse_iso_date_epoch_days(date_str: &str) -> Result<i64> {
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
        "Invalid ISO date '{date_str}'"
    );
    let year: i64 = y_str.parse().context("Invalid year")?;
    let month: i64 = m_str.parse().context("Invalid month")?;
    let day: i64 = d_str.parse().context("Invalid day")?;
    let leap = (year.rem_euclid(4) == 0 && year.rem_euclid(100) != 0)
        || year.rem_euclid(400) == 0;
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if leap {
                29
            } else {
                28
            }
        }
        _ => bail!("Out-of-range month in '{date_str}'"),
    };
    ensure!(
        (1..=max_day).contains(&day),
        "Out-of-range day in '{date_str}'"
    );
    let y_adj = if month <= 2 {
        year.checked_sub(1).context("Year underflow")?
    } else {
        year
    };
    let era = y_adj.div_euclid(400);
    let yoe = y_adj
        .checked_sub(era.checked_mul(400).context("Era overflow")?)
        .context("yoe underflow")?;
    let m_shift = if month > 2 {
        month.checked_sub(3).context("Month shift underflow")?
    } else {
        month.checked_add(9).context("Month shift overflow")?
    };
    let doy = m_shift
        .checked_mul(153)
        .and_then(|v| v.checked_add(2))
        .map(|v| v.div_euclid(5))
        .and_then(|v| v.checked_add(day))
        .and_then(|v| v.checked_sub(1))
        .context("doy overflow")?;
    let doe = yoe
        .checked_mul(365)
        .and_then(|v| v.checked_add(yoe.div_euclid(4)))
        .and_then(|v| v.checked_sub(yoe.div_euclid(100)))
        .and_then(|v| v.checked_add(doy))
        .context("doe overflow")?;
    era.checked_mul(146_097)
        .and_then(|v| v.checked_add(doe))
        .and_then(|v| v.checked_sub(719_468))
        .context("epoch days overflow")
}

/// Verifies that consecutive captured commit snapshot dates from `2026-11-04`
/// onward have no gap greater than [`MAX_SNAPSHOT_GAP_DAYS`] (7 days).
pub fn verify_weekly_snapshot_cadence(
    fixtures: &[LoadedReplayFixture],
) -> Result<()> {
    let mut by_commit: BTreeMap<&str, (&str, i64)> = BTreeMap::new();
    for fx in fixtures {
        let days = parse_iso_date_epoch_days(&fx.meta.commit_date)?;
        if let Some(&(prev_iso, _)) = by_commit.get(fx.commit_dir_name.as_str())
        {
            ensure!(
                prev_iso == fx.meta.commit_date,
                "Inconsistent commit_date '{}' vs '{prev_iso}' inside {}",
                fx.meta.commit_date,
                fx.commit_dir_name
            );
        } else {
            by_commit.insert(
                fx.commit_dir_name.as_str(),
                (fx.meta.commit_date.as_str(), days),
            );
        }
    }
    let mut ordered: Vec<(&str, &str, i64)> = by_commit
        .into_iter()
        .map(|(dir, (iso, days))| (dir, iso, days))
        .collect();
    ordered.sort_by(|a, b| a.2.cmp(&b.2).then_with(|| a.0.cmp(b.0)));

    let mut prev: Option<(&str, &str, i64)> = None;
    for (dir, iso, days) in ordered {
        if let Some((prev_dir, prev_iso, prev_days)) = prev {
            let gap = days
                .checked_sub(prev_days)
                .context("Date difference underflow")?;
            ensure!(
                gap <= MAX_SNAPSHOT_GAP_DAYS,
                "Historic pin replay gap of {gap} days between {prev_dir} ({prev_iso}) and {dir} ({iso}) exceeds {MAX_SNAPSHOT_GAP_DAYS} days; backfill intermediate pins per notes/skills/historic-pin-replay.md"
            );
        }
        prev = Some((dir, iso, days));
    }
    Ok(())
}

pub fn load_all_replay_fixtures(
    root: &Path,
) -> Result<Vec<LoadedReplayFixture>> {
    ensure!(
        root.is_dir(),
        "Historic pin replay fixture directory missing: {}",
        root.display()
    );
    ensure!(
        root.join("README.md").is_file(),
        "Expected README.md in {}",
        root.display()
    );

    let mut commit_dirs: Vec<(String, PathBuf)> = Vec::new();
    for year_res in fs::read_dir(root)
        .with_context(|| format!("Failed to read {}", root.display()))?
    {
        let year_entry = year_res?;
        if !year_entry.file_type()?.is_dir() {
            continue;
        }
        let year_name = year_entry
            .file_name()
            .into_string()
            .map_err(|_| anyhow::anyhow!("Non-UTF-8 year dir name"))?;
        ensure!(
            year_name.len() == 4
                && year_name.bytes().all(|b| b.is_ascii_digit()),
            "Expected 4-digit year directory under {}, found '{year_name}'",
            root.display()
        );
        let year_path = year_entry.path();
        for entry_res in fs::read_dir(&year_path).with_context(|| {
            format!("Failed to read {}", year_path.display())
        })? {
            let entry = entry_res?;
            if !entry.file_type()?.is_dir() {
                continue;
            }
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| anyhow::anyhow!("Non-UTF-8 commit dir name"))?;
            ensure!(
                name.starts_with(&year_name),
                "Commit directory '{name}' does not match parent year directory '{year_name}' in {}",
                year_path.display()
            );
            commit_dirs.push((name, entry.path()));
        }
    }
    commit_dirs.sort_by(|a, b| a.0.cmp(&b.0));

    let mut fixtures = Vec::new();
    for (commit_dir_name, commit_path) in commit_dirs {
        let mut case_dirs: Vec<(String, PathBuf)> = Vec::new();
        for case_res in fs::read_dir(&commit_path).with_context(|| {
            format!("Failed to read {}", commit_path.display())
        })? {
            let entry = case_res?;
            if !entry.file_type()?.is_dir() {
                continue;
            }
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| anyhow::anyhow!("Non-UTF-8 case dir name"))?;
            case_dirs.push((name, entry.path()));
        }
        case_dirs.sort_by(|a, b| a.0.cmp(&b.0));
        ensure!(
            !case_dirs.is_empty(),
            "Commit fixture directory {} contains zero case folders",
            commit_path.display()
        );

        for (case_dir_name, case_dir) in case_dirs {
            let snap_path = case_dir.join("snapshot.json");
            let snap_str = fs::read_to_string(&snap_path).with_context(|| {
                format!("Missing snapshot.json in {}", case_dir.display())
            })?;
            let meta: ReplaySnapshotMeta = serde_json::from_str(&snap_str)
                .with_context(|| {
                    format!("Invalid snapshot.json in {}", case_dir.display())
                })?;
            ensure!(
                meta.name == case_dir_name,
                "snapshot.json name '{}' does not match folder '{}' in {}",
                meta.name,
                case_dir_name,
                case_dir.display()
            );
            ensure!(
                meta.commit.len() == 40
                    && meta.commit.starts_with(&meta.commit_short)
                    && commit_dir_name.ends_with(&meta.commit_short)
                    && !meta.commit_date.is_empty()
                    && !meta.description.is_empty(),
                "Malformed commit metadata in {}",
                snap_path.display()
            );

            let doc_bytes =
                fs::read(case_dir.join("document.dcmm")).with_context(|| {
                    format!("Missing document.dcmm in {}", case_dir.display())
                })?;
            let input_bytes =
                fs::read(case_dir.join("input.dcmm")).with_context(|| {
                    format!("Missing input.dcmm in {}", case_dir.display())
                })?;
            let out_path = case_dir.join("output.dcmm");
            let expected_output_bytes =
                if meta.expected_error_substring.is_some() {
                    ensure!(
                        !out_path.exists(),
                        "Negative replay fixture {} must not contain output.dcmm",
                        case_dir.display()
                    );
                    None
                } else {
                    Some(fs::read(&out_path).with_context(|| {
                        format!("Missing output.dcmm in {}", case_dir.display())
                    })?)
                };

            fixtures.push(LoadedReplayFixture {
                commit_dir_name: commit_dir_name.clone(),
                case_dir,
                meta,
                doc_bytes,
                input_bytes,
                expected_output_bytes,
            });
        }
    }
    Ok(fixtures)
}
