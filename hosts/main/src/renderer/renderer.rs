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

//! Rendering subsystem for UI views, terminal interfaces, and graphics.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace crate prelude"
)]
pub(crate) use ctb_utilities::*;

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace prelude"
)]
pub use ctb_utilities::ipc::service_prelude::*;

use ctb_formats_dcstring::{
    DcChar, DcMixedChunk, DcMstr, DcMstring, SyntaxRuleResolver,
};
use serde::{Deserialize, Serialize};

// use ctb_workspace_ipc::router::IpcPeer;

/// Render mode for the renderer service.
///
/// This type is marked as an IPC DTO source so `ctb-utilities` can generate a
/// dependency-free mirror for IPC service traits.
#[ipc_dto]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RenderMode {
    /// Render everything immediately without interactive features.
    Immediate,
    /// Render with interactive features enabled.
    Interactive,
}

/// Render target for the renderer service.
///
/// This is marked as an IPC DTO source so `ctb-utilities` can generate a
/// dependency-free mirror for IPC service traits.
#[ipc_dto]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RenderTarget {
    /// Character-based output similar to a teletype (plain text).
    Teletype,
    /// Video terminal with cursor control and escape sequences.
    Videoterminal,
    /// Web-based output (HTML/CSS/JS).
    Web,
    /// Raster graphics (bitmap images).
    Raster,
    /// Vector graphics (SVG, PDF).
    Vector,
    /// Print-ready output.
    Print,
}

/// Render settings for the renderer service.
///
/// This is marked as an IPC DTO source so `ctb-utilities` can generate a
/// dependency-free mirror for IPC service traits.
#[ipc_dto]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenderSettings {
    /// The rendering mode.
    pub mode: RenderMode,
    /// The rendering target.
    pub target: RenderTarget,
}

/// Renders a validated drawable [`DcMstr`] frame according to `settings`
/// using the bundled `HEAD` System-graph syntax resolver.
///
/// Incoming frames must already be lowered to drawable objects by the runtime
/// (`std/runtime/runtime`): graphical characters and `U+0085` (`NEL`) line
/// breaks. Any character whose General Category starts with `'C'` or `"!C"`
/// other than `U+0085` (or raw binary encapsulation on teletype) is rejected.
///
/// # Errors
/// Returns an error if `settings.target` is not yet implemented or if `doc`
/// contains non-drawable characters or raw binary chunks.
pub fn render_dc_document(
    doc: &DcMstr,
    settings: &RenderSettings,
) -> Result<Vec<u8>> {
    let default_resolver =
        ctb_formats_dcstring::syntax::default_syntax_resolver();
    render_dc_document_with_resolver(doc, settings, default_resolver.as_ref())
}

/// Renders a validated drawable [`DcMstr`] frame according to `settings`
/// against the supplied `resolver`.
///
/// # Errors
/// Returns an error if `settings.target` is not yet implemented or if `doc`
/// contains non-drawable characters (`C*` / `!C*` except `U+0085`) or raw
/// binary chunks.
pub fn render_dc_document_with_resolver(
    doc: &DcMstr,
    settings: &RenderSettings,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Vec<u8>> {
    ctb_wasm_substitutes::ensure_registered();
    match settings.target {
        RenderTarget::Teletype => render_teletype_dc_document(doc, resolver),
        RenderTarget::Videoterminal
        | RenderTarget::Web
        | RenderTarget::Raster
        | RenderTarget::Vector
        | RenderTarget::Print => {
            bail!(
                "RenderTarget::{:?} is not yet implemented for Dc document rendering (only RenderTarget::Teletype is currently implemented)",
                settings.target
            )
        }
    }
}

fn render_teletype_dc_document(
    doc: &DcMstr,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Vec<u8>> {
    for chunk in doc.chunks() {
        if matches!(
            chunk,
            DcMixedChunk::Binary { .. }
                | DcMixedChunk::BinaryWithMetadata { .. }
        ) {
            bail!(
                "Teletype renderer rejected raw binary encapsulation in rendered frame; lower or format binary payloads in the runtime first"
            );
        }
    }

    let chars: Vec<DcChar> = doc.to_dc_string()?.chars().collect();
    let rendered = if let Some(routine_dc) =
        lookup_graph_renderer_routine(resolver)
    {
        ctb_formats_dcstring::converters::wasm::run_graph_stager_dcs_routine_with_quota(
            routine_dc,
            &chars,
            resolver,
            None,
        )?
        .context(
            "std/renderer/renderer::renderFrameToTeletypeDcs has no active StageR decomposition",
        )?
    } else {
        let head_res = ctb_formats_dcstring::syntax::default_syntax_resolver();
        let kernel_routine = lookup_graph_kernel_renderer_routine(
            head_res.as_ref(),
        )
        .context(
            "Missing std/runtime/kernel_entry::renderPinnedTeletypeDcs in System graph",
        )?;
        let mut req_chars = Vec::with_capacity(chars.len().saturating_add(3));
        if let Some(sg) = resolver.seed_graph()
            && let Some(pin_id) = sg.system_block_most_recent_node_id()
        {
            req_chars.push(ctb_formats_dcstring::dc::DC_RESOLVE_TO_PIN);
            req_chars.push(
                ctb_formats_dcstring::dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
            );
            req_chars.push(DcChar::from_u128(pin_id));
        }
        req_chars.extend_from_slice(&chars);
        ctb_formats_dcstring::converters::wasm::run_graph_stager_dcs_routine_with_quota(
            kernel_routine,
            &req_chars,
            head_res.as_ref(),
            None,
        )?
        .context(
            "std/runtime/kernel_entry::renderPinnedTeletypeDcs has no active StageR decomposition",
        )?
    };

    let mut out = Vec::new();
    for chunk in rendered.chunks() {
        if let DcMixedChunk::Binary { data, .. }
        | DcMixedChunk::BinaryWithMetadata { data, .. } = chunk
        {
            out.extend_from_slice(data);
        }
    }
    Ok(out)
}

fn lookup_graph_kernel_renderer_routine(
    resolver: &dyn SyntaxRuleResolver,
) -> Option<DcChar> {
    const RENDER_PINNED_TELETYPE_DCS_ID: u128 = 8_590_058_660;
    let sg = resolver.seed_graph()?;
    let direct =
        ctb_formats_dcstring::DcShorthand::from_global_id(RENDER_PINNED_TELETYPE_DCS_ID);
    if sg
        .resolve_stagel_decomposition_tokens(direct)
        .ok()
        .flatten()
        .is_some()
    {
        return Some(DcChar::from_u128(RENDER_PINNED_TELETYPE_DCS_ID));
    }
    let ns = [
        "std".to_string(),
        "runtime".to_string(),
        "kernel_entry".to_string(),
    ];
    let exports = sg.resolve_stagel_namespace_exports(&ns).ok()?;
    let subj_sh = *exports.get("renderPinnedTeletypeDcs")?.first()?;
    let gid = subj_sh.to_global_id().ok()?;
    Some(DcChar::from_u128(gid))
}

fn lookup_graph_renderer_routine(
    resolver: &dyn SyntaxRuleResolver,
) -> Option<DcChar> {
    const RENDER_FRAME_TO_TELETYPE_DCS_ID: u128 = 8_590_015_101;
    let sg = resolver.seed_graph()?;
    let direct =
        ctb_formats_dcstring::DcShorthand::from_global_id(RENDER_FRAME_TO_TELETYPE_DCS_ID);
    if sg
        .resolve_stagel_decomposition_tokens(direct)
        .ok()
        .flatten()
        .is_some()
    {
        return Some(DcChar::from_u128(RENDER_FRAME_TO_TELETYPE_DCS_ID));
    }
    let ns = [
        "std".to_string(),
        "renderer".to_string(),
        "renderer".to_string(),
    ];
    let exports = sg.resolve_stagel_namespace_exports(&ns).ok()?;
    let subj_sh = *exports.get("renderFrameToTeletypeDcs")?.first()?;
    let gid = subj_sh.to_global_id().ok()?;
    Some(DcChar::from_u128(gid))
}

/// Render the provided document string according to the provided settings.
#[ipc_method]
pub fn render_from_string(
    #[ipc(shm)] document: String,
    settings: RenderSettings,
) -> String {
    render_from_str(&document, settings)
}

pub fn render_from_str(document: &str, settings: RenderSettings) -> String {
    if settings.target == RenderTarget::Teletype {
        let mut mstr = DcMstring::new();
        let mut chars = document.chars().peekable();
        while let Some(ch) = chars.next() {
            if ch == '\r' {
                if chars.peek() == Some(&'\n') {
                    let _ = chars.next();
                }
                mstr.push_char(DcChar::from('\u{0085}'));
            } else if ch == '\n' || ch == '\u{0085}' {
                mstr.push_char(DcChar::from('\u{0085}'));
            } else if ch == '\t' {
                for _ in 0..4 {
                    mstr.push_char(DcChar::from(' '));
                }
            } else {
                mstr.push_char(DcChar::from(ch));
            }
        }
        if let Ok(bytes) = render_dc_document(&mstr, &settings)
            && let Ok(rendered) = String::from_utf8(bytes)
        {
            return rendered;
        }
    }
    document.to_string()
}

#[ipc_method]
/// Prepend a string to the document and return the result.
pub fn test_prepend(#[ipc(shm)] document: String, prepend: &str) -> String {
    format!("{prepend}{document}")
}

#[ipc_method]
/// Test helper that echoes the document 3 times.
pub fn test_echo_3x(#[ipc(shm)] document: String) -> String {
    document.clone().repeat(3)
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

    fn teletype_settings() -> RenderSettings {
        RenderSettings {
            mode: RenderMode::Immediate,
            target: RenderTarget::Teletype,
        }
    }

    #[crate::ctb_test]
    fn renders_drawable_frame_with_u0085_newlines_to_teletype_utf8()
    -> Result<()> {
        let mut frame = DcMstring::new();
        frame.push_str("Hello, é⚽😀!");
        frame.push_char(DcChar::from('\u{0085}'));
        frame.push_str("    indented");
        frame.push_char(DcChar::from('\u{0085}'));

        let bytes = render_dc_document(&frame, &teletype_settings())?;
        assert_eq!(String::from_utf8(bytes)?, "Hello, é⚽😀!\n    indented\n");
        Ok(())
    }

    #[crate::ctb_test]
    fn rejects_control_categories_except_u0085_and_rejects_raw_binary() {
        for bad_dc in [
            DcChar::from('\n'),         // Cc (U+000A)
            DcChar::from('\t'),         // Cc (U+0009)
            DcChar::from('\u{0000}'),   // Cc (U+0000)
            DcChar::from('\u{200B}'),   // Cf (Zero Width Space)
            DcChar::from_u128(0xD800),  // Cs (Surrogate)
            DcChar::from('\u{E000}'),   // Co (Private Use)
            DcChar::from_u128(0x0378),  // Cn (Unassigned)
            DcChar::from_short(120),    // !Cx (Ambiguous line feed)
            DcChar::from_short(256),    // !Cx (Say)
        ] {
            let mut frame = DcMstring::from("ok");
            frame.push_char(bad_dc);
            assert!(
                render_dc_document(&frame, &teletype_settings()).is_err(),
                "Expected renderer to reject non-drawable character {bad_dc:?}"
            );
        }

        let mut bin_frame = DcMstring::from("ok");
        bin_frame.push_binary(&[0xDE, 0xAD]);
        assert!(render_dc_document(&bin_frame, &teletype_settings()).is_err());
    }

    #[crate::ctb_test]
    fn rejects_unimplemented_non_teletype_targets() {
        let doc = DcMstring::from("hello");
        let err = render_dc_document(
            &doc,
            &RenderSettings {
                mode: RenderMode::Immediate,
                target: RenderTarget::Videoterminal,
            },
        )
        .unwrap_err();
        assert!(err.to_string().contains("Videoterminal"));
    }
}
