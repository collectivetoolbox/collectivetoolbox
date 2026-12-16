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

//! Host-bridge facade over in-graph StageL/StageR routines compiled into
//! `ctb-sub-std-core` and `ctb-sub-std-formats`, enforcing
//! [`super::check_stager_host_bridge_allowed`] for pure-WASM cold-boot tests.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use crate::anyhow::anyhow;
use std::rc::Rc;
use std::sync::Arc;

pub use ctb_sub_std_formats::host_bridge::{
    HAS_GENERATED_SUBSTITUTES, RawLintItem, RawUnassignedSite,
};

fn trap_utf8(op: &str, trap: impl std::fmt::Debug) -> Arc<[u8]> {
    Arc::from(
        format!(
            "in-graph stager_host_bridge::{op} substitute unavailable or trapped ({trap:?}); run ./scripts/generate-wasm-substitutes first"
        )
        .into_bytes(),
    )
}

fn trap_dctf(op: &str, trap: impl std::fmt::Debug) -> Arc<[u8]> {
    let msg = format!(
        "in-graph stager_host_bridge::{op} substitute unavailable or trapped ({trap:?}); run ./scripts/generate-wasm-substitutes first"
    );
    let toks = crate::minimal_query::encode_error_record_tokens(&msg);
    Arc::from(super::stager_runner::encode_tokens_to_dctf(&toks))
}

/// Lowers a StageR 3 / StageL 3 Token-Dc DcTF byte stream into pure StageL 3 Token-Dc DcTF bytes.
pub fn lower_stager3_dctf_to_stagel3(dctf_bytes: &[u8]) -> Result<Arc<[u8]>> {
    super::check_stager_host_bridge_allowed();
    ctb_sub_std_formats::host_bridge::lower_stager3_dctf_to_stagel3(dctf_bytes)
        .map_err(|t| {
            anyhow!(
                "{}",
                String::from_utf8_lossy(&trap_utf8(
                    "lower_stager3_dctf_to_stagel3",
                    t
                ))
            )
        })
}

/// Parses raw `.sr3` source bytes into `(ok, dctf_bytes, decl_lines, err_utf8)`.
#[must_use]
pub fn parse_sr3_with_decl_lines(
    source_bytes: &[u8],
) -> (bool, Arc<[u8]>, Arc<[u64]>, Arc<[u8]>) {
    super::check_stager_host_bridge_allowed();
    match ctb_sub_std_formats::host_bridge::parse_sr3_with_decl_lines(
        source_bytes,
    ) {
        Ok(res) => res,
        Err(t) => (
            false,
            Arc::from(&b""[..]),
            Arc::from(&[][..]),
            trap_utf8("parse_sr3_with_decl_lines", t),
        ),
    }
}

/// Normalizes StageL 3 `.sl3` source bytes into `.sli3`.
#[must_use]
pub fn normalize_sl3(input: &[u8]) -> (bool, Arc<[u8]>) {
    super::check_stager_host_bridge_allowed();
    match ctb_sub_std_formats::host_bridge::normalize_sl3(input) {
        Ok(res) => res,
        Err(t) => (false, trap_utf8("normalize_sl3", t)),
    }
}

/// Normalizes StageR 3 `.sr3` source bytes into `.sri3`.
#[must_use]
pub fn normalize_sr3(input: &[u8]) -> (bool, Arc<[u8]>) {
    super::check_stager_host_bridge_allowed();
    match ctb_sub_std_formats::host_bridge::normalize_sr3(input) {
        Ok(res) => res,
        Err(t) => (false, trap_utf8("normalize_sr3", t)),
    }
}

/// Decodes a normalized `.sli3` / `.sri3` quoted literal interior.
#[must_use]
pub fn decode_sri3_body(body: &[u8]) -> (bool, Arc<[u8]>) {
    super::check_stager_host_bridge_allowed();
    match ctb_sub_std_formats::host_bridge::decode_sri3_body(body) {
        Ok(res) => res,
        Err(t) => (false, trap_utf8("decode_sri3_body", t)),
    }
}

/// Lints `.sl3` (`0`), `.sr3` (`1`), `.em3` (`2`), or auto (`255`) source text.
pub fn lint_source(
    lang_kind: u8,
    rel_path_utf8: &[u8],
    source_utf8: &[u8],
) -> Result<(Arc<[u64]>, Arc<[Arc<[RawLintItem]>]>)> {
    super::check_stager_host_bridge_allowed();
    ctb_sub_std_formats::host_bridge::lint_source(
        lang_kind,
        rel_path_utf8,
        source_utf8,
    )
    .map_err(|t| {
        anyhow!("{}", String::from_utf8_lossy(&trap_utf8("lint_source", t)))
    })
}

/// Formats a Token-Dc module (`dctf_bytes`) to `.sl3` (`is_sr = false`) or `.sr3` (`is_sr = true`).
#[must_use]
pub fn format_module_dc_tokens(
    dctf_bytes: &[u8],
    is_sr: bool,
    strict: bool,
) -> (bool, Arc<[u8]>) {
    super::check_stager_host_bridge_allowed();
    match ctb_sub_std_formats::host_bridge::format_module_dc_tokens(
        dctf_bytes, is_sr, strict,
    ) {
        Ok(res) => res,
        Err(t) => (false, trap_utf8("format_module_dc_tokens", t)),
    }
}

/// Formats a standalone Token-Dc top-level declaration (`dctf_bytes`).
#[must_use]
pub fn format_top_decl_dc_tokens(
    dctf_bytes: &[u8],
    is_sr: bool,
) -> (bool, Arc<[u8]>) {
    super::check_stager_host_bridge_allowed();
    match ctb_sub_std_formats::host_bridge::format_top_decl_dc_tokens(
        dctf_bytes, is_sr,
    ) {
        Ok(res) => res,
        Err(t) => (false, trap_utf8("format_top_decl_dc_tokens", t)),
    }
}

/// Reconstructs and formats a `Dc 2240..2241` routine decomposition.
#[must_use]
pub fn format_routine_decomp_dc_tokens(
    dctf_bytes: &[u8],
    name_utf8: &[u8],
    is_pub: bool,
    pub_dc_syntax: bool,
    opt_dc_dctf: &[u8],
    force_stager: bool,
) -> (bool, Arc<[u8]>) {
    super::check_stager_host_bridge_allowed();
    match ctb_sub_std_formats::host_bridge::format_routine_decomp_dc_tokens(
        dctf_bytes,
        name_utf8,
        is_pub,
        pub_dc_syntax,
        opt_dc_dctf,
        force_stager,
    ) {
        Ok(res) => res,
        Err(t) => (false, trap_utf8("format_routine_decomp_dc_tokens", t)),
    }
}

/// Decodes and re-encodes one or more Token-Dc modules (`dctf_bytes`).
#[must_use]
pub fn roundtrip_modules_dc_tokens(
    dctf_bytes: &[u8],
) -> (bool, Arc<[Arc<[u8]>]>) {
    super::check_stager_host_bridge_allowed();
    match ctb_sub_std_formats::host_bridge::roundtrip_modules_dc_tokens(
        dctf_bytes,
    ) {
        Ok(res) => res,
        Err(_) => (false, Arc::from(&[][..])),
    }
}

/// Decodes and re-encodes a standalone `Dc 2206..2207` test suite.
#[must_use]
pub fn roundtrip_test_suite_dc_tokens(dctf_bytes: &[u8]) -> (bool, Arc<[u8]>) {
    super::check_stager_host_bridge_allowed();
    match ctb_sub_std_formats::host_bridge::roundtrip_test_suite_dc_tokens(
        dctf_bytes,
    ) {
        Ok(res) => res,
        Err(t) => (false, trap_utf8("roundtrip_test_suite_dc_tokens", t)),
    }
}

/// Parses and formats `.sl3` (`is_sr = false`) or `.sr3` (`is_sr = true`) source UTF-8.
#[must_use]
pub fn format_source(
    source_utf8: &[u8],
    is_sr: bool,
    strict: bool,
) -> (bool, Arc<[u8]>) {
    super::check_stager_host_bridge_allowed();
    match ctb_sub_std_formats::host_bridge::format_source(
        source_utf8, is_sr, strict,
    ) {
        Ok(res) => res,
        Err(t) => (false, trap_utf8("format_source", t)),
    }
}

/// Parses `.sl3` or `.sr3` source UTF-8 into module Token-Dc DcTF bytes.
#[must_use]
pub fn parse_source_to_module_dc_tokens(
    source_utf8: &[u8],
    is_sr: bool,
) -> (bool, Arc<[u8]>) {
    super::check_stager_host_bridge_allowed();
    match ctb_sub_std_formats::host_bridge::parse_source_to_module_dc_tokens(
        source_utf8, is_sr,
    ) {
        Ok(res) => res,
        Err(t) => (false, trap_utf8("parse_source_to_module_dc_tokens", t)),
    }
}

/// Compiles `.em3` source UTF-8/DcTF bytes into StageR 3 module Token-Dc DcTF bytes.
#[must_use]
pub fn compile_em3_source_to_module_dc_tokens(
    source_utf8: &[u8],
) -> (bool, Arc<[u8]>) {
    super::check_stager_host_bridge_allowed();
    match ctb_sub_std_formats::host_bridge::compile_em3_source_to_module_dc_tokens(
        source_utf8,
    ) {
        Ok(res) => res,
        Err(t) => (
            false,
            trap_utf8("compile_em3_source_to_module_dc_tokens", t),
        ),
    }
}

/// Returns `true` iff standalone top-level declaration `dctf_bytes` uses StageR 3.
pub fn top_decl_uses_stager(dctf_bytes: &[u8]) -> Result<bool> {
    super::check_stager_host_bridge_allowed();
    ctb_sub_std_formats::host_bridge::top_decl_uses_stager(dctf_bytes).map_err(
        |t| {
            anyhow!(
                "{}",
                String::from_utf8_lossy(&trap_utf8("top_decl_uses_stager", t))
            )
        },
    )
}

/// Returns `true` iff standalone `Dc 2240..2241` routine `dctf_bytes` uses StageR 3.
pub fn anon_routine_uses_stager(dctf_bytes: &[u8]) -> Result<bool> {
    super::check_stager_host_bridge_allowed();
    ctb_sub_std_formats::host_bridge::anon_routine_uses_stager(dctf_bytes)
        .map_err(|t| {
            anyhow!(
                "{}",
                String::from_utf8_lossy(&trap_utf8(
                    "anon_routine_uses_stager",
                    t
                ))
            )
        })
}

/// Validates a workspace of `(has_path, path_utf8, source_utf8)` modules.
#[must_use]
pub fn validate_workspace(
    raw_inputs: &[(bool, Arc<[u8]>, Arc<[u8]>)],
    default_is_stager: bool,
) -> (bool, Arc<[u8]>) {
    super::check_stager_host_bridge_allowed();
    match ctb_sub_std_formats::host_bridge::validate_workspace(
        raw_inputs,
        default_is_stager,
    ) {
        Ok(res) => res,
        Err(t) => (false, trap_utf8("validate_workspace", t)),
    }
}

/// Validates a topologically ordered list of `(forbid_sl_internal, mod_dctf, refs_dctf)` Token-Dc modules.
#[must_use]
pub fn validate_ordered_modules(
    raw_ordered: &[(bool, Arc<[u8]>, Arc<[u8]>)],
) -> (bool, Arc<[u8]>) {
    super::check_stager_host_bridge_allowed();
    match ctb_sub_std_formats::host_bridge::validate_ordered_modules(
        raw_ordered,
    ) {
        Ok(res) => res,
        Err(t) => (false, trap_utf8("validate_ordered_modules", t)),
    }
}

/// Inserts `: @dc l<id>` directives `(one_based_line, dec_entity_id_ascii)` into `original_utf8`.
#[must_use]
pub fn insert_dc_directives(
    original_utf8: &[u8],
    insertions: &[(u64, Arc<[u8]>)],
) -> (bool, Arc<[u8]>) {
    super::check_stager_host_bridge_allowed();
    match ctb_sub_std_formats::host_bridge::insert_dc_directives(
        original_utf8,
        insertions,
    ) {
        Ok(res) => res,
        Err(t) => (false, trap_utf8("insert_dc_directives", t)),
    }
}

/// Scans `(path_utf8, source_utf8)` files for unassigned `: @dc` sites.
#[must_use]
pub fn scan_unassigned(
    files: &[(Arc<[u8]>, Arc<[u8]>)],
    only_structs: bool,
) -> (bool, Arc<[RawUnassignedSite]>, Arc<[u8]>) {
    super::check_stager_host_bridge_allowed();
    match ctb_sub_std_formats::host_bridge::scan_unassigned(files, only_structs)
    {
        Ok(res) => res,
        Err(t) => (false, Arc::from(&[][..]), trap_utf8("scan_unassigned", t)),
    }
}

/// Compiles `(path_utf8, source_utf8)` files into 11-slot System-graph declaration artifacts.
#[must_use]
pub fn compile_artifacts(
    files: &[(Arc<[u8]>, Arc<[u8]>)],
) -> (bool, Arc<[Arc<[Arc<[u8]>]>]>, Arc<[u8]>) {
    super::check_stager_host_bridge_allowed();
    match ctb_sub_std_formats::host_bridge::compile_artifacts(files) {
        Ok(res) => res,
        Err(t) => (
            false,
            Arc::from(&[][..]),
            trap_utf8("compile_artifacts", t),
        ),
    }
}

/// Runs `run` with `handler` servicing `Dc 2616` capability calls.
pub fn with_capability_handler<R>(
    handler: Rc<dyn Fn(&[u8]) -> Vec<u8>>,
    run: impl FnOnce() -> R,
) -> R {
    super::check_stager_host_bridge_allowed();
    ctb_sub_std_formats::host_bridge::with_capability_handler(handler, run)
}

/// Returns `(parse_ok, any_mod_is_stager)` for `entry_dctf`.
#[must_use]
pub fn caller_stream_uses_stager(entry_dctf: &[u8]) -> (bool, bool) {
    super::check_stager_host_bridge_allowed();
    // Reason for fallback: reports parse_ok=false on cold builds without generated substitutes.
    ctb_sub_std_formats::host_bridge::caller_stream_uses_stager(entry_dctf)
        .unwrap_or((false, false))
}

/// Bundles transitive StageL/StageR dependencies ahead of `entry_dctf`.
#[must_use]
pub fn bundle_dc_module_deps(
    entry_dctf: &[u8],
    allow_stager: bool,
) -> (bool, Arc<[u8]>, Arc<[u8]>) {
    super::check_stager_host_bridge_allowed();
    match ctb_sub_std_formats::host_bridge::bundle_dc_module_deps(
        entry_dctf,
        allow_stager,
    ) {
        Ok(res) => res,
        Err(t) => (
            false,
            Arc::from(&b""[..]),
            trap_dctf("bundle_dc_module_deps", t),
        ),
    }
}

/// Bundles StageL dependencies and prepends the Stage 0 `.WASM` operator KV map.
#[must_use]
pub fn bundle_for_wasm_converter(
    entry_dctf: &[u8],
) -> (bool, Arc<[u8]>, Arc<[u8]>) {
    super::check_stager_host_bridge_allowed();
    match ctb_sub_std_formats::host_bridge::bundle_for_wasm_converter(
        entry_dctf,
    ) {
        Ok(res) => res,
        Err(t) => (
            false,
            Arc::from(&b""[..]),
            trap_dctf("bundle_for_wasm_converter", t),
        ),
    }
}

/// Checks whether `dctf_bytes` directly or transitively uses StageR-only constructs.
#[must_use]
pub fn graph_tokens_use_stager(
    dctf_bytes: &[u8],
) -> (bool, bool, Arc<[u8]>) {
    super::check_stager_host_bridge_allowed();
    match ctb_sub_std_formats::host_bridge::graph_tokens_use_stager(dctf_bytes)
    {
        Ok(res) => res,
        Err(t) => (false, false, trap_dctf("graph_tokens_use_stager", t)),
    }
}

/// Inspects standalone routine `routine_dctf` (`0=none, 1=SlBytes, 2=SrBytes, 3=SlDcs, 4=SrDcs`).
#[must_use]
pub fn inspect_graph_routine(
    routine_dctf: &[u8],
) -> (bool, u8, Arc<[u8]>) {
    super::check_stager_host_bridge_allowed();
    match ctb_sub_std_formats::host_bridge::inspect_graph_routine(routine_dctf)
    {
        Ok(res) => res,
        Err(t) => (false, 0, trap_dctf("inspect_graph_routine", t)),
    }
}

/// Builds the Token-Dc entry module (`mode`: `0=SlBytes, 1=SrBytes, 2=SrDcs`) for `routine_dctf`.
#[must_use]
pub fn build_routine_entry_module(
    routine_dctf: &[u8],
    mode: u8,
) -> (bool, Arc<[u8]>, Arc<[u8]>) {
    super::check_stager_host_bridge_allowed();
    match ctb_sub_std_formats::host_bridge::build_routine_entry_module(
        routine_dctf,
        mode,
    ) {
        Ok(res) => res,
        Err(t) => (
            false,
            Arc::from(&b""[..]),
            trap_dctf("build_routine_entry_module", t),
        ),
    }
}

/// Evaluates a `Dc 1939` (or `Dc 1938`-pinned `Dc 1939`) DcTF stream via in-graph `minimal_query.sr3`.
pub fn eval_minimal_system_graph_query_dctf(
    req_dctf: &[u8],
) -> Result<Arc<[u8]>> {
    super::check_stager_host_bridge_allowed();
    ctb_sub_std_formats::host_bridge::eval_minimal_system_graph_query_dctf(
        req_dctf,
    )
    .map_err(|t| {
        anyhow!(
            "{}",
            String::from_utf8_lossy(&trap_utf8(
                "eval_minimal_system_graph_query_dctf",
                t
            ))
        )
    })
}
