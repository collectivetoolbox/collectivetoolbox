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

//! Compiles repository SPDX license header equivalences (`Dc 397 "Equivalent representations"` and
//! `Dc 561 "Partially equivalent representations"`) and System-block `LicenseRef-*` verbatim
//! license-text nodes (`Dc 2738 "License text corresponds to license"`) into `DesiredDatasetState`.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;
use ctb_build_support::license_consts::{
    AGPL_3_0_ONLY_COPYRIGHT_BLOCK, AGPL_COPYRIGHT_BLOCK, C_AGPL_COPYRIGHT_BLOCK,
    C_AGPL_HEADER, DEFAULT_AGPL_HEADER, HASH_AGPL_HEADER,
    HASH_BSD_DARWIN_HEADER, HTML_AGPL_HEADER, MARKDOWN_AGPL_HEADER,
    PAN_MIT_HEADER, SCHEME_GPL_HEADER, STAGEL_AGPL_HEADER, WAT_AGPL_HEADER,
};

const MACOS_SYSROOT_LICENSES_REL_PATH: &str =
    "hosts/main/src/build_support/license_consts/macos_sysroot_licenses.rs";
const FREEBSD_TIMEX_REL_PATH: &str =
    "vendor/freebsd-sysroot/src/freebsd/sys/sys/timex.h";
const FREEBSD_PPP_DEFS_REL_PATH: &str =
    "vendor/freebsd-sysroot/src/freebsd/sys/net/ppp_defs.h";

fn read_and_pin_utf8_file(
    repo_root: &Path,
    rel_path: &str,
    pinned_input_sha256s: &mut BTreeMap<String, String>,
) -> Result<String> {
    let full_path = repo_root.join(rel_path);
    let bytes = std::fs::read(&full_path)
        .with_context(|| format!("Failed to read {}", full_path.display()))?;
    pinned_input_sha256s.insert(rel_path.to_string(), sha256_bytes_hex(&bytes));
    String::from_utf8(bytes).with_context(|| {
        format!("License source file {} is not valid UTF-8", full_path.display())
    })
}

fn extract_freebsd_former_4_clause_text(src: &str) -> Result<String> {
    let marker = "From freebsd/COPYRIGHT:\n\n```\n";
    let (_, after_start) = src.split_once(marker).context(
        "Missing 'From freebsd/COPYRIGHT:' block in macos_sysroot_licenses.rs",
    )?;
    let (body, _) = after_start.split_once("\n```\n").context(
        "Unterminated 'From freebsd/COPYRIGHT:' fenced block in macos_sysroot_licenses.rs",
    )?;
    let trimmed = body.trim();
    ensure!(
        trimmed.starts_with("#\t@(#)COPYRIGHT\t8.2 (Berkeley) 3/21/94")
            && trimmed.ends_with("University of California, Berkeley"),
        "Unexpected FreeBSD COPYRIGHT block boundaries in macos_sysroot_licenses.rs"
    );
    Ok(trimmed.to_string())
}

fn extract_c_leading_license_comment(
    src: &str,
    start_marker: &str,
    expected_substr: &str,
    rel_path: &str,
) -> Result<String> {
    let idx = src.find(start_marker).with_context(|| {
        format!("Missing expected license comment opener in {rel_path}")
    })?;
    let tail = src.get(idx..).context("Invalid slice offset")?;
    let end_rel = tail.find("*/").with_context(|| {
        format!("Unterminated C license block comment in {rel_path}")
    })?;
    let close_end = end_rel.saturating_add(2);
    let block = tail
        .get(..close_end)
        .context("Invalid C block comment end slice")?
        .trim();
    ensure!(
        block.contains(expected_substr),
        "Extracted license comment from {rel_path} did not contain expected attribution '{expected_substr}'"
    );
    Ok(block.to_string())
}

pub(super) fn compile_repo_licenses_into_desired_state(
    repo_root: &Path,
    dc_defns: &[DcDefn],
    format_defns: &[DcDefn],
    desired: &mut DesiredDatasetState,
    pinned_input_sha256s: &mut BTreeMap<String, String>,
) -> Result<()> {
    let is_license_text_of_dc = dc_defns
        .iter()
        .find(|d| d.ident.as_deref() == Some("IsLicenseTextOf"))
        .map(|d| DcShorthand::from_global_id(d.dc_id))
        .context(
            "Missing required .Semantic:Relationship Short Dc @ident(\"IsLicenseTextOf\")",
        )?;

    let sh_equiv = sh(DC_EQUIVALENT_REPRESENTATIONS);
    let sh_partial_equiv = sh(DC_PARTIALLY_EQUIVALENT_REPRESENTATIONS);

    let mut license_by_spdx: BTreeMap<String, DcShorthand> = BTreeMap::new();
    for defn in format_defns {
        if defn.script != ".Formats:license" {
            continue;
        }
        let subj = DcShorthand::from_global_id(defn.dc_id);
        let spdx_id = defn.title.as_deref().with_context(|| {
            format!(
                "License Format Dc {subj} ('{}') must declare its normative SPDX identifier via @title(\"...\")",
                defn.name
            )
        })?;
        ensure!(
            !spdx_id.trim().is_empty(),
            "License Format Dc {subj} has an empty @title(...) SPDX identifier"
        );
        let prev = license_by_spdx.insert(spdx_id.to_string(), subj);
        ensure!(
            prev.is_none(),
            "Duplicate SPDX license @title({spdx_id:?}) in formats/license.csv"
        );

        // Attach canonical SPDX header line via Dc 397 "Equivalent representations".
        let spdx_header_line = format!("SPDX-License-Identifier: {spdx_id}");
        desired.multi_properties.insert(
            (subj, sh_equiv, make_string_value_spec(&spdx_header_line)),
            format!("{subj} SPDX header line {spdx_header_line:?}"),
        );
    }

    // Attach full textual copyright/license header blocks via Dc 561 "Partially equivalent representations".
    let partial_header_blocks: &[(&str, &[(&str, &str)])] = &[
        (
            "AGPL-3.0-or-later",
            &[
                ("DEFAULT_AGPL_HEADER", DEFAULT_AGPL_HEADER),
                ("C_AGPL_HEADER", C_AGPL_HEADER),
                ("HTML_AGPL_HEADER", HTML_AGPL_HEADER),
                ("MARKDOWN_AGPL_HEADER", MARKDOWN_AGPL_HEADER),
                ("HASH_AGPL_HEADER", HASH_AGPL_HEADER),
                ("WAT_AGPL_HEADER", WAT_AGPL_HEADER),
                ("STAGEL_AGPL_HEADER", STAGEL_AGPL_HEADER),
                ("AGPL_COPYRIGHT_BLOCK", AGPL_COPYRIGHT_BLOCK),
                ("C_AGPL_COPYRIGHT_BLOCK", C_AGPL_COPYRIGHT_BLOCK),
            ],
        ),
        (
            "AGPL-3.0-only",
            &[(
                "AGPL_3_0_ONLY_COPYRIGHT_BLOCK",
                AGPL_3_0_ONLY_COPYRIGHT_BLOCK,
            )],
        ),
        (
            "GPL-3.0-or-later",
            &[("SCHEME_GPL_HEADER", SCHEME_GPL_HEADER)],
        ),
        ("MIT", &[("PAN_MIT_HEADER", PAN_MIT_HEADER)]),
        (
            "BSD-2-Clause-Darwin",
            &[("HASH_BSD_DARWIN_HEADER", HASH_BSD_DARWIN_HEADER)],
        ),
    ];

    for &(spdx_id, headers) in partial_header_blocks {
        let &subj = license_by_spdx.get(spdx_id).with_context(|| {
            format!(
                "Missing expected repository license '{spdx_id}' in formats/license.csv"
            )
        })?;
        for &(label, block_text) in headers {
            desired.multi_properties.insert(
                (subj, sh_partial_equiv, make_string_value_spec(block_text)),
                format!("{subj} textual license header {label}"),
            );
        }
    }

    // Intern System-block full license text nodes for repository `LicenseRef-*` definitions
    // and link each text node to its License Format Dc via Dc 2738 (`IsLicenseTextOf`).
    let macos_licenses_src = read_and_pin_utf8_file(
        repo_root,
        MACOS_SYSROOT_LICENSES_REL_PATH,
        pinned_input_sha256s,
    )?;
    let timex_src = read_and_pin_utf8_file(
        repo_root,
        FREEBSD_TIMEX_REL_PATH,
        pinned_input_sha256s,
    )?;
    let ppp_defs_src = read_and_pin_utf8_file(
        repo_root,
        FREEBSD_PPP_DEFS_REL_PATH,
        pinned_input_sha256s,
    )?;

    let license_ref_texts = [
        (
            "LicenseRef-FreeBSD-former-4-clause",
            extract_freebsd_former_4_clause_text(&macos_licenses_src)?,
        ),
        (
            "LicenseRef-MIT-CMU-Delaware",
            extract_c_leading_license_comment(
                &timex_src,
                "/*-",
                "University of Delaware",
                FREEBSD_TIMEX_REL_PATH,
            )?,
        ),
        (
            "LicenseRef-MIT-ModernStyle-ANU",
            extract_c_leading_license_comment(
                &ppp_defs_src,
                "/*-",
                "Australian National University",
                FREEBSD_PPP_DEFS_REL_PATH,
            )?,
        ),
    ];

    for (spdx_id, full_text) in &license_ref_texts {
        let &license_subj = license_by_spdx.get(*spdx_id).with_context(|| {
            format!(
                "Missing expected LicenseRef '{spdx_id}' in formats/license.csv"
            )
        })?;
        desired.value_direct_statements.insert(
            (
                is_license_text_of_dc,
                make_string_value_spec(full_text),
                ValueSpec::Direct(license_subj),
            ),
            format!("License text corresponds to license ({spdx_id} -> {license_subj})"),
        );
    }

    Ok(())
}
