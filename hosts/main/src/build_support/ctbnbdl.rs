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

//! `.ctbnodes` (`CtbNodes`, `f639`) and `.ctbnbdl` (`CtbNodeBundle`, `f640`)
//! graph parsing and binary compilation.

#[path = "ctbnbdl/journal.rs"]
pub mod journal;
pub use journal::*;

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::path::{Path, PathBuf};

use crate::dctf::{decode_dctf_buf, decode_utf_8e_128_buf, encode_dctf_buf};
use crate::global_graph_layout::{SYSTEM_REGION_END, SYSTEM_REGION_START};
use crate::shorthand::DcShorthand;

#[path = "ctbnbdl/bundle_codec.rs"]
mod bundle_codec;
pub use bundle_codec::*;
#[path = "ctbnbdl/bundle_decoder.rs"]
mod bundle_decoder;
pub use bundle_decoder::*;
#[path = "ctbnbdl/bundle_compiler.rs"]
mod bundle_compiler;
pub use bundle_compiler::*;
#[path = "ctbnbdl/node_checksums.rs"]
mod node_checksums;
pub use node_checksums::*;

/// Maximum number of node declarations stored in a single `.ctbnodes` chunk file.
pub const MAX_NODES_PER_CHUNK: usize = 100;

/// Maximum number of `.ctbnodes` files stored directly in the top-level graph directory
/// before sharding into 1000-file prefix subdirectories.
pub const ROOT_CHUNKS_BEFORE_SUBFOLDER: usize = 999;

/// Number of `.ctbnodes` files grouped into each prefix subdirectory starting at the 1000th file.
pub const CHUNKS_PER_SUBFOLDER: usize = 1000;

/// Relative repository path to the tracked unsplit `.ctbnbdl` bundle directory.
pub const GRAPH_BUNDLES_REL_PATH: &str = "assets/data/graph-bundles";

/// Relative repository path to the git-tracked append-only per-node chained section SHA-256 lists.
pub const GRAPH_CHECKSUMS_REL_PATH: &str = "assets/data/graph-checksums";

/// Subdirectory under `assets/data/graph-bundles/` holding gitignored live (active) `.ctbnbdl` bundles.
pub const GRAPH_BUNDLES_SPLIT_LIVE_SUBDIR: &str = "split/live";

/// Subdirectory under `assets/data/graph-bundles/` holding gitignored historical (inactive) `.ctbnbdl` bundles.
pub const GRAPH_BUNDLES_SPLIT_HISTORY_SUBDIR: &str = "split/history";

/// Maximum number of node definitions grouped into a single `.ctbnbdl` binary bundle file.
pub const MAX_NODES_PER_BUNDLE: usize = 1_000_000;

/// Maximum size in bytes of a single `.ctbnbdl` binary bundle file (50 MB).
pub const MAX_BYTES_PER_BUNDLE: usize = 50_000_000;

/// Leading 8-byte magic header for `.ctbnbdl` (`CtbNodeBundle4`) files.
pub const CTBNBDL_MAGIC: [u8; 8] = *b"CTBNBDL\x04";

/// Legacy 8-byte magic header for v3 `.ctbnbdl` (`CtbNodeBundle3`, `f922`) files.
pub const CTBNBDL_MAGIC_V3: [u8; 8] = *b"CTBNBDL\x03";

/// Legacy 8-byte magic header for v2 `.ctbnbdl` (`CtbNodeBundle2`, `f645`) files.
pub const CTBNBDL_MAGIC_V2: [u8; 8] = *b"CTBNBDL\x02";

/// Legacy 8-byte magic header for v1 `.ctbnbdl` (`CtbNodeBundle1`, `f644`) files.
pub const CTBNBDL_MAGIC_V1: [u8; 8] = *b"CTBNBDL\x01";

/// First System-block node ID encoded in `CtbNodeBundle4` (`CTBNBDL\x04` + `DcMixed3`)
/// immediately following the frozen `CtbNodeBundle3` fragment ending at `l8590065142`.
pub const CTBNBDL_V4_START_NODE_ID: u128 = 8_590_065_143;

/// Canonical genesis `Dc 545` SHA-256 digest of System graph node `l8589934592`
/// encoded under `CtbNodeBundle3` (`b0677fb023184029af3437104765d1fc0675ee73d46c8c8ec4046689bbd4206d`).
pub const CTBNBDL_SYSTEM_GENESIS_V3_SHA256: [u8; 32] = [
    0xb0, 0x67, 0x7f, 0xb0, 0x23, 0x18, 0x40, 0x29, 0xaf, 0x34, 0x37, 0x10,
    0x47, 0x65, 0xd1, 0xfc, 0x06, 0x75, 0xee, 0x73, 0xd4, 0x6c, 0x8c, 0x8e,
    0xc4, 0x04, 0x66, 0x89, 0xbb, 0xd4, 0x20, 0x6d,
];

/// Binary framing revision of a `.ctbnbdl` bundle file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BundleFormatVersion {
    /// Legacy `CtbNodeBundle1` (`CTBNBDL\x01` + `DcMixed1` / `DcUtf`, tags `0..=4`).
    V1,
    /// Legacy `CtbNodeBundle2` (`CTBNBDL\x02` + `DcMixed2` / `DcTF`, tags `0..=4`).
    V2,
    /// Legacy `CtbNodeBundle3` (`CTBNBDL\x03` + `DcMixed2` / `DcTF`, tags `0..=4`).
    V3,
    /// Current `CtbNodeBundle4` (`CTBNBDL\x04` + `DcMixed3` / `DcTF`, tags `0x80..=0x84`).
    V4,
}

impl BundleFormatVersion {
    /// Returns `true` for versions encoded with `DcTF` (`V2`, `V3`, `V4`).
    #[must_use]
    pub const fn is_dctf(self) -> bool {
        !matches!(self, Self::V1)
    }

    /// Returns `true` for `CtbNodeBundle4` (`DcMixed3` continuation-byte frame tags).
    #[must_use]
    pub const fn is_v4(self) -> bool {
        matches!(self, Self::V4)
    }
}

/// Pure-ASCII Markdown bootstrap instruction text placed immediately after `DCMM_HEADER`
/// (bracketed by `\n`) on the first unsplit global graph bundle fragment and on the first
/// live split system graph bundle fragment.
pub const CTBNBDL_BOOTSTRAP_MARKDOWN: &str =
    include_str!("../../../../assets/data/bootstrapping-dc.md");

/// Short pure-ASCII pointer notice placed immediately after `DCMM_HEADER` (bracketed by `\n`)
/// on `.ctbnbdl` v3/v4 bundle files that do not carry the full bootstrap Markdown + `mini/`
/// preamble (subsequent unsplit global graph fragments, subsequent live split system graph
/// fragments, and all split history bundles).
pub const CTBNBDL_SUBSEQUENT_PREAMBLE: &str = "\
This file is a Collective Toolbox graph bundle. Instructions for
using it can be found in the numerically lowest file: look for
`85899_34592.ctbnbdl`.";

/// Leading line of the post-newline SHA-256 footer placed at the end of every `.ctbnbdl`
/// v3/v4 ASCII preamble immediately before the 64-character lowercase hex digest line.
pub const CTBNBDL_BODY_SHA256_FOOTER_PREFIX: &str =
    "The SHA-256 of this file should be as follows:\n";

/// Final line of the `.ctbnbdl` v3/v4 ASCII preamble placed immediately after the 64-character
/// lowercase hex digest line. Its trailing `\n` is "the following newline", after which the
/// hashed binary/DcTF payload (optional `Dc 641` watermark + `Dc 543` sections) begins.
pub const CTBNBDL_BODY_SHA256_FOOTER_SUFFIX: &str =
    "\n(computed over all bytes subsequent to the following newline).\n";

/// Portable pure-ASCII C reference implementation (`mini/`, including licenses) appended
/// after `CTBNBDL_BOOTSTRAP_MARKDOWN` on the first unsplit global graph bundle fragment
/// and on the first live split system graph bundle fragment.
/// Keep this list in sync when files are added to or removed from `mini/`.
pub const CTBNBDL_BOOTSTRAP_MINI_FILES: &[(&str, &str)] = &[
    ("README.md", include_str!("../../../mini/README.md")),
    ("build.sh", include_str!("../../../mini/build.sh")),
    ("dctf.h", include_str!("../../../mini/dctf.h")),
    ("dctf.c", include_str!("../../../mini/dctf.c")),
    ("graph.h", include_str!("../../../mini/graph.h")),
    ("graph.c", include_str!("../../../mini/graph.c")),
    ("wasm_asm.h", include_str!("../../../mini/wasm_asm.h")),
    ("wasm_asm.c", include_str!("../../../mini/wasm_asm.c")),
    ("host.h", include_str!("../../../mini/host.h")),
    ("host.c", include_str!("../../../mini/host.c")),
    ("main.c", include_str!("../../../mini/main.c")),
    ("wasmrt.h", include_str!("../../../mini/wasmrt.h")),
    ("LICENSE.wasmrt", include_str!("../../../mini/LICENSE.wasmrt")),
    ("LICENSE.md", include_str!("../../../mini/LICENSE.md")),
];

/// Standard 21-byte `DcMixed3` header (`DcMM\0` + UUID `d7e4f83d-ff7d-4041-82ce-1a1ab22af3ba`).
pub const DCMM_HEADER: [u8; 21] = [
    b'D', b'c', b'M', b'M', 0, 0xd7, 0xe4, 0xf8, 0x3d, 0xff, 0x7d, 0x40, 0x41,
    0x82, 0xce, 0x1a, 0x1a, 0xb2, 0x2a, 0xf3, 0xba,
];

/// Legacy 21-byte `DcMixed2` (`f643`) header (`DcMM\0` + UUID `b0327a84-b745-492c-b39d-77c2827e3a6f`).
pub const DCMM_HEADER_V2: [u8; 21] = [
    b'D', b'c', b'M', b'M', 0, 0xb0, 0x32, 0x7a, 0x84, 0xb7, 0x45, 0x49, 0x2c,
    0xb3, 0x9d, 0x77, 0xc2, 0x82, 0x7e, 0x3a, 0x6f,
];

/// Legacy 21-byte `DcMixed1` (`f642`) header (`DcMM\0` + UUID `d5ab819e-9b8e-4d61-adbc-933e8851e79a`).
pub const DCMM_HEADER_V1: [u8; 21] = [
    b'D', b'c', b'M', b'M', 0, 0xd5, 0xab, 0x81, 0x9e, 0x9b, 0x8e, 0x4d, 0x61,
    0xad, 0xbc, 0x93, 0x3e, 0x88, 0x51, 0xe7, 0x9a,
];

const DC_203_DCTF_BYTES: [u8; 4] = [0xF4, 0x90, 0x83, 0x8B];
const DC_203_UTF8E128_BYTES: [u8; 5] = [0xF8, 0x88, 0xA0, 0x83, 0x8B];
const DCMM_TYPE_BINARY: u8 = 0;
const DCMM_TYPE_LEGACY_TEXT: u8 = 1;
const DCMM_TYPE_BINARY_METADATA: u8 = 2;
const DCMM_TYPE_BINARY_SHA256: u8 = 3;
const DCMM_TYPE_LEGACY_SHA256: u8 = 4;
const DCMM_V3_TYPE_BINARY: u8 = 0x80;
const DCMM_V3_TYPE_LEGACY_TEXT: u8 = 0x81;
const DCMM_V3_TYPE_BINARY_METADATA: u8 = 0x82;
const DCMM_V3_TYPE_BINARY_SHA256: u8 = 0x83;
const DCMM_V3_TYPE_LEGACY_SHA256: u8 = 0x84;
const BASE64_DIGIT_START: u32 = 127;
const BASE64_DIGIT_END: u32 = 190;
const BASE64_PADDING_DC: u32 = 195;

/// `Dc 641` (`Global graph system block most recent node ID at time of document creation`).
pub const DC_SYSTEM_BLOCK_MOST_RECENT_NODE_ID: DcShorthand =
    DcShorthand::Short(641);

/// Structured comment prefix recording a node's creation timestamp in signed nanoseconds
/// since the Unix epoch inside `.ctbnodes` lines (`# @created_ns:<i128> ...`).
pub const CREATED_NS_COMMENT_PREFIX: &str = "@created_ns:";

/// Framing and relationship Document Characters used when encoding, decoding, and partitioning
/// `.ctbnbdl` node definitions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CtbnbdlFramingDcs {
    /// `BeginGraphNodeDefinition` (`Dc 617`).
    pub begin_node: DcShorthand,
    /// `EndGraphNodeDefinition` (`Dc 618`).
    pub end_node: DcShorthand,
    /// `BeginChecksummedSection` (`Dc 543`).
    pub begin_checksummed_section: DcShorthand,
    /// `EndChecksummedSection` (`Dc 544`).
    pub end_checksummed_section: DcShorthand,
    /// `SectionDigest` (`Dc 545`).
    pub section_digest: DcShorthand,
    /// `PreviousSectionDigest` (`Dc 1964`), or `None` on historical prefixes prior to its introduction.
    pub previous_section_digest: Option<DcShorthand>,
    /// `BeginTimeMoment` (`Dc 390`).
    pub begin_time_moment: DcShorthand,
    /// `EndTimeMoment` (`Dc 391`).
    pub end_time_moment: DcShorthand,
    /// `SectionTimestampNodeCreationTime` (`Dc 1941`), or `None` on historical prefixes prior to its introduction.
    pub section_node_creation_time: Option<DcShorthand>,
    /// `NsSinceEpoch` (`FormatId::NsSinceEpoch`, `f487`).
    pub ns_since_epoch_format: DcShorthand,
    /// `Sha256` (`FormatId::Sha256`, `f245`).
    pub sha256_format: DcShorthand,
    /// `Escape` (`Dc 255`, `Ignore following Dc`).
    pub escape: DcShorthand,
    /// `EvaluateValueAsAtom` (`Dc 616`).
    pub evaluate_as_atom: DcShorthand,
    /// `HasA` (`Dc 584`).
    pub has_a: DcShorthand,
    /// `HasValue` (`Dc 610`).
    pub has_value: DcShorthand,
    /// `Preferred` (`Dc 570`).
    pub preferred: DcShorthand,
    /// `Supersedes` (`Dc 591`).
    pub supersedes: DcShorthand,
    /// `Retracts` (`Dc 592`).
    pub retracts: DcShorthand,
    /// `EnclosingDocument` (`Dc 615`).
    pub enclosing_document: DcShorthand,
    /// `IsInstanceOf` (`Dc 586`).
    pub is_instance_of: DcShorthand,
    /// `IsSubtypeOf` (`Dc 587`).
    pub is_subtype_of: DcShorthand,
    /// `IsBasedOn` (`Dc 588`).
    pub is_based_on: DcShorthand,
    /// `IsDeprecated` (`Dc 589`).
    pub is_deprecated: DcShorthand,
    /// `IsClosingDelimiterFor` (`Dc 590`).
    pub is_closing_delimiter_for: DcShorthand,
    /// `IsAssociatedWith` (`Dc 598`).
    pub is_associated_with: DcShorthand,
    /// `IsDeterministic` (`Dc 2736`), if present in the active graph snapshot.
    pub is_deterministic: Option<DcShorthand>,
    /// `IsMemberOf` (`Dc 2737`), if present in the active graph snapshot.
    pub is_member_of: Option<DcShorthand>,
    /// `IsLicenseTextOf` (`Dc 2738`), if present in the active graph snapshot.
    pub is_license_text_of: Option<DcShorthand>,
    /// `IsLicensedUnder` (`Dc 2739`), if present in the active graph snapshot.
    pub is_licensed_under: Option<DcShorthand>,
}

/// Sanitizes a `.ctbnodes` comment string by escaping carriage returns and newlines.
#[must_use]
pub fn sanitize_comment(raw: &str) -> String {
    raw.replace('\r', "\\r").replace('\n', "\\n")
}

/// Returns the current system wall-clock timestamp in signed nanoseconds since the Unix epoch.
#[must_use]
pub fn current_unix_timestamp_ns() -> i128 {
    match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(dur) => i128::try_from(dur.as_nanos()).unwrap_or(i128::MAX),
        Err(err) => {
            let before =
                i128::try_from(err.duration().as_nanos()).unwrap_or(i128::MAX);
            // Reason for fallback: saturating to i128::MIN if pre-epoch duration exceeds i128::MAX avoids overflow.
            before.checked_neg().unwrap_or(i128::MIN)
        }
    }
}

/// Single node entry in the System-block `.ctbnodes` graph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphNode {
    /// Global node ID in `SYSTEM_REGION_START..=SYSTEM_REGION_END`.
    pub id: u128,
    /// Ordered token sequence defining this node.
    pub tokens: Vec<DcShorthand>,
    /// Human-readable comment rendered after `# `.
    pub comment: String,
    /// Optional creation timestamp in signed nanoseconds since the Unix epoch,
    /// persisted in `.ctbnodes` via `# @created_ns:<i128>` and in `.ctbnbdl`
    /// checksummed sections via `SectionTimestampNodeCreationTime`.
    pub created_ns: Option<i128>,
}

impl GraphNode {
    /// Appends this node formatted as a single `.ctbnodes` line
    /// (`l<id>: <tokens> # [@created_ns:<ts>] <comment>`, without trailing `\n`) to `out`.
    pub fn write_formatted_line(&self, out: &mut String) {
        use std::fmt::Write as _;

        let _ = write!(out, "l{}:", self.id);
        for tok in &self.tokens {
            let _ = write!(out, " {tok}");
        }
        let clean_comment = sanitize_comment(&self.comment);
        match (self.created_ns, clean_comment.is_empty()) {
            (Some(ts), true) => {
                let _ = write!(out, " # {CREATED_NS_COMMENT_PREFIX}{ts}");
            }
            (Some(ts), false) => {
                let _ = write!(
                    out,
                    " # {CREATED_NS_COMMENT_PREFIX}{ts} {clean_comment}"
                );
            }
            (None, false) => {
                let _ = write!(out, " # {clean_comment}");
            }
            (None, true) => {
                if self.tokens.is_empty() {
                    out.push_str(" #");
                }
            }
        }
    }

    /// Formats this node as a single `.ctbnodes` line (`l<id>: <tokens> # [@created_ns:<ts>] <comment>`).
    #[must_use]
    pub fn format_line(&self) -> String {
        let mut out = String::with_capacity(64);
        self.write_formatted_line(&mut out);
        out
    }

    /// Parses a single non-empty `.ctbnodes` line.
    pub fn parse_line(
        line: &str,
        file_label: &str,
        line_no: usize,
    ) -> Result<Self> {
        let trimmed = line.trim();
        ensure!(
            !trimmed.is_empty(),
            "{file_label}:{line_no}: unexpected blank line in .ctbnodes file"
        );
        let (code_part, created_ns, comment) = match trimmed.split_once('#') {
            Some((before, after)) => {
                let raw_after = after.trim();
                if let Some(rest) =
                    raw_after.strip_prefix(CREATED_NS_COMMENT_PREFIX)
                {
                    let (ts_str, rem_comment) =
                        match rest.find(char::is_whitespace) {
                            Some(pos) => {
                                // Reason for fallback: pos comes from rest.find(...) so ..pos and pos.. are valid UTF-8 boundaries.
                                let head = rest.get(..pos).unwrap_or_default();
                                // Reason for fallback: pos comes from rest.find(...) so pos.. is a valid UTF-8 boundary.
                                let tail =
                                    rest.get(pos..).unwrap_or_default().trim();
                                (head, tail)
                            }
                            None => (rest, ""),
                        };
                    let ts = ts_str.parse::<i128>().with_context(|| {
                        format!(
                            "{file_label}:{line_no}: invalid @created_ns timestamp '{ts_str}'"
                        )
                    })?;
                    (before.trim(), Some(ts), rem_comment.to_string())
                } else {
                    (before.trim(), None, raw_after.to_string())
                }
            }
            None => (trimmed, None, String::new()),
        };
        let Some((lhs, rhs)) = code_part.split_once(':') else {
            bail!(
                "{file_label}:{line_no}: missing ':' separator in node declaration '{trimmed}'"
            );
        };
        let lhs_shorthand =
            DcShorthand::parse(lhs.trim()).with_context(|| {
                format!(
                    "{file_label}:{line_no}: invalid node ID shorthand '{lhs}'"
                )
            })?;
        let DcShorthand::Long(id) = lhs_shorthand else {
            bail!(
                "{file_label}:{line_no}: System-block node ID must use 'l<digits>' syntax, found '{lhs}'"
            );
        };
        ensure!(
            (SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&id),
            "{file_label}:{line_no}: node ID l{id} is outside System region ({SYSTEM_REGION_START}..={SYSTEM_REGION_END})"
        );
        let mut tokens = Vec::new();
        for raw_tok in rhs.split_whitespace() {
            let tok = DcShorthand::parse(raw_tok).with_context(|| {
                format!(
                    "{file_label}:{line_no}: invalid token shorthand '{raw_tok}'"
                )
            })?;
            tokens.push(tok);
        }
        let parsed = Self {
            id,
            tokens,
            comment,
            created_ns,
        };
        Ok(parsed)
    }
}

/// Formats a slice of [`GraphNode`] entries into `.ctbnodes` text lines (each terminated by `\n`).
#[must_use]
pub fn format_ctbnodes_lines(nodes: &[GraphNode]) -> String {
    let mut out = String::with_capacity(nodes.len().saturating_mul(64));
    for node in nodes {
        node.write_formatted_line(&mut out);
        out.push('\n');
    }
    out
}

fn format_grouped_id(first_id: u128) -> String {
    let digits = first_id.to_string();
    let len = digits.len();
    let mut grouped = String::with_capacity(
        len.saturating_add(len.checked_div(5).unwrap_or(0)),
    );
    for (idx, ch) in digits.chars().enumerate() {
        let remaining = len.saturating_sub(idx);
        if idx > 0 && remaining.is_multiple_of(5) {
            grouped.push('_');
        }
        grouped.push(ch);
    }
    grouped
}

/// Formats a global node ID into a `.ctbnodes` chunk filename with `_` grouping
/// every 5 digits from the right (e.g., `8589934592` -> `"85899_34592.ctbnodes"`).
#[must_use]
pub fn format_chunk_filename(first_id: u128) -> String {
    format!("{}.ctbnodes", format_grouped_id(first_id))
}

/// Formats a global node ID into a `.ctbnbdl` chunk bundle filename with `_` grouping
/// every 5 digits from the right (e.g., `8589934592` -> `"85899_34592.ctbnbdl"`).
#[must_use]
pub fn format_chunk_bundle_filename(first_id: u128) -> String {
    format!("{}.ctbnbdl", format_grouped_id(first_id))
}

fn parse_grouped_stem_id(stem: &str) -> Option<u128> {
    if stem.is_empty() || stem.starts_with('_') || stem.ends_with('_') {
        return None;
    }
    let mut clean = String::with_capacity(stem.len());
    for ch in stem.chars() {
        if ch.is_ascii_digit() {
            clean.push(ch);
        } else if ch == '_' {
            // separator
        } else {
            return None;
        }
    }
    if clean.is_empty() {
        return None;
    }
    clean.parse::<u128>().ok()
}

/// Parses a `.ctbnodes` chunk filename (e.g., `"85899_34592.ctbnodes"`) into its starting node ID.
#[must_use]
pub fn parse_chunk_filename_start_id(filename: &str) -> Option<u128> {
    let stem = filename.strip_suffix(".ctbnodes")?;
    parse_grouped_stem_id(stem)
}

/// Parses a `.ctbnbdl` chunk filename (e.g., `"85899_34592.ctbnbdl"`) into its starting node ID.
#[must_use]
pub fn parse_chunk_bundle_filename_start_id(filename: &str) -> Option<u128> {
    let stem = filename.strip_suffix(".ctbnbdl")?;
    parse_grouped_stem_id(stem)
}

/// Resolves the `.ctbnbdl` bundle directory associated with `graph_dir`:
/// - `<parent>/graph-bundles` when `graph_dir` ends with `"graph"` (e.g. `assets/data/graph` -> `assets/data/graph-bundles`),
/// - `<graph_dir>/graph-bundles` otherwise.
#[must_use]
pub fn bundles_dir_for_graph_dir(graph_dir: &Path) -> PathBuf {
    if graph_dir.file_name().and_then(|s| s.to_str()) == Some("graph") {
        graph_dir.with_file_name("graph-bundles")
    } else {
        graph_dir.join("graph-bundles")
    }
}

/// Formats a `.ctbnodes` chunk's relative path inside `graph_dir`:
/// - The first 999 `.ctbnodes` files (`chunk_idx` `0..999`, i.e. `85899_34592.ctbnodes` through
///   `85900_34392.ctbnodes`) live directly in `graph_dir`.
/// - Starting at the 1000th `.ctbnodes` file (`chunk_idx == 999`, `85900_34492.ctbnodes`), each
///   block of 1000 `.ctbnodes` files lives in a subdirectory named after the grouped prefix of
///   that block's starting chunk ID (`"85900/85900_34492.ctbnodes"`, ..., `"85901/85901_34492.ctbnodes"`).
#[must_use]
pub fn format_chunk_rel_path(first_id: u128) -> String {
    let filename = format_chunk_filename(first_id);
    let offset = first_id.saturating_sub(SYSTEM_REGION_START);
    // Reason for fallback: MAX_NODES_PER_CHUNK is the compile-time constant 100.
    let per_chunk = u128::try_from(MAX_NODES_PER_CHUNK).unwrap_or(100);
    // Reason for fallback: per_chunk is non-zero (100).
    let chunk_idx = offset.checked_div(per_chunk).unwrap_or(0);
    // Reason for fallback: ROOT_CHUNKS_BEFORE_SUBFOLDER is the compile-time constant 999.
    let root_limit =
        u128::try_from(ROOT_CHUNKS_BEFORE_SUBFOLDER).unwrap_or(999);
    if chunk_idx < root_limit {
        return filename;
    }
    // Reason for fallback: CHUNKS_PER_SUBFOLDER is the compile-time constant 1000.
    let per_sub = u128::try_from(CHUNKS_PER_SUBFOLDER).unwrap_or(1000);
    // Reason for fallback: per_sub is non-zero (1000).
    let bucket_idx = chunk_idx
        .saturating_sub(root_limit)
        .checked_div(per_sub)
        .unwrap_or(0);
    let bucket_start_chunk =
        root_limit.saturating_add(bucket_idx.saturating_mul(per_sub));
    let bucket_first_id = SYSTEM_REGION_START
        .saturating_add(bucket_start_chunk.saturating_mul(per_chunk));
    let bucket_grouped = format_grouped_id(bucket_first_id);
    // Reason for fallback: System-region IDs are >= 10 digits so format_grouped_id always contains '_'.
    let prefix = bucket_grouped
        .rsplit_once('_')
        .map_or(bucket_grouped.as_str(), |(p, _)| p);
    format!("{prefix}/{filename}")
}

/// Parses a `.ctbnodes` relative path (`"85899_34592.ctbnodes"` or `"85900/85900_34492.ctbnodes"`)
/// into its starting node ID, validating any parent directory component.
#[must_use]
pub fn parse_chunk_rel_path_start_id(rel_path: &str) -> Option<u128> {
    match rel_path.split_once('/') {
        None => parse_chunk_filename_start_id(rel_path),
        Some((subdir, fname)) => {
            if fname.contains('/') || parse_grouped_stem_id(subdir).is_none() {
                return None;
            }
            parse_chunk_filename_start_id(fname)
        }
    }
}

/// Returns `path` formatted relative to `graph_dir` using forward-slash separators.
#[must_use]
pub fn chunk_rel_path_from_graph_dir(
    graph_dir: &Path,
    path: &Path,
) -> Option<String> {
    let rel = path.strip_prefix(graph_dir).ok()?;
    let mut parts: Vec<&str> = Vec::new();
    for comp in rel.components() {
        parts.push(comp.as_os_str().to_str()?);
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("/"))
    }
}

/// Returns `true` if `dir_name` is a valid numeric-prefix `.ctbnodes` shard subdirectory name
/// (e.g. `"85900"`, `"85901"`, `"1_00000"`).
#[must_use]
pub fn is_chunk_prefix_subdir_name(dir_name: &str) -> bool {
    parse_grouped_stem_id(dir_name).is_some()
}

/// Returns the sorted list of `.ctbnodes` chunk files in `graph_dir` (including 1000-file
/// numeric-prefix subdirectories).
pub fn list_chunk_files(graph_dir: &Path) -> Result<Vec<PathBuf>> {
    if !graph_dir.exists() {
        return Ok(Vec::new());
    }
    let mut keyed_files: Vec<(u128, PathBuf)> = Vec::new();
    for entry in std::fs::read_dir(graph_dir).with_context(|| {
        format!("Failed to read graph directory {}", graph_dir.display())
    })? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if file_type.is_file() {
            if let Some(start_id) = parse_chunk_filename_start_id(name) {
                if (SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&start_id)
                {
                    keyed_files.push((start_id, path));
                }
            }
        } else if file_type.is_dir() && is_chunk_prefix_subdir_name(name) {
            for sub_entry in std::fs::read_dir(&path).with_context(|| {
                format!(
                    "Failed to read graph shard subdirectory {}",
                    path.display()
                )
            })? {
                let sub_entry = sub_entry?;
                if !sub_entry.file_type()?.is_file() {
                    continue;
                }
                let sub_path = sub_entry.path();
                let Some(sub_name) =
                    sub_path.file_name().and_then(|s| s.to_str())
                else {
                    continue;
                };
                if let Some(start_id) = parse_chunk_filename_start_id(sub_name)
                {
                    if (SYSTEM_REGION_START..=SYSTEM_REGION_END)
                        .contains(&start_id)
                    {
                        keyed_files.push((start_id, sub_path));
                    }
                }
            }
        }
    }
    keyed_files.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    Ok(keyed_files.into_iter().map(|(_, p)| p).collect())
}

/// Loads all `GraphNode` entries from a `.ctbnodes` text string.
pub fn load_graph_nodes_from_str(
    content: &str,
    file_label: &str,
) -> Result<Vec<GraphNode>> {
    let mut nodes = Vec::new();
    for (idx, line) in content.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let line_no = idx.saturating_add(1);
        let node = GraphNode::parse_line(line, file_label, line_no)?;
        nodes.push(node);
    }
    Ok(nodes)
}

/// Loads all `GraphNode` entries from a single `.ctbnodes` file.
pub fn load_graph_nodes_from_file(path: &Path) -> Result<Vec<GraphNode>> {
    // Reason for fallback: paths without a terminal filename component use the generic ".ctbnodes" diagnostic label
    let file_label = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(".ctbnodes");
    let content = std::fs::read_to_string(path).with_context(|| {
        format!("Failed to read .ctbnodes file {}", path.display())
    })?;
    load_graph_nodes_from_str(&content, file_label)
}

fn parallel_indexed_map<T, R, F>(items: &[T], worker_fn: F) -> Vec<R>
where
    T: Sync,
    R: Send,
    F: Fn(usize, &T) -> R + Sync,
{
    if items.len() <= 1 {
        return items
            .iter()
            .enumerate()
            .map(|(idx, item)| worker_fn(idx, item))
            .collect();
    }
    #[cfg(target_pointer_width = "32")]
    let worker_count = 1usize;
    #[cfg(not(target_pointer_width = "32"))]
    // Reason for fallback: defaults to single-threaded execution if OS parallelism query fails.
    let worker_count = std::thread::available_parallelism()
        .map(std::num::NonZeroUsize::get)
        .unwrap_or(1)
        .min(items.len());
    if worker_count <= 1 {
        return items
            .iter()
            .enumerate()
            .map(|(idx, item)| worker_fn(idx, item))
            .collect();
    }

    let next_idx = std::sync::atomic::AtomicUsize::new(0);
    let thread_batches: Vec<Vec<(usize, R)>> = std::thread::scope(|scope| {
        let mut handles = Vec::with_capacity(worker_count);
        for _ in 0..worker_count {
            let next_ref = &next_idx;
            let fn_ref = &worker_fn;
            handles.push(scope.spawn(move || {
                let mut local = Vec::new();
                loop {
                    let idx = next_ref
                        .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(item) = items.get(idx) else {
                        break;
                    };
                    local.push((idx, fn_ref(idx, item)));
                }
                local
            }));
        }
        let mut out = Vec::with_capacity(handles.len());
        for h in handles {
            if let Ok(batch) = h.join() {
                out.push(batch);
            }
        }
        out
    });

    let mut keyed = Vec::with_capacity(items.len());
    for batch in thread_batches {
        keyed.extend(batch);
    }
    keyed.sort_by_key(|(idx, _)| *idx);
    keyed.into_iter().map(|(_, r)| r).collect()
}

fn load_graph_nodes_from_dir_raw(graph_dir: &Path) -> Result<Vec<GraphNode>> {
    let files = list_chunk_files(graph_dir)?;
    let num_files = files.len();
    let chunk_results: Vec<Result<(String, Vec<GraphNode>)>> =
        parallel_indexed_map(&files, |chunk_idx, path| {
            // Reason for fallback: chunk_idx * 100 easily fits in u128 on any 64-bit platform
            let chunk_start_id = SYSTEM_REGION_START.saturating_add(
                u128::try_from(chunk_idx.saturating_mul(MAX_NODES_PER_CHUNK))
                    .unwrap_or(0),
            );
            let expected_rel = format_chunk_rel_path(chunk_start_id);
            // Reason for fallback: paths outside graph_dir or non-UTF-8 fail the equality check against expected_rel immediately below
            let actual_rel = chunk_rel_path_from_graph_dir(graph_dir, path)
                .unwrap_or_else(|| path.display().to_string());
            ensure!(
                actual_rel == expected_rel,
                "Expected sequential chunk file '{expected_rel}', found '{actual_rel}'"
            );
            let file_nodes = load_graph_nodes_from_file(path)?;
            let chunk_count = file_nodes.len();
            ensure!(
                chunk_count <= MAX_NODES_PER_CHUNK,
                "{actual_rel}: chunk contains {chunk_count} nodes, exceeding maximum {MAX_NODES_PER_CHUNK}"
            );
            if chunk_idx.saturating_add(1) < num_files {
                ensure!(
                    chunk_count == MAX_NODES_PER_CHUNK,
                    "{actual_rel}: non-final chunk has {chunk_count} nodes, expected {MAX_NODES_PER_CHUNK}. \
                     CRITICAL: This indicates {actual_rel} was truncated or reverted (e.g. via 'git checkout') \
                     after later chunk files were created. NEVER delete or revert .ctbnodes files!"
                );
            }
            Ok((actual_rel, file_nodes))
        });

    let mut nodes = Vec::with_capacity(num_files.saturating_mul(MAX_NODES_PER_CHUNK));
    for chunk_res in chunk_results {
        let (actual_rel, file_nodes) = chunk_res?;
        for (line_idx, node) in file_nodes.into_iter().enumerate() {
            let line_no = line_idx.saturating_add(1);
            // Reason for fallback: nodes.len() fits in u128 on any platform
            let expected_id = SYSTEM_REGION_START
                .saturating_add(u128::try_from(nodes.len()).unwrap_or(0));
            ensure!(
                node.id == expected_id,
                "{actual_rel}:{line_no}: expected sequential node ID l{expected_id}, found l{}",
                node.id
            );
            nodes.push(node);
        }
    }
    Ok(nodes)
}

/// Verifies that `current_nodes` is a strict append-only extension of `baseline_nodes`
/// (every node in `baseline_nodes` must appear at the same index in `current_nodes`
/// with the exact same `id` and `tokens`).
pub fn verify_nodes_append_only_against_baseline(
    baseline_label: &str,
    baseline_nodes: &[GraphNode],
    current_nodes: &[GraphNode],
) -> Result<()> {
    // Reason for fallback: empty baseline has no last node ID
    let last_base_id = baseline_nodes.last().map_or(0, |n| n.id);
    ensure!(
        current_nodes.len() >= baseline_nodes.len(),
        "CRITICAL: Append-only graph rollback detected against {baseline_label}! \
         Working tree has {} nodes, but {baseline_label} has {} nodes (up to l{last_base_id}). \
         Graph files in assets/data/graph/ are strictly append-only and must NEVER be reverted or deleted.",
        current_nodes.len(),
        baseline_nodes.len()
    );
    for (idx, base_node) in baseline_nodes.iter().enumerate() {
        let Some(cur_node) = current_nodes.get(idx) else {
            bail!(
                "CRITICAL: Missing node at index {idx} (expected l{}) when verifying against {baseline_label}",
                base_node.id
            );
        };
        ensure!(
            cur_node.id == base_node.id
                && cur_node.tokens == base_node.tokens
                && cur_node.created_ns == base_node.created_ns,
            "CRITICAL: Append-only graph mutation detected at node l{} against {baseline_label}! \
             Existing node IDs, creation timestamps, and Dc statements are immutable (expected created_ns={:?} tokens {:?}, found created_ns={:?} tokens {:?}).",
            base_node.id,
            base_node.created_ns,
            base_node.tokens,
            cur_node.created_ns,
            cur_node.tokens
        );
    }
    Ok(())
}

fn find_repo_root_for_main_graph_dir(graph_dir: &Path) -> Option<PathBuf> {
    let data_dir = graph_dir.parent()?;
    if data_dir.file_name().and_then(|s| s.to_str()) != Some("data") {
        return None;
    }
    let assets_dir = data_dir.parent()?;
    if assets_dir.file_name().and_then(|s| s.to_str()) != Some("assets") {
        return None;
    }
    let repo_root = assets_dir.parent()?;
    if repo_root.file_name().and_then(|s| s.to_str()) == Some("built") {
        return None;
    }
    if repo_root.join(".git").exists() {
        Some(repo_root.to_path_buf())
    } else {
        None
    }
}

/// Relative repository path to the reconstructible high-water graph cache.
pub const HIGHWATER_GRAPH_REL_PATH: &str = "built/graph/highwater";

fn highwater_shadow_dirs(repo_root: &Path) -> Vec<(String, PathBuf)> {
    vec![(
        format!(
            "reconstructible high-water graph cache ({HIGHWATER_GRAPH_REL_PATH})"
        ),
        repo_root.join(HIGHWATER_GRAPH_REL_PATH),
    )]
}

/// Verifies `current_nodes` against both high-water shadow graphs and `git HEAD`
/// (when `.git` and `git` are available).
pub fn verify_repo_graph_append_only(
    repo_root: &Path,
    current_nodes: &[GraphNode],
) -> Result<()> {
    for (label, shadow_dir) in highwater_shadow_dirs(repo_root) {
        if shadow_dir.is_dir() {
            let shadow_nodes = load_graph_nodes_from_dir_raw(&shadow_dir)
                .with_context(|| {
                    format!(
                        "Failed to load {label} from {}",
                        shadow_dir.display()
                    )
                })?;
            if !shadow_nodes.is_empty() {
                verify_nodes_append_only_against_baseline(
                    &label,
                    &shadow_nodes,
                    current_nodes,
                )?;
            }
        }
    }

    if repo_root.join(".git").exists()
        && let Ok(ls_out) = std::process::Command::new("/usr/bin/git")
            .arg("-C")
            .arg(repo_root)
            .args(["ls-tree", "-r", "HEAD", "assets/data/graph/"])
            .output()
        && ls_out.status.success()
    {
        use std::io::{BufRead, BufReader, Read, Write};
        use std::process::Stdio;

        let stdout = String::from_utf8_lossy(&ls_out.stdout);
        let mut keyed_oids: Vec<(u128, String, String)> = Vec::new();
        for line in stdout.lines() {
            let Some((meta, rel_raw)) = line.split_once('\t') else {
                continue;
            };
            let rel = rel_raw.trim();
            let Some(oid) = meta.split_whitespace().nth(2) else {
                continue;
            };
            let Some(fname) =
                Path::new(rel).file_name().and_then(|s| s.to_str())
            else {
                continue;
            };
            if let Some(start_id) = parse_chunk_filename_start_id(fname) {
                keyed_oids.push((
                    start_id,
                    rel.to_string(),
                    oid.to_string(),
                ));
            }
        }
        keyed_oids
            .sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

        if !keyed_oids.is_empty() {
            let mut child = std::process::Command::new("/usr/bin/git")
                .arg("-C")
                .arg(repo_root)
                .args(["cat-file", "--batch"])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .context("Failed to spawn git cat-file --batch")?;
            let mut child_stdin = child
                .stdin
                .take()
                .context("Missing stdin pipe for git cat-file --batch")?;
            let child_stdout = child
                .stdout
                .take()
                .context("Missing stdout pipe for git cat-file --batch")?;

            let mut request_buf =
                String::with_capacity(keyed_oids.len().saturating_mul(42));
            for (_, _, oid) in &keyed_oids {
                request_buf.push_str(oid);
                request_buf.push('\n');
            }

            let raw_blobs: Vec<(String, Vec<u8>)> =
                std::thread::scope(|scope| -> Result<Vec<(String, Vec<u8>)>> {
                    let writer = scope.spawn(move || -> Result<()> {
                        child_stdin
                            .write_all(request_buf.as_bytes())
                            .context("Failed writing OIDs to git cat-file --batch")?;
                        drop(child_stdin);
                        Ok(())
                    });
                    let mut reader = BufReader::new(child_stdout);
                    let mut blobs = Vec::with_capacity(keyed_oids.len());
                    let mut header = String::new();
                    for (_, rel, _) in &keyed_oids {
                        header.clear();
                        let read_hdr = reader.read_line(&mut header).with_context(
                            || format!("Failed reading git cat-file header for HEAD:{rel}"),
                        )?;
                        ensure!(
                            read_hdr > 0,
                            "Unexpected EOF from git cat-file --batch for HEAD:{rel}"
                        );
                        let mut parts = header.split_whitespace();
                        let _oid_echo = parts.next();
                        let obj_kind = parts
                            .next()
                            .with_context(|| format!("Malformed cat-file header for HEAD:{rel}"))?;
                        if obj_kind == "missing" {
                            continue;
                        }
                        let size_str = parts
                            .next()
                            .with_context(|| format!("Missing blob size for HEAD:{rel}"))?;
                        let blob_len: usize = size_str.parse().with_context(|| {
                            format!("Invalid blob size '{size_str}' for HEAD:{rel}")
                        })?;
                        let mut buf = vec![0_u8; blob_len];
                        reader.read_exact(&mut buf).with_context(|| {
                            format!("Failed reading blob body for HEAD:{rel}")
                        })?;
                        let mut lf = [0_u8; 1];
                        reader.read_exact(&mut lf).with_context(|| {
                            format!("Failed reading trailing newline for HEAD:{rel}")
                        })?;
                        blobs.push((rel.clone(), buf));
                    }
                    match writer.join() {
                        Ok(res) => res?,
                        Err(_) => bail!("git cat-file stdin writer thread panicked"),
                    }
                    Ok(blobs)
                })?;

            let status = child
                .wait()
                .context("Failed waiting for git cat-file --batch")?;
            ensure!(
                status.success(),
                "git cat-file --batch exited with status {status}"
            );

            let parsed_chunks: Vec<Result<Vec<GraphNode>>> =
                parallel_indexed_map(&raw_blobs, |_, (rel, bytes)| {
                    let text = std::str::from_utf8(bytes)
                        .with_context(|| format!("Invalid UTF-8 in HEAD:{rel}"))?;
                    load_graph_nodes_from_str(text, rel)
                });

            let mut head_nodes = Vec::with_capacity(
                parsed_chunks.len().saturating_mul(MAX_NODES_PER_CHUNK),
            );
            for chunk_res in parsed_chunks {
                head_nodes.extend(chunk_res?);
            }
            if !head_nodes.is_empty() {
                verify_nodes_append_only_against_baseline(
                    "git HEAD (assets/data/graph/*.ctbnodes)",
                    &head_nodes,
                    current_nodes,
                )?;
            }
        }
    }

    Ok(())
}

/// Writes or appends a single `.ctbnodes` chunk file using strictly append-only semantics:
/// - If `path` already exists and equals `content`, does not open the file for writing (`Ok(false)`).
/// - If `path` already exists and is a strict byte prefix of `content`, opens `path` with
///   `O_WRONLY | O_APPEND` (compatible with kernel `chattr +a`) and writes only the newly appended tail.
/// - If `path` already exists and is NOT a strict byte prefix of `content`, fails loudly (`Err`).
/// - If `path` does not exist yet, creates it with `O_WRONLY | O_CREAT | O_EXCL`.
pub fn write_chunk_file_append_only(
    path: &Path,
    content: &str,
) -> Result<bool> {
    use std::io::Write;

    if path.exists() {
        let existing = std::fs::read(path).with_context(|| {
            format!(
                "Failed to read existing .ctbnodes chunk {}",
                path.display()
            )
        })?;
        if existing == content.as_bytes() {
            return Ok(false);
        }
        ensure!(
            content.as_bytes().starts_with(&existing),
            "CRITICAL: Append-only invariant violated for {}: existing file content ({} bytes) \
             is not a strict byte prefix of new content ({} bytes). Existing .ctbnodes entries must never be modified or truncated!",
            path.display(),
            existing.len(),
            content.len()
        );
        let tail = content.as_bytes().get(existing.len()..).context(
            "Existing chunk exceeds verified replacement byte length",
        )?;
        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .open(path)
            .with_context(|| {
                format!("Failed to open {} in O_APPEND mode", path.display())
            })?;
        file.write_all(tail).with_context(|| {
            format!(
                "Failed to append {} bytes to {}",
                tail.len(),
                path.display()
            )
        })?;
        return Ok(true);
    }

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).with_context(|| {
            format!("Failed to create directory {}", parent.display())
        })?;
    }
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .with_context(|| {
            format!("Failed to create new .ctbnodes chunk {}", path.display())
        })?;
    file.write_all(content.as_bytes()).with_context(|| {
        format!("Failed to write new .ctbnodes chunk {}", path.display())
    })?;
    Ok(true)
}

/// Writes `nodes` into 100-node chunk files (`85899_34592.ctbnodes`, ...) in `graph_dir`
/// using strictly append-only file operations (`O_APPEND` on partial tail chunks, `O_CREAT | O_EXCL`
/// on new chunks, and no-op on unchanged full chunks). Returns the number of files written.
pub fn write_graph_nodes_to_dir(
    graph_dir: &Path,
    nodes: &[GraphNode],
) -> Result<usize> {
    std::fs::create_dir_all(graph_dir).with_context(|| {
        format!("Failed to create graph directory {}", graph_dir.display())
    })?;
    let existing_files = list_chunk_files(graph_dir)?;
    let expected_chunks = if nodes.is_empty() {
        0
    } else {
        nodes
            .len()
            .saturating_add(MAX_NODES_PER_CHUNK.saturating_sub(1))
            / MAX_NODES_PER_CHUNK
    };
    ensure!(
        expected_chunks >= existing_files.len(),
        "CRITICAL: Append-only invariant violated in {}: new node list has {} chunks, \
         fewer than the {} existing chunk files on disk!",
        graph_dir.display(),
        expected_chunks,
        existing_files.len()
    );

    let mut files_written = 0usize;
    for chunk in nodes.chunks(MAX_NODES_PER_CHUNK) {
        let Some(first_node) = chunk.first() else {
            continue;
        };
        let file_path = graph_dir.join(format_chunk_rel_path(first_node.id));
        let content = format_ctbnodes_lines(chunk);
        if write_chunk_file_append_only(&file_path, &content)? {
            files_written = files_written.saturating_add(1);
        }
    }
    Ok(files_written)
}

/// Synchronizes the append-only high-water shadow graphs with `nodes`.
pub fn sync_highwater_shadow_graphs(
    repo_root: &Path,
    nodes: &[GraphNode],
) -> Result<()> {
    for (label, shadow_dir) in highwater_shadow_dirs(repo_root) {
        std::fs::create_dir_all(&shadow_dir).with_context(|| {
            format!("Failed to create {label} at {}", shadow_dir.display())
        })?;
        if let Ok(existing_files) = list_chunk_files(&shadow_dir) {
            if let Some(last_file) = existing_files.last() {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let _ = std::fs::set_permissions(
                        last_file,
                        std::fs::Permissions::from_mode(0o644),
                    );
                }
            }
        }
        write_graph_nodes_to_dir(&shadow_dir, nodes)
            .with_context(|| format!("Failed to update {label}"))?;
        if let Ok(updated_files) = list_chunk_files(&shadow_dir) {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                for file in updated_files {
                    let _ = std::fs::set_permissions(
                        &file,
                        std::fs::Permissions::from_mode(0o444),
                    );
                }
            }
        }
    }
    Ok(())
}

/// Loads all existing `GraphNode` entries from `.ctbnodes` chunk files in `graph_dir`.
///
/// When `graph_dir` is `<repo_root>/assets/data/graph`, this also automatically verifies
/// that the loaded nodes have not been rolled back or mutated relative to the high-water
/// shadow graphs.
pub fn load_graph_nodes_from_dir(graph_dir: &Path) -> Result<Vec<GraphNode>> {
    if let Some(repo_root) = find_repo_root_for_main_graph_dir(graph_dir) {
        let guard = GraphReadGuard::acquire(&repo_root)?;
        let (graph_sha, nodes_arc) =
            journal::ensure_graph_journal_clean_and_load_committed(
                &repo_root, &guard,
            )?;
        for (label, shadow_dir) in highwater_shadow_dirs(&repo_root) {
            if shadow_dir.is_dir() {
                let shadow_sha =
                    journal::compute_graph_dir_sha256(&shadow_dir)
                        .with_context(|| {
                            format!(
                                "Failed to hash {label} at {}",
                                shadow_dir.display()
                            )
                        })?;
                if shadow_sha != graph_sha {
                    let shadow_nodes =
                        load_graph_nodes_from_dir_raw(&shadow_dir)
                            .with_context(|| {
                                format!(
                                    "Failed to load {label} from {}",
                                    shadow_dir.display()
                                )
                            })?;
                    if !shadow_nodes.is_empty() {
                        verify_nodes_append_only_against_baseline(
                            &label,
                            &shadow_nodes,
                            &nodes_arc,
                        )?;
                    }
                }
            }
        }
        drop(guard);
        return Ok(nodes_arc.as_ref().to_vec());
    }
    load_graph_nodes_from_dir_raw(graph_dir)
}
