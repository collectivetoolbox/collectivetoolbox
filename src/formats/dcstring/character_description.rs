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

//! Unified character description tool supporting Unicode, Document Characters (Dcs),
//! Formats, and Global Graph IDs.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use anyhow::{Context, Result, anyhow};
pub use ctb_formats_unicode::character_description::{
    ControlNameFormat, DescriptionMode, DescriptionOptions, UnicodeVersion,
    describe as describe_unicode, describe_codepoint,
    describe_codepoint_with_options,
    describe_with_options as describe_unicode_with_options,
};
use ctb_storage_minimal::global_graph_layout::{
    FORMAT_REGION_END, FORMAT_REGION_START, SHORT_DC_REGION_END,
    SHORT_DC_REGION_START, dc_to_gid,
};

use crate::converters::dcal::dcal_to_dclist;

/// Formats a single Global Graph ID (or Unicode codepoint / Dc / Format ID) into a description line.
#[must_use]
pub fn describe_graph_id(id: u128, options: DescriptionOptions) -> String {
    let mut out = String::new();
    append_graph_id_description(&mut out, id, options);
    out
}

const CACHED_SHORT_DC_LIMIT: usize = 4096;
const CACHED_ASCII_LIMIT: u32 = 128;

fn cached_short_dc_lines() -> &'static [Option<Box<str>>] {
    static CACHE: std::sync::OnceLock<Box<[Option<Box<str>>]>> =
        std::sync::OnceLock::new();
    CACHE.get_or_init(|| {
        let mut entries = Vec::with_capacity(CACHED_SHORT_DC_LIMIT);
        let mut scratch = String::new();
        for idx in 0..CACHED_SHORT_DC_LIMIT {
            if ctb_formats_dcdata::get_short_dc_defn(idx).is_some()
                && let Ok(short_dc) = u32::try_from(idx)
            {
                let gid = dc_to_gid(u64::from(short_dc));
                scratch.clear();
                write_dc_id_description(&mut scratch, gid, short_dc);
                scratch.push('\n');
                entries.push(Some(scratch.as_str().into()));
            } else {
                entries.push(None);
            }
        }
        entries.into_boxed_slice()
    })
}

fn cached_default_ascii_lines() -> &'static [Box<str>] {
    static CACHE: std::sync::OnceLock<Box<[Box<str>]>> =
        std::sync::OnceLock::new();
    CACHE.get_or_init(|| {
        let opts = DescriptionOptions::default();
        let mut entries = Vec::with_capacity(128);
        for cp in 0..CACHED_ASCII_LIMIT {
            let mut line = describe_codepoint_with_options(cp, opts);
            line.push('\n');
            entries.push(line.into_boxed_str());
        }
        entries.into_boxed_slice()
    })
}

/// Appends the formatted description (without trailing newline) for `id` into
/// `out`.
pub fn append_graph_id_description(
    out: &mut String,
    id: u128,
    options: DescriptionOptions,
) {
    use std::fmt::Write as _;

    if id <= 0x10_FFFF
        && let Ok(cp) = u32::try_from(id)
    {
        if options == DescriptionOptions::default()
            && let Ok(idx) = usize::try_from(cp)
            && let Some(line) = cached_default_ascii_lines().get(idx)
        {
            out.push_str(line.trim_end_matches('\n'));
            return;
        }
        out.push_str(&describe_codepoint_with_options(cp, options));
        return;
    }

    if (SHORT_DC_REGION_START..=SHORT_DC_REGION_END).contains(&id) {
        let diff = id.saturating_sub(SHORT_DC_REGION_START);
        if let Ok(short_dc) = u32::try_from(diff) {
            if let Ok(idx) = usize::try_from(short_dc)
                && let Some(Some(line)) = cached_short_dc_lines().get(idx)
            {
                out.push_str(line.trim_end_matches('\n'));
                return;
            }
            write_dc_id_description(out, id, short_dc);
            return;
        }
    }

    if (FORMAT_REGION_START..=FORMAT_REGION_END).contains(&id) {
        let diff = id.saturating_sub(FORMAT_REGION_START);
        if let Ok(short_fmt) = usize::try_from(diff) {
            write_format_id_description(out, id, short_fmt);
            return;
        }
    }

    let _ = write!(out, "{id} : <reserved> (Global Graph Block)");
}

/// Writes the formatted description line (including trailing `'\n'`) for `id`
/// directly to `writer`, reusing `scratch` to avoid per-token allocations.
pub fn write_graph_id_description_line<W: std::io::Write>(
    writer: &mut W,
    scratch: &mut String,
    id: u128,
    options: DescriptionOptions,
) -> std::io::Result<()> {
    if options == DescriptionOptions::default()
        && let Ok(idx) = usize::try_from(id)
        && let Some(line) = cached_default_ascii_lines().get(idx)
    {
        return writer.write_all(line.as_bytes());
    }
    if (SHORT_DC_REGION_START..=SHORT_DC_REGION_END).contains(&id) {
        let diff = id.saturating_sub(SHORT_DC_REGION_START);
        if let Ok(idx) = usize::try_from(diff)
            && let Some(Some(line)) = cached_short_dc_lines().get(idx)
        {
            return writer.write_all(line.as_bytes());
        }
    }
    scratch.clear();
    append_graph_id_description(scratch, id, options);
    scratch.push('\n');
    writer.write_all(scratch.as_bytes())
}

fn write_dc_id_description(out: &mut String, gid: u128, short_dc: u32) {
    use std::fmt::Write as _;

    let defn = ctb_formats_dcdata::get_dc_defn(gid);
    let Some(d) = defn else {
        let _ = write!(out, "{gid} : <unknown Dc {short_dc}>");
        return;
    };

    if d.name.starts_with('<') {
        let _ = write!(out, "{gid} : {}", d.name);
    } else {
        let _ = write!(out, "{gid} : <Dc> {}", d.name);
    }

    let mut abbreviation: Option<&str> = None;
    for alias in &d.aliases {
        let trimmed = alias.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            abbreviation = Some(trimmed);
        }
    }
    if let Some(abbr) = abbreviation {
        out.push(' ');
        out.push_str(abbr);
    }

    let mut wrote_any_annotation = false;
    let push_sep = |buf: &mut String, wrote: &mut bool| {
        if *wrote {
            buf.push_str("; ");
        } else {
            buf.push_str(" {");
            *wrote = true;
        }
    };

    if let Some(syntax) = &d.syntax {
        push_sep(out, &mut wrote_any_annotation);
        let _ = write!(out, "syntax: `{}`", syntax.raw);
    }
    for alias in &d.aliases {
        let trimmed = alias.trim();
        if !(trimmed.starts_with('[') && trimmed.ends_with(']')) {
            push_sep(out, &mut wrote_any_annotation);
            out.push_str(trimmed);
        }
    }
    for xref in &d.cross_references {
        push_sep(out, &mut wrote_any_annotation);
        out.push_str(xref);
    }
    for decomp in &d.decompositions {
        push_sep(out, &mut wrote_any_annotation);
        out.push_str(decomp);
    }
    if wrote_any_annotation {
        out.push('}');
    }
}

/// Formats detailed character metadata for a short Document Character (Dc) ID.
pub fn describe_dc(short_dc: u32) -> Result<String> {
    let short_usize =
        usize::try_from(short_dc).context("Dc ID exceeds usize range")?;
    let defn = ctb_formats_dcdata::get_short_dc_defn(short_usize)
        .ok_or_else(|| anyhow!("Unknown Dc ID: {short_dc}"))?;

    let gid = dc_to_gid(u64::from(short_dc));

    let mut lines = Vec::new();
    lines.push(format!("{gid}"));
    lines.push(defn.name.clone());
    lines.push(String::new());

    if !defn.script.is_empty() {
        lines.push(format!("Category: {}", defn.script));
    }
    let bidi = defn.bidi_class.as_str();
    if !bidi.is_empty() {
        lines.push(format!("Bidirectional class: {bidi}"));
    }
    lines.push(format!("Combining class: {}", defn.combining_class));

    let cat_str = defn.general_category.as_str();
    if !cat_str.is_empty() {
        let desc = match cat_str {
            "!Cx" => "Control: Dc special".to_string(),
            other => ctb_formats_utilities::describe_general_category(other),
        };
        let type_desc = if desc == cat_str {
            cat_str.to_string()
        } else {
            format!("{cat_str} ({desc})")
        };
        lines.push(format!("Type: {type_desc}"));
    }

    if let Some(casing) = defn.casing_partner {
        lines.push(format!("Casing: {casing}"));
    }

    if let Some(syntax) = &defn.syntax {
        lines.push(format!("Syntax: {}", syntax.raw));
    }
    if !defn.aliases.is_empty() {
        lines.push(format!("Aliases: {}", defn.aliases.join(", ")));
    }
    if !defn.cross_references.is_empty() {
        lines.push(format!(
            "Cross-references: {}",
            defn.cross_references.join(", ")
        ));
    }
    if !defn.decompositions.is_empty() {
        lines
            .push(format!("Decomposition: {}", defn.decompositions.join(", ")));
    }
    if !defn.description.is_empty() {
        lines.push(format!("Description: {}", defn.description));
    }

    Ok(lines.join("\n"))
}

fn write_format_id_description(out: &mut String, gid: u128, short_fmt: usize) {
    use std::fmt::Write as _;

    if let Some(info) = ctb_formats_utilities::get_format_info(short_fmt) {
        let _ = write!(out, "{gid} : {}", info.label);
        if !info.category.is_empty() {
            let _ = write!(out, " [{}]", info.category);
        }
        if !info.extensions.is_empty() {
            let _ = write!(out, " {{{}}}", info.extensions);
        }
    } else {
        let _ = write!(out, "{gid} : Format {short_fmt}");
    }
}

/// Describes each character / Dc ID in a `DcList` line by line with given options.
#[must_use]
pub fn describe_dclist(dclist: &[u128], options: DescriptionOptions) -> String {
    let mut out = String::new();
    for &id in dclist {
        append_graph_id_description(&mut out, id, options);
        out.push('\n');
    }
    out
}

/// Parses a Dcal input string and describes each character / Dc ID.
pub fn describe_dcal(
    input: &str,
    options: DescriptionOptions,
) -> Result<String> {
    let conv = dcal_to_dclist(input.as_bytes())?;
    conv.log.auto_log();
    Ok(describe_dclist(&conv.result, options))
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

    #[crate::ctb_test]
    fn test_describe_graph_id_unicode() {
        let desc = describe_graph_id(0x41, DescriptionOptions::default());
        assert_eq!(desc, "U+0041 : LATIN CAPITAL LETTER A");

        let desc_excl = describe_graph_id(0x21, DescriptionOptions::default());
        assert!(desc_excl.starts_with("U+0021 : EXCLAMATION MARK"));
        assert!(desc_excl.contains("factorial") || desc_excl.contains("bang"));
    }

    #[crate::ctb_test]
    fn test_describe_graph_id_dc() {
        let desc_296 =
            describe_graph_id(1114408, DescriptionOptions::default());
        assert!(desc_296.starts_with("1114408 : <Dc> Next number is a Dc-equivalent reference to a local node/document"));
        assert!(
            desc_296.contains("{syntax: `:~ [number]`}")
                || desc_296.contains("syntax: `:~ [number]`")
        );

        let desc_21 = describe_graph_id(1114133, DescriptionOptions::default());
        assert!(desc_21.starts_with("1114133 : <Dc> Number sign"));
        assert!(desc_21.contains("octothorpe") || desc_21.contains("hash"));
    }

    #[crate::ctb_test]
    fn test_describe_graph_id_format() {
        let desc_fmt =
            describe_graph_id(2228304, DescriptionOptions::default());
        assert!(desc_fmt.starts_with("2228304 : String"));
        assert!(desc_fmt.contains("[semantic]"));
    }

    #[crate::ctb_test]
    fn test_describe_dcal() {
        let text = "65 1114408 2228304";
        let out = describe_dcal(text, DescriptionOptions::default()).unwrap();
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0], "U+0041 : LATIN CAPITAL LETTER A");
        assert!(lines[1].starts_with(
            "1114408 : <Dc> Next number is a Dc-equivalent reference"
        ));
        assert!(lines[2].starts_with("2228304 : String"));
    }

    #[crate::ctb_test]
    fn test_describe_dc_296() -> Result<()> {
        let desc = describe_dc(296)?;
        assert_eq!(
            desc,
            "1114408\nNext number is a Dc-equivalent reference to a local node/document\n\nCategory: .Miscellaneous\nBidirectional class: BN\nCombining class: 0\nType: !Cx (Control: Dc special)\nSyntax: :~ [number]"
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_describe_dcmstring_with_character_token_dc203() -> Result<()> {
        let (doc, _) = crate::converters::dcal::dcsh_to_dcmstring_with_options(
            b"298 605 203 299",
            false,
        )?;
        let mut lines = Vec::new();
        for chunk in doc.chunks() {
            if let Some(txt) = chunk.as_text() {
                for ch in txt.chars() {
                    lines.push(describe_graph_id(
                        ch.0,
                        DescriptionOptions::default(),
                    ));
                }
            }
        }
        assert_eq!(lines.len(), 4);
        assert!(
            lines[2]
                .starts_with("1114315 : <Dc> Begin encapsulated binary data")
        );
        Ok(())
    }
}
