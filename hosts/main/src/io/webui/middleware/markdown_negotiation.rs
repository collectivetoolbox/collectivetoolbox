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

//! Middleware for content negotiation returning Markdown to agents and clients.
//!
//! When an incoming request accepts `text/markdown` or `text/x-markdown`, the
//! middleware checks if the response is an HTML document:
//! - If the response was created from Markdown (indicated by the
//!   [`crate::OriginalMarkdown`] extension), the original Markdown is reused
//!   directly to avoid unnecessary HTML roundtripping.
//! - If the response was rendered as standard HTML, it is converted to Markdown
//!   via [`ctb_formats_html::markdown::html2md`].
//! - Non-HTML responses (e.g. JSON, CSS, images, streaming downloads) are left
//!   unmodified without buffering.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use ::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::middleware::Next;
use axum::response::Response;
use ctb_formats_html::markdown::html2md;

const MAX_HTML_BODY_BYTES: usize = 10 * 1024 * 1024;

fn parse_qvalue(params: &str) -> Option<f32> {
    for param in params.split(';') {
        let param = param.trim();
        if let Some(val_str) = param.strip_prefix("q=") {
            return val_str.trim().parse::<f32>().ok();
        }
    }
    Some(1.0)
}

/// Returns whether the request headers indicate preference for Markdown
/// content over HTML.
pub fn prefers_markdown(headers: &HeaderMap) -> bool {
    let mut markdown_q: Option<f32> = None;
    let mut html_q: Option<f32> = None;
    let mut markdown_first_pos: Option<usize> = None;
    let mut html_first_pos: Option<usize> = None;
    let mut item_index = 0usize;

    for hval in headers.get_all(header::ACCEPT) {
        let Ok(s) = hval.to_str() else {
            continue;
        };
        for item in s.split(',') {
            let item = item.trim();
            if item.is_empty() {
                continue;
            }
            let current_pos = item_index;
            item_index = item_index.saturating_add(1);

            let (mime, params) = match item.split_once(';') {
                Some((m, p)) => (m.trim().to_ascii_lowercase(), p),
                None => (item.trim().to_ascii_lowercase(), ""),
            };
            // Reason for fallback: HTTP Accept headers default to q=1.0 when q-value parameter is omitted or invalid per RFC 9110
            let q = parse_qvalue(params).unwrap_or(1.0);

            if mime == "text/markdown" || mime == "text/x-markdown" {
                if q > 0.0 && markdown_first_pos.is_none() {
                    markdown_first_pos = Some(current_pos);
                }
                markdown_q = Some(match markdown_q {
                    Some(curr) => curr.max(q),
                    None => q,
                });
            } else if mime == "text/html" {
                if q > 0.0 && html_first_pos.is_none() {
                    html_first_pos = Some(current_pos);
                }
                html_q = Some(match html_q {
                    Some(curr) => curr.max(q),
                    None => q,
                });
            }
        }
    }

    if let Some(mq) = markdown_q {
        if mq > 0.0 {
            return match html_q {
                Some(hq) => {
                    if (mq - hq).abs() <= f32::EPSILON {
                        match (markdown_first_pos, html_first_pos) {
                            (Some(mp), Some(hp)) => mp < hp,
                            _ => true,
                        }
                    } else {
                        mq > hq
                    }
                }
                None => true,
            };
        }
    }

    false
}

fn is_html_response(headers: &HeaderMap) -> bool {
    if let Some(ct) = headers.get(header::CONTENT_TYPE) {
        if let Ok(ct_str) = ct.to_str() {
            return ct_str
                .trim_start()
                .to_ascii_lowercase()
                .starts_with("text/html");
        }
    }
    false
}

fn ensure_vary_accept(headers: &mut HeaderMap) {
    let mut vary_has_accept = false;
    for vary_val in headers.get_all(header::VARY) {
        if let Ok(v) = vary_val.to_str() {
            if v.split(',')
                .any(|p| p.trim().eq_ignore_ascii_case("accept"))
            {
                vary_has_accept = true;
                break;
            }
        }
    }
    if !vary_has_accept {
        headers.append(header::VARY, HeaderValue::from_static("Accept"));
    }
}

fn build_markdown_response(
    status: StatusCode,
    original_headers: &HeaderMap,
    body: Vec<u8>,
) -> Response {
    // Reason for fallback: Response builder returns default response on the rare event of header/status failure.
    let mut response = Response::builder()
        .status(status)
        .body(axum::body::Body::from(body))
        .unwrap_or_else(|_| Response::default());

    let headers = response.headers_mut();
    for (key, value) in original_headers {
        if key != header::CONTENT_TYPE
            && key != header::CONTENT_LENGTH
            && key != header::CONTENT_ENCODING
            && key != header::ETAG
        {
            headers.append(key.clone(), value.clone());
        }
    }
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/markdown; charset=utf-8"),
    );
    ensure_vary_accept(headers);

    response
}

/// Middleware that negotiates Markdown representations for HTML endpoints.
pub async fn markdown_negotiation_middleware(
    req: axum::http::Request<axum::body::Body>,
    next: Next,
) -> Response {
    let is_head = req.method() == ::http::Method::HEAD;
    let markdown_requested = prefers_markdown(req.headers());
    let mut resp = next.run(req).await;

    if !is_html_response(resp.headers()) {
        return resp;
    }

    if !markdown_requested {
        ensure_vary_accept(resp.headers_mut());
        return resp;
    }

    if is_head {
        return build_markdown_response(
            resp.status(),
            resp.headers(),
            Vec::new(),
        );
    }

    if let Some(original_md) =
        resp.extensions().get::<crate::OriginalMarkdown>()
    {
        return build_markdown_response(
            resp.status(),
            resp.headers(),
            original_md.0.clone(),
        );
    }

    let (parts, body) = resp.into_parts();
    let body_bytes = match axum::body::to_bytes(body, MAX_HTML_BODY_BYTES).await
    {
        Ok(bytes) => bytes,
        Err(e) => {
            warn_fmt!(
                "Failed reading HTML response body for Markdown negotiation: {e}"
            );
            // Reason for fallback: Response builder produces default response if empty body cannot be constructed.
            return Response::builder()
                .status(parts.status)
                .body(axum::body::Body::empty())
                .unwrap_or_default();
        }
    };

    let md_bytes = match html2md(body_bytes.to_vec()) {
        Ok(md) => md,
        Err(e) => {
            warn_fmt!(
                "Failed converting HTML to Markdown in negotiation middleware: {e}"
            );
            body_bytes.to_vec()
        }
    };

    build_markdown_response(parts.status, &parts.headers, md_bytes)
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
    use axum::body::Body;
    use axum::http::Request;
    use axum::response::Html;
    use axum::response::IntoResponse;
    use axum::routing::get;
    use axum::{Router, middleware};
    use tower::ServiceExt;

    #[crate::ctb_test]
    fn test_prefers_markdown_cases() {
        let mut h = HeaderMap::new();
        assert!(!prefers_markdown(&h));

        h.insert(
            header::ACCEPT,
            HeaderValue::from_static("text/html,application/xhtml+xml"),
        );
        assert!(!prefers_markdown(&h));

        h.insert(header::ACCEPT, HeaderValue::from_static("text/markdown"));
        assert!(prefers_markdown(&h));

        h.insert(header::ACCEPT, HeaderValue::from_static("text/x-markdown"));
        assert!(prefers_markdown(&h));

        h.insert(
            header::ACCEPT,
            HeaderValue::from_static("text/markdown;q=0.9, text/html;q=0.8"),
        );
        assert!(prefers_markdown(&h));

        h.insert(
            header::ACCEPT,
            HeaderValue::from_static("text/html;q=1.0, text/markdown;q=0.5"),
        );
        assert!(!prefers_markdown(&h));

        h.insert(
            header::ACCEPT,
            HeaderValue::from_static("text/markdown;q=0.0"),
        );
        assert!(!prefers_markdown(&h));

        h.insert(
            header::ACCEPT,
            HeaderValue::from_static("text/markdown, text/html"),
        );
        assert!(prefers_markdown(&h));

        h.insert(
            header::ACCEPT,
            HeaderValue::from_static("text/html, text/markdown"),
        );
        assert!(!prefers_markdown(&h));
    }

    async fn html_endpoint() -> Html<&'static str> {
        Html(
            "<h1>Title</h1><p>Paragraph with <a href=\"https://example.com\">link</a>.</p>",
        )
    }

    async fn md_origin_endpoint() -> Response {
        let mut resp =
            Html("<h1>Privacy Policy</h1><p>Rendered HTML</p>").into_response();
        resp.extensions_mut().insert(crate::OriginalMarkdown(
            b"# Privacy Policy\n\nOriginal MD".to_vec(),
        ));
        resp
    }

    async fn json_endpoint() -> Response {
        (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "application/json")],
            r#"{"status":"ok"}"#,
        )
            .into_response()
    }

    fn test_app() -> Router {
        Router::new()
            .route("/page", get(html_endpoint))
            .route("/privacy", get(md_origin_endpoint))
            .route("/api", get(json_endpoint))
            .layer(middleware::from_fn(markdown_negotiation_middleware))
    }

    #[crate::ctb_test("tokio")]
    async fn test_html_request_returns_html() {
        let app = test_app();
        let req = Request::builder()
            .uri("/page")
            .header(header::ACCEPT, "text/html")
            .body(Body::empty())
            .unwrap();

        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        assert_eq!(
            resp.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/html; charset=utf-8"
        );
        assert!(
            resp.headers()
                .get_all(header::VARY)
                .iter()
                .any(|v| v.to_str().unwrap().contains("Accept")),
            "HTML responses must carry Vary: Accept so CDNs do not serve cached HTML to text/markdown clients"
        );
        let body = axum::body::to_bytes(resp.into_body(), 1024).await.unwrap();
        let text = String::from_utf8(body.to_vec()).unwrap();
        assert!(text.contains("<h1>Title</h1>"));
    }

    #[crate::ctb_test("tokio")]
    async fn test_markdown_request_converts_html() {
        let app = test_app();
        let req = Request::builder()
            .uri("/page")
            .header(header::ACCEPT, "text/markdown")
            .body(Body::empty())
            .unwrap();

        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        assert_eq!(
            resp.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/markdown; charset=utf-8"
        );
        assert!(
            resp.headers()
                .get(header::VARY)
                .unwrap()
                .to_str()
                .unwrap()
                .contains("Accept")
        );
        let body = axum::body::to_bytes(resp.into_body(), 1024).await.unwrap();
        let text = String::from_utf8(body.to_vec()).unwrap();
        assert!(text.contains("# Title"));
        assert!(text.contains("[link](https://example.com)"));
    }

    #[crate::ctb_test("tokio")]
    async fn test_markdown_request_reuses_original_markdown() {
        let app = test_app();
        let req = Request::builder()
            .uri("/privacy")
            .header(header::ACCEPT, "text/markdown")
            .body(Body::empty())
            .unwrap();

        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        assert_eq!(
            resp.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/markdown; charset=utf-8"
        );
        let body = axum::body::to_bytes(resp.into_body(), 1024).await.unwrap();
        let text = String::from_utf8(body.to_vec()).unwrap();
        assert_eq!(text, "# Privacy Policy\n\nOriginal MD");
    }

    #[crate::ctb_test("tokio")]
    async fn test_non_html_response_not_modified() {
        let app = test_app();
        let req = Request::builder()
            .uri("/api")
            .header(header::ACCEPT, "text/markdown")
            .body(Body::empty())
            .unwrap();

        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        assert_eq!(
            resp.headers().get(header::CONTENT_TYPE).unwrap(),
            "application/json"
        );
        let body = axum::body::to_bytes(resp.into_body(), 1024).await.unwrap();
        let text = String::from_utf8(body.to_vec()).unwrap();
        assert_eq!(text, r#"{"status":"ok"}"#);
    }

    #[crate::ctb_test("tokio")]
    async fn test_full_router_markdown_negotiation_with_compression_and_vary() {
        use std::io::Read as _;

        let test_app = crate::test_helpers::TestApp::default();

        // 1. Normal browser GET / with Accept: text/html must include Vary: Accept.
        let html_req = Request::builder()
            .uri("/")
            .header(header::ACCEPT, "text/html,application/xhtml+xml")
            .body(Body::empty())
            .unwrap();
        let html_resp = test_app.app.clone().oneshot(html_req).await.unwrap();
        assert_eq!(html_resp.status(), StatusCode::OK);
        assert_eq!(
            html_resp.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/html; charset=utf-8"
        );
        assert!(
            html_resp.headers().get_all(header::VARY).iter().any(|v| {
                v.to_str().unwrap().split(',').any(|p| {
                    p.trim().eq_ignore_ascii_case("accept")
                })
            }),
            "GET / HTML response must advertise Vary: Accept"
        );

        // 2. Cloudflare / AI agent GET / with Accept: text/markdown AND Accept-Encoding: gzip.
        let md_req = Request::builder()
            .uri("/")
            .header(header::ACCEPT, "text/markdown")
            .header(header::ACCEPT_ENCODING, "gzip")
            .body(Body::empty())
            .unwrap();
        let md_resp = test_app.app.clone().oneshot(md_req).await.unwrap();
        assert_eq!(md_resp.status(), StatusCode::OK);
        assert_eq!(
            md_resp.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/markdown; charset=utf-8"
        );
        assert_eq!(
            md_resp.headers().get(header::CONTENT_ENCODING).unwrap(),
            "gzip"
        );
        assert!(
            md_resp.headers().get_all(header::VARY).iter().any(|v| {
                v.to_str().unwrap().split(',').any(|p| {
                    p.trim().eq_ignore_ascii_case("accept")
                })
            }),
            "GET / Markdown response must advertise Vary: Accept"
        );
        let compressed_index =
            axum::body::to_bytes(md_resp.into_body(), MAX_HTML_BODY_BYTES)
                .await
                .unwrap();
        let mut decoded_index = String::new();
        flate2::read::GzDecoder::new(compressed_index.as_ref())
            .read_to_string(&mut decoded_index)
            .expect("gzip body on GET / must decompress to valid UTF-8 Markdown");
        assert!(
            decoded_index.contains(&format!("# {}", branding::application_name())),
            "Expected top-level Markdown heading in GET / response, got:\n{decoded_index}"
        );
        assert!(!decoded_index.contains("<!DOCTYPE html>"));
        assert!(!decoded_index.contains("Open in new window"));

        // 3. Markdown-origin endpoint (/privacy-policy) with Accept: text/markdown + gzip
        // must substitute $SiteName and compress cleanly without double/mismatched encoding.
        let priv_req = Request::builder()
            .uri("/privacy-policy")
            .header(header::ACCEPT, "text/markdown")
            .header(header::ACCEPT_ENCODING, "gzip")
            .body(Body::empty())
            .unwrap();
        let priv_resp = test_app.app.clone().oneshot(priv_req).await.unwrap();
        assert_eq!(priv_resp.status(), StatusCode::OK);
        assert_eq!(
            priv_resp.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/markdown; charset=utf-8"
        );
        assert_eq!(
            priv_resp.headers().get(header::CONTENT_ENCODING).unwrap(),
            "gzip"
        );
        let compressed_priv =
            axum::body::to_bytes(priv_resp.into_body(), MAX_HTML_BODY_BYTES)
                .await
                .unwrap();
        let mut decoded_priv = String::new();
        flate2::read::GzDecoder::new(compressed_priv.as_ref())
            .read_to_string(&mut decoded_priv)
            .expect("gzip body on /privacy-policy must decompress to valid UTF-8 Markdown");
        assert!(!decoded_priv.contains("$SiteName"));
        assert!(decoded_priv.contains(branding::application_name()));
    }
}
