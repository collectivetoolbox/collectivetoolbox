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

//! Parser for `.tbd` (Text-Based Dynamic Library Stub) and `.dylib` exports.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::collections::HashSet;
use std::path::Path;

use object::endian::LittleEndian;
use object::macho;
use object::read::macho::{MachHeader, MachOFile32, MachOFile64};

/// Exported symbol metadata for a dynamic library or framework stub.
#[derive(Debug, Clone)]
pub struct DylibStub {
    /// Runtime `LC_LOAD_DYLIB` install name (e.g. `/usr/lib/libSystem.B.dylib`).
    pub install_name: String,
    /// Packed `X.Y.Z` Mach-O `current_version` (`(X << 16) | (Y << 8) | Z`).
    pub current_version: u32,
    /// Packed `X.Y.Z` Mach-O `compatibility_version`.
    pub compatibility_version: u32,
    /// Whether this dylib was requested as weak (`LC_LOAD_WEAK_DYLIB`).
    pub weak: bool,
    /// Exported Mach-O symbol names (including leading `_`).
    pub symbols: HashSet<Vec<u8>>,
}

impl DylibStub {
    /// Parses either a TAPI `.tbd` stub file or a Mach-O `.dylib` binary.
    ///
    /// # Errors
    /// Returns an error if the file is neither a valid `.tbd` stub nor a
    /// readable Mach-O dynamic library.
    pub fn parse_bytes(
        data: &[u8],
        source_path: &Path,
        weak: bool,
    ) -> Result<Self> {
        if data.starts_with(b"--- !tapi-tbd") {
            let text = std::str::from_utf8(data).with_context(|| {
                format!("non-UTF-8 .tbd file '{}'", source_path.display())
            })?;
            return parse_tbd_text(text, source_path, weak);
        }
        if let Ok(file32) = MachOFile32::<LittleEndian>::parse(data) {
            return parse_macho_dylib(&file32, source_path, weak);
        }
        if let Ok(file64) = MachOFile64::<LittleEndian>::parse(data) {
            return parse_macho_dylib(&file64, source_path, weak);
        }
        bail!(
            "unsupported dynamic library stub format in '{}'",
            source_path.display()
        )
    }
}

fn parse_tbd_text(
    text: &str,
    source_path: &Path,
    weak: bool,
) -> Result<DylibStub> {
    let mut install_name: Option<String> = None;
    let mut current_version: u32 = pack_macho_version(1, 0, 0);
    let mut compatibility_version: u32 = pack_macho_version(1, 0, 0);
    let mut symbols = HashSet::new();
    let mut in_list_field: Option<&str> = None;

    for raw_line in text.lines() {
        let line = raw_line.split('#').next().unwrap_or("").trim();
        if line.is_empty() || line == "--- !tapi-tbd" || line == "..." {
            continue;
        }

        if let Some(field_kind) = in_list_field {
            if let Some(before_close) = line.split(']').next() {
                if field_kind == "symbols" || field_kind == "weak-symbols" {
                    collect_quoted_or_bare_tokens(before_close, &mut symbols);
                }
                if line.contains(']') {
                    in_list_field = None;
                }
            }
            continue;
        }

        if let Some(rest) = line.strip_prefix("install-name:") {
            install_name = Some(unquote_yaml_scalar(rest.trim()));
        } else if let Some(rest) = line.strip_prefix("current-version:") {
            current_version =
                parse_version_string(&unquote_yaml_scalar(rest.trim()))?;
        } else if let Some(rest) = line.strip_prefix("compatibility-version:") {
            compatibility_version =
                parse_version_string(&unquote_yaml_scalar(rest.trim()))?;
        } else if let Some((key, rest)) = split_list_field(line) {
            if key == "symbols" || key == "weak-symbols" {
                if let Some(open_pos) = rest.find('[') {
                    let after_open =
                        rest.get(open_pos.saturating_add(1)..).unwrap_or("");
                    if let Some(close_pos) = after_open.find(']') {
                        let inside = after_open.get(..close_pos).unwrap_or("");
                        collect_quoted_or_bare_tokens(inside, &mut symbols);
                    } else {
                        collect_quoted_or_bare_tokens(after_open, &mut symbols);
                        in_list_field = Some(key);
                    }
                }
            }
        }
    }

    let install_name = install_name.with_context(|| {
        format!("missing install-name in .tbd '{}'", source_path.display())
    })?;

    Ok(DylibStub {
        install_name,
        current_version,
        compatibility_version,
        weak,
        symbols,
    })
}

fn split_list_field<'a>(line: &'a str) -> Option<(&'static str, &'a str)> {
    let trimmed = line.trim_start_matches('-').trim_start();
    for key in ["symbols", "weak-symbols", "objc-classes", "objc-ivars"] {
        if let Some(after) = trimmed.strip_prefix(key) {
            if let Some(colon_rest) = after.trim_start().strip_prefix(':') {
                return Some((key, colon_rest.trim()));
            }
        }
    }
    None
}

fn collect_quoted_or_bare_tokens(segment: &str, out: &mut HashSet<Vec<u8>>) {
    for raw_part in segment.split(',') {
        let cleaned = unquote_yaml_scalar(raw_part.trim());
        if !cleaned.is_empty() {
            out.insert(cleaned.into_bytes());
        }
    }
}

fn unquote_yaml_scalar(val: &str) -> String {
    if val.len() >= 2
        && ((val.starts_with('\'') && val.ends_with('\''))
            || (val.starts_with('"') && val.ends_with('"')))
    {
        let end = val.len().saturating_sub(1);
        return val.get(1..end).unwrap_or("").to_owned();
    }
    val.to_owned()
}

/// Packs `(major, minor, patch)` into Mach-O's 32-bit `X.Y.Z` version integer.
#[must_use]
pub const fn pack_macho_version(major: u16, minor: u8, patch: u8) -> u32 {
    let [hi, lo] = major.to_be_bytes();
    u32::from_be_bytes([hi, lo, minor, patch])
}

/// Parses `"X"`, `"X.Y"`, or `"X.Y.Z"` into Mach-O's 32-bit version integer.
///
/// # Errors
/// Returns an error if the version components are non-numeric or out of range.
pub fn parse_version_string(text: &str) -> Result<u32> {
    let mut parts = text.trim().split('.');
    let major_str = parts.next().unwrap_or("1");
    let minor_str = parts.next().unwrap_or("0");
    let patch_str = parts.next().unwrap_or("0");
    let major: u16 = major_str
        .parse()
        .with_context(|| format!("invalid major version in '{text}'"))?;
    let minor: u8 = minor_str
        .parse()
        .with_context(|| format!("invalid minor version in '{text}'"))?;
    let patch: u8 = patch_str
        .parse()
        .with_context(|| format!("invalid patch version in '{text}'"))?;
    Ok(pack_macho_version(major, minor, patch))
}

fn parse_macho_dylib<'data, Mach>(
    file: &object::read::macho::MachOFile<'data, Mach>,
    source_path: &Path,
    weak: bool,
) -> Result<DylibStub>
where
    Mach: MachHeader<Endian = LittleEndian>,
{
    use object::read::macho::Nlist;

    let endian = file.endian();
    let mut install_name: Option<String> = None;
    let mut current_version = pack_macho_version(1, 0, 0);
    let mut compatibility_version = pack_macho_version(1, 0, 0);

    let mut cmds = file
        .macho_load_commands()
        .context("failed to read dylib load commands")?;
    while let Some(cmd) = cmds.next().context("malformed dylib load command")? {
        if cmd.cmd() == macho::LC_ID_DYLIB {
            let dylib_cmd: &macho::DylibCommand<LittleEndian> =
                cmd.data().context("invalid LC_ID_DYLIB")?;
            let name_bytes = cmd
                .string(endian, dylib_cmd.dylib.name)
                .context("invalid LC_ID_DYLIB install_name")?;
            install_name = Some(
                std::str::from_utf8(name_bytes)
                    .context("non-UTF-8 LC_ID_DYLIB install_name")?
                    .to_owned(),
            );
            current_version = dylib_cmd.dylib.current_version.get(endian).0;
            compatibility_version =
                dylib_cmd.dylib.compatibility_version.get(endian).0;
        }
    }

    let symtab = file.macho_symbol_table();
    let mut symbols = HashSet::new();
    for nlist in symtab.symbols() {
        if nlist.is_definition()
            && nlist.n_type().is_ext()
            && !nlist.n_type().is_pext()
        {
            let name = symtab
                .symbol_name(endian, nlist)
                .context("invalid symbol name in dylib")?;
            if !name.is_empty() {
                symbols.insert(name.to_vec());
            }
        }
    }

    let install_name = install_name.with_context(|| {
        format!("missing LC_ID_DYLIB in '{}'", source_path.display())
    })?;

    Ok(DylibStub {
        install_name,
        current_version,
        compatibility_version,
        weak,
        symbols,
    })
}
