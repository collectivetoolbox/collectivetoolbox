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

//! Controller for static assets and other routes shared between the app and the
//! general web site.
use crate::utilities::*;

use anyhow::anyhow;
use axum::{
    body::Body,
    extract::{Path, State},
    http::{HeaderMap, HeaderValue, StatusCode, Uri, header},
    response::{IntoResponse, Response},
};
use mime_guess;
use std::borrow::Cow;
use std::path::PathBuf;

use crate::respond_markdown_unsafe;
use crate::{AppState, RequestState, error_400, error_404, render_view};
use ctb_build_info::build_info;
use ctb_installer::chunking::{
    compute_sha256_hex, read_chunk_from_directory_compressed,
};
use ctb_installer::manifest::{FileEntry, ReleaseManifest};
use ctb_storage::get_asset;

fn add_redirect_headers(resp: &mut Response) {
    resp.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("no-store, no-cache, must-revalidate"),
    );
    resp.headers_mut().insert(
        header::VARY,
        HeaderValue::from_static("X-CollectiveToolbox-IsJsRequest"),
    );
}

/// Build a JSON redirect response with X-CollectiveToolbox-IsJsRedirect header.
fn json_redirect_response(location: &str) -> Response {
    let mut resp = Response::new(Body::from(
        serde_json::json!({ "url": location }).to_string(),
    ));
    resp.headers_mut().insert(
        "X-CollectiveToolbox-IsJsRedirect",
        HeaderValue::from_static("true"),
    );
    resp.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    *resp.status_mut() = axum::http::StatusCode::OK;
    add_redirect_headers(&mut resp);
    resp
}

/// Redirect helper for 307 (Temporary Redirect, preserves method).
/// If X-CollectiveToolbox-IsJsRequest header is present, returns JSON with
/// target URL and X-CollectiveToolbox-IsJsRedirect response header.
pub fn redirect_temporary_preserve_method(
    is_js_req: bool,
    location: &str,
) -> Response {
    let mut resp = if is_js_req {
        json_redirect_response(location)
    } else {
        axum::response::Redirect::temporary(location).into_response()
    };
    add_redirect_headers(&mut resp);
    resp
}

/// Redirect helper for 303 (See Other, changes POST to GET).
/// If X-CollectiveToolbox-IsJsRequest header is present, returns JSON with
/// target URL and X-CollectiveToolbox-IsJsRedirect response header.
pub fn redirect_temporary(is_js_req: bool, location: &str) -> Response {
    let mut resp = if is_js_req {
        json_redirect_response(location)
    } else {
        axum::response::Redirect::to(location).into_response()
    };
    add_redirect_headers(&mut resp);
    resp
}

/// Redirect helper for 308 (Permanent Redirect, preserves method).
/// If X-CollectiveToolbox-IsJsRequest header is present, returns JSON with
/// target URL and X-CollectiveToolbox-IsJsRedirect response header.
pub fn redirect_permanent(is_js_req: bool, location: &str) -> Response {
    let mut resp = if is_js_req {
        json_redirect_response(location)
    } else {
        axum::response::Redirect::permanent(location).into_response()
    };
    add_redirect_headers(&mut resp);
    resp
}

pub async fn get_app_css(
    State(state): State<AppState>,
    req: RequestState,
) -> Response {
    match render_view(
        &state.hbs,
        "encre_css".to_string(),
        &req,
        &json_value!({}),
    ) {
        Ok(css) => {
            let mut resp = Response::new(Body::from(css));
            resp.headers_mut().insert(
                header::CONTENT_TYPE,
                HeaderValue::from_static("text/css"),
            );
            resp
        }
        Err(e) => error_400(&state, &req, e),
    }
}

pub async fn get_installer_linux_x64(
    State(state): State<AppState>,
    req: RequestState,
    headers: HeaderMap,
) -> Response {
    serve_latest_installer_release(&state, &req, &headers, "linux-x64").await
}

pub async fn get_installer_linux_x86(
    State(state): State<AppState>,
    req: RequestState,
    headers: HeaderMap,
) -> Response {
    serve_latest_installer_release(&state, &req, &headers, "linux-x86").await
}

pub async fn get_installer_windows_x64(
    State(state): State<AppState>,
    req: RequestState,
    headers: HeaderMap,
) -> Response {
    serve_latest_installer_release(&state, &req, &headers, "windows-x64").await
}

pub async fn get_installer_freebsd_x64(
    State(state): State<AppState>,
    req: RequestState,
    headers: HeaderMap,
) -> Response {
    serve_latest_installer_release(&state, &req, &headers, "freebsd-x64").await
}

pub async fn get_installer_mac_x64(
    State(state): State<AppState>,
    req: RequestState,
    headers: HeaderMap,
) -> Response {
    serve_latest_installer_release(&state, &req, &headers, "mac-x64").await
}

pub async fn get_installer_mac_x86(
    State(state): State<AppState>,
    req: RequestState,
    headers: HeaderMap,
) -> Response {
    serve_latest_installer_release(&state, &req, &headers, "mac-x86").await
}

pub async fn get_installer_mac_x86_dtk(
    State(state): State<AppState>,
    req: RequestState,
    headers: HeaderMap,
) -> Response {
    serve_latest_installer_release(&state, &req, &headers, "mac-x86-dtk").await
}

pub async fn get_installer_mac_ppc(
    State(state): State<AppState>,
    req: RequestState,
    headers: HeaderMap,
) -> Response {
    serve_latest_installer_release(&state, &req, &headers, "mac-ppc").await
}

pub async fn get_installer_mac_arm64(
    State(state): State<AppState>,
    req: RequestState,
    headers: HeaderMap,
) -> Response {
    serve_latest_installer_release(&state, &req, &headers, "mac-arm64").await
}

fn get_releases_dir(storage_dir_override: &Option<PathBuf>) -> Result<PathBuf> {
    let base = if let Some(path) = storage_dir_override {
        path.clone()
    } else {
        ctb_utilities::storage::get_storage_dir()?
    };
    Ok(base.join("releases"))
}

fn get_release_chunks_dir(
    storage_dir_override: &Option<PathBuf>,
) -> Result<PathBuf> {
    Ok(get_releases_dir(storage_dir_override)?.join("bh"))
}

fn load_latest_release_manifest(
    storage_dir_override: &Option<PathBuf>,
    platform: &str,
) -> Result<ReleaseManifest> {
    let manifest_path = get_releases_dir(storage_dir_override)?
        .join(format!("ctb-{platform}-latest.json"));
    let manifest_text =
        std::fs::read_to_string(&manifest_path).with_context(|| {
            format!(
                "Failed to read release manifest {}",
                manifest_path.display()
            )
        })?;
    serde_json::from_str(&manifest_text).with_context(|| {
        format!(
            "Failed to parse release manifest {}",
            manifest_path.display()
        )
    })
}

fn find_release_file<'a>(
    manifest: &'a ReleaseManifest,
    install_path: &str,
) -> Result<&'a FileEntry> {
    manifest
        .files
        .iter()
        .find(|entry| entry.path == install_path)
        .ok_or_else(|| {
            anyhow!("Release file not found in manifest: {install_path}")
        })
}

fn stream_gzip_release_entry_to_file(
    storage_dir_override: &Option<PathBuf>,
    entry: &FileEntry,
    output_path: &std::path::Path,
) -> Result<()> {
    use flate2::Compression;
    use flate2::GzBuilder;
    use std::io::{BufWriter, Write};

    let chunks_dir = get_release_chunks_dir(storage_dir_override)?;
    let mut sorted_chunks = entry.chunks.clone();
    sorted_chunks.sort_by_key(|c| c.offset);

    let file = std::fs::File::create(output_path)?;
    let mut encoder = GzBuilder::new()
        .mtime(0)
        .write(BufWriter::new(file), Compression::best());
    let mut expected_offset = 0u64;

    for info in &sorted_chunks {
        ensure!(
            info.offset == expected_offset,
            "Non-contiguous chunk offset for {}: expected {expected_offset}, got {}",
            entry.path,
            info.offset
        );
        let chunk = read_chunk_from_directory_compressed(
            &info.hash,
            &chunks_dir,
            info.offset,
        )?;
        let expected_len = usize::try_from(info.length)
            .context("Chunk length exceeds usize range")?;
        ensure!(
            chunk.data.len() == expected_len,
            "Chunk length mismatch for {}: expected {}, got {}",
            info.hash,
            info.length,
            chunk.data.len()
        );
        encoder.write_all(&chunk.data)?;
        expected_offset = expected_offset
            .checked_add(info.length)
            .context("Chunk range overflow while streaming gzip archive")?;
    }

    ensure!(
        expected_offset == entry.file_size,
        "Assembled size mismatch for {}: expected {}, got {expected_offset}",
        entry.path,
        entry.file_size
    );

    let mut writer = encoder.finish()?;
    writer.flush()?;
    Ok(())
}

fn prune_superseded_source_cache_files(
    cache_dir: &std::path::Path,
    active_filename: &str,
) {
    let prefix = if active_filename.starts_with("ctoolbox-src-") {
        Some("ctoolbox-src-")
    } else if active_filename.starts_with("ctoolbox-dependencies-") {
        Some("ctoolbox-dependencies-")
    } else {
        None
    };
    let Some(prefix) = prefix else {
        return;
    };
    let Ok(entries) = std::fs::read_dir(cache_dir) else {
        return;
    };
    for dir_entry in entries.flatten() {
        let path = dir_entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if name.starts_with(prefix)
            && name.ends_with(".tar.gz")
            && name != active_filename
        {
            let _ = std::fs::remove_file(&path);
        }
    }
}

async fn serve_manifest_file(
    state: &AppState,
    req: &RequestState,
    headers: &HeaderMap,
    platform: &str,
    file_name: &str,
    download_file_name: &str,
    download_mime_type: &str,
    fallback_url: &str,
    archive_gzip: bool,
) -> Response {
    use futures::SinkExt;
    use tokio::io::{AsyncReadExt, AsyncSeekExt};
    use tokio_util::io::ReaderStream;

    let platform_owned = platform.to_string();
    let filename_owned = file_name.to_string();
    let storage_override = state.storage_dir_override.clone();

    if !archive_gzip {
        // Stream raw manifest files (such as /installer-*) directly from bh/
        // chunks without writing duplicate copies into downloads_cache.
        let lookup_storage = storage_override.clone();
        let lookup_platform = platform_owned.clone();
        let lookup_filename = filename_owned.clone();

        let entry_res = tokio::task::spawn_blocking(
            move || -> Result<(FileEntry, PathBuf)> {
                let manifest = load_latest_release_manifest(
                    &lookup_storage,
                    &lookup_platform,
                )?;
                let entry = find_release_file(&manifest, &lookup_filename)
                    .or_else(|_| {
                        if lookup_filename == "ctoolbox-installer.exe" {
                            find_release_file(&manifest, "ctoolbox-installer")
                        } else {
                            bail!(
                                "Release file not found in manifest: {lookup_filename}"
                            )
                        }
                    })?
                    .clone();
                let chunks_dir = get_release_chunks_dir(&lookup_storage)?;
                Ok((entry, chunks_dir))
            },
        )
        .await;

        let (entry, chunks_dir) = match entry_res {
            Ok(Ok(pair)) => pair,
            Ok(Err(error)) => {
                return if environment::is_official_public_website() {
                    error_404(state, req, error)
                } else {
                    redirect_temporary(req.is_js_request, fallback_url)
                };
            }
            Err(error) => return error_400(state, req, anyhow!(error)),
        };

        let total_size = entry.file_size;
        let range = crate::controllers::releases::parse_range_header(
            headers, total_size,
        );
        // Reason for fallback: full download without Range header streams [0, total_size)
        let (stream_start, stream_end) = range.unwrap_or((0, total_size));
        let content_length = stream_end.saturating_sub(stream_start);

        let (mut tx, rx) =
            futures::channel::mpsc::channel::<std::io::Result<bytes::Bytes>>(4);
        tokio::task::spawn_blocking(move || {
            let mut sorted_chunks = entry.chunks;
            sorted_chunks.sort_by_key(|c| c.offset);

            for info in &sorted_chunks {
                let chunk_start = info.offset;
                let chunk_end = chunk_start.saturating_add(info.length);
                if chunk_end <= stream_start {
                    continue;
                }
                if chunk_start >= stream_end {
                    break;
                }

                match read_chunk_from_directory_compressed(
                    &info.hash,
                    &chunks_dir,
                    info.offset,
                ) {
                    Ok(chunk) => {
                        let rel_start =
                            stream_start.saturating_sub(chunk_start);
                        let rel_end = stream_end
                            .min(chunk_end)
                            .saturating_sub(chunk_start);
                        let Ok(s) = usize::try_from(rel_start) else {
                            let _ = futures::executor::block_on(tx.send(Err(
                                std::io::Error::other("Chunk slice overflow"),
                            )));
                            break;
                        };
                        let Ok(e) = usize::try_from(rel_end) else {
                            let _ = futures::executor::block_on(tx.send(Err(
                                std::io::Error::other("Chunk slice overflow"),
                            )));
                            break;
                        };
                        let Some(slice) = chunk.data.get(s..e) else {
                            let _ = futures::executor::block_on(tx.send(Err(
                                std::io::Error::other(
                                    "Chunk data shorter than manifest length",
                                ),
                            )));
                            break;
                        };
                        if futures::executor::block_on(
                            tx.send(Ok(bytes::Bytes::copy_from_slice(slice))),
                        )
                        .is_err()
                        {
                            break;
                        }
                    }
                    Err(err) => {
                        let _ =
                            futures::executor::block_on(tx.send(Err(
                                std::io::Error::other(err.to_string()),
                            )));
                        break;
                    }
                }
            }
        });

        let body = Body::new(SizedStreamBody {
            stream: rx,
            size: content_length,
        });
        let mut resp = Response::new(body);
        if let Some((start, end)) = range {
            *resp.status_mut() = StatusCode::PARTIAL_CONTENT;
            let range_str =
                format!("bytes {start}-{}/{total_size}", end.saturating_sub(1));
            if let Ok(range_val) = HeaderValue::from_str(&range_str) {
                resp.headers_mut().insert(header::CONTENT_RANGE, range_val);
            }
        }

        let headers_mut = resp.headers_mut();
        headers_mut.insert(
            header::CONTENT_TYPE,
            // Reason for fallback: invalid MIME type header string defaults to application/octet-stream
            HeaderValue::from_str(download_mime_type).unwrap_or_else(|_| {
                HeaderValue::from_static("application/octet-stream")
            }),
        );
        headers_mut
            .insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
        if let Ok(len_val) = HeaderValue::from_str(&content_length.to_string())
        {
            headers_mut.insert(header::CONTENT_LENGTH, len_val);
        }
        if let Ok(disposition) = HeaderValue::from_str(&format!(
            "attachment; filename=\"{download_file_name}\""
        )) {
            headers_mut.insert(header::CONTENT_DISPOSITION, disposition);
        }
        headers_mut.insert(
            header::SET_COOKIE,
            HeaderValue::from_static(
                "ctb_download_started=1; Path=/; SameSite=Lax",
            ),
        );
        return resp;
    }

    // 1. Get cache file path for deterministic .tar.gz source archives
    let releases_dir = match get_releases_dir(&storage_override) {
        Ok(d) => d,
        Err(e) => return error_400(state, req, e),
    };
    let cache_dir = if storage_override.is_some() {
        releases_dir.join("downloads_cache")
    } else {
        match ctb_utilities::storage::get_cache_dir() {
            Ok(d) => d.join("downloads_cache"),
            Err(e) => return error_400(state, req, e),
        }
    };
    let cached_file_path = cache_dir.join(download_file_name);

    // 2. Coordinate concurrent generation
    let filename_string = download_file_name.to_string();
    let mut is_generator = false;

    loop {
        if cached_file_path.exists() {
            break;
        }

        let mut generating = state.generating_downloads.lock().await;
        if cached_file_path.exists() {
            break;
        }

        if generating.contains(&filename_string) {
            // Someone else is generating it, drop lock and wait
            drop(generating);
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        } else {
            // We are the generator!
            generating.insert(filename_string.clone());
            is_generator = true;
            break;
        }
    }

    if is_generator {
        let storage_override = storage_override.clone();
        let platform_owned = platform_owned.clone();
        let filename_owned = filename_owned.clone();
        let cached_file_path_clone = cached_file_path.clone();
        let active_download_name = filename_string.clone();
        let cache_dir_clone = cache_dir.clone();

        let generate_res =
            tokio::task::spawn_blocking(move || -> Result<()> {
                let manifest = load_latest_release_manifest(
                    &storage_override,
                    &platform_owned,
                )?;
                let archive_entry =
                    find_release_file(&manifest, &filename_owned)?;

                let temp_file_path =
                    cached_file_path_clone.with_extension("tmp");
                if let Some(parent) = temp_file_path.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                stream_gzip_release_entry_to_file(
                    &storage_override,
                    archive_entry,
                    &temp_file_path,
                )?;
                std::fs::rename(&temp_file_path, &cached_file_path_clone)?;
                prune_superseded_source_cache_files(
                    &cache_dir_clone,
                    &active_download_name,
                );
                Ok(())
            })
            .await;

        // Clean up from the generating set
        let mut generating = state.generating_downloads.lock().await;
        generating.remove(&filename_string);
        drop(generating);

        match generate_res {
            Ok(Ok(())) => {}
            Ok(Err(error)) => {
                return if environment::is_official_public_website() {
                    error_404(state, req, error)
                } else {
                    redirect_temporary(req.is_js_request, fallback_url)
                };
            }
            Err(error) => return error_400(state, req, anyhow!(error)),
        }
    }

    // 3. Serve the cached file
    let file = match tokio::fs::File::open(&cached_file_path).await {
        Ok(f) => f,
        Err(e) => {
            return error_400(
                state,
                req,
                anyhow!("Failed to open cached download file: {e}"),
            );
        }
    };
    let metadata = match file.metadata().await {
        Ok(m) => m,
        Err(e) => {
            return error_400(
                state,
                req,
                anyhow!("Failed to read cached download metadata: {e}"),
            );
        }
    };
    let total_size = metadata.len();

    let range =
        crate::controllers::releases::parse_range_header(headers, total_size);

    if let Some((start, end)) = range {
        // Range request / Partial content
        let mut file = file;
        if let Err(e) = file.seek(std::io::SeekFrom::Start(start)).await {
            return error_400(
                state,
                req,
                anyhow!("Failed to seek cached file: {e}"),
            );
        }
        let content_length = end.saturating_sub(start);
        let stream = ReaderStream::new(file.take(content_length));
        let body = Body::new(SizedStreamBody {
            stream,
            size: content_length,
        });

        let mut resp = Response::new(body);
        *resp.status_mut() = StatusCode::PARTIAL_CONTENT;

        let headers_mut = resp.headers_mut();
        headers_mut.insert(
            header::CONTENT_TYPE,
            // Reason for fallback: invalid MIME type header string defaults to application/octet-stream
            HeaderValue::from_str(download_mime_type).unwrap_or_else(|_| {
                HeaderValue::from_static("application/octet-stream")
            }),
        );
        headers_mut
            .insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));

        if let Ok(len_val) = HeaderValue::from_str(&content_length.to_string())
        {
            headers_mut.insert(header::CONTENT_LENGTH, len_val);
        }

        let range_str =
            format!("bytes {start}-{}/{total_size}", end.saturating_sub(1));
        if let Ok(range_val) = HeaderValue::from_str(&range_str) {
            headers_mut.insert(header::CONTENT_RANGE, range_val);
        }

        if let Ok(disposition) = HeaderValue::from_str(&format!(
            "attachment; filename=\"{download_file_name}\""
        )) {
            headers_mut.insert(header::CONTENT_DISPOSITION, disposition);
        }
        headers_mut.insert(
            header::SET_COOKIE,
            HeaderValue::from_static(
                "ctb_download_started=1; Path=/; SameSite=Lax",
            ),
        );
        resp
    } else {
        // Full response (200 OK)
        let stream = ReaderStream::new(file);
        let body = Body::new(SizedStreamBody {
            stream,
            size: total_size,
        });

        let mut resp = Response::new(body);
        let headers_mut = resp.headers_mut();
        headers_mut.insert(
            header::CONTENT_TYPE,
            // Reason for fallback: invalid MIME type header string defaults to application/octet-stream
            HeaderValue::from_str(download_mime_type).unwrap_or_else(|_| {
                HeaderValue::from_static("application/octet-stream")
            }),
        );
        headers_mut
            .insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));

        if let Ok(len_val) = HeaderValue::from_str(&total_size.to_string()) {
            headers_mut.insert(header::CONTENT_LENGTH, len_val);
        }
        if let Ok(disposition) = HeaderValue::from_str(&format!(
            "attachment; filename=\"{download_file_name}\""
        )) {
            headers_mut.insert(header::CONTENT_DISPOSITION, disposition);
        }
        headers_mut.insert(
            header::SET_COOKIE,
            HeaderValue::from_static(
                "ctb_download_started=1; Path=/; SameSite=Lax",
            ),
        );
        resp
    }
}

#[pin_project::pin_project]
pub(crate) struct SizedStreamBody<S> {
    #[pin]
    pub(crate) stream: S,
    pub(crate) size: u64,
}

impl<S, T, E> http_body::Body for SizedStreamBody<S>
where
    S: futures::Stream<Item = Result<T, E>>,
    T: bytes::Buf,
{
    type Data = T;
    type Error = E;

    fn poll_frame(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<
        Option<Result<http_body::Frame<Self::Data>, Self::Error>>,
    > {
        let this = self.project();
        match this.stream.poll_next(cx) {
            std::task::Poll::Ready(Some(Ok(buf))) => {
                std::task::Poll::Ready(Some(Ok(http_body::Frame::data(buf))))
            }
            std::task::Poll::Ready(Some(Err(err))) => {
                std::task::Poll::Ready(Some(Err(err)))
            }
            std::task::Poll::Ready(None) => std::task::Poll::Ready(None),
            std::task::Poll::Pending => std::task::Poll::Pending,
        }
    }

    fn size_hint(&self) -> http_body::SizeHint {
        http_body::SizeHint::with_exact(self.size)
    }
}

async fn serve_latest_installer_release(
    state: &AppState,
    req: &RequestState,
    headers: &HeaderMap,
    platform: &str,
) -> Response {
    let fallback_url = format!("{}/installer-{platform}", default_url());
    let (manifest_file_name, download_file_name, mime_type) =
        if platform == "windows-x64" {
            (
                "ctoolbox-installer.exe",
                format!("ctoolbox-installer-{platform}.exe"),
                "application/vnd.microsoft.portable-executable",
            )
        } else {
            (
                "ctoolbox-installer",
                format!("ctoolbox-installer-{platform}.bin"),
                "application/x-executable",
            )
        };
    serve_manifest_file(
        state,
        req,
        headers,
        platform,
        manifest_file_name,
        &download_file_name,
        mime_type,
        fallback_url.as_str(),
        false, // archive_gzip
    )
    .await
}

pub async fn get_src_zip_redirect(
    State(state): State<AppState>,
    req: RequestState,
) -> Response {
    let _ = state;
    redirect_permanent(req.is_js_request, "/src.tar.gz")
}

pub async fn get_dependencies_zip_redirect(
    State(state): State<AppState>,
    req: RequestState,
) -> Response {
    let _ = state;
    redirect_permanent(req.is_js_request, "/dependencies.tar.gz")
}

pub async fn get_src_tar_gz(
    State(state): State<AppState>,
    req: RequestState,
) -> Response {
    let _ = state;
    let build_info = build_info();
    let version = build_info.version;
    let commit = build_info.commit;

    let target =
        format!("/releases/src/ctoolbox-src-{version}-{commit}.tar.gz");
    redirect_temporary(req.is_js_request, &target)
}

pub async fn get_dependencies_tar_gz(
    State(state): State<AppState>,
    req: RequestState,
) -> Response {
    let _ = state;
    let build_info = build_info();
    let version = build_info.version;
    let commit = build_info.commit;

    let target = format!(
        "/releases/src/ctoolbox-dependencies-{version}-{commit}.tar.gz"
    );
    redirect_temporary(req.is_js_request, &target)
}

pub async fn get_versioned_release_source(
    State(state): State<AppState>,
    req: RequestState,
    headers: HeaderMap,
    Path(filename): Path<String>,
) -> Response {
    if !(filename.starts_with("ctoolbox-src-")
        || filename.starts_with("ctoolbox-dependencies-"))
        || !filename.ends_with(".tar.gz")
    {
        return error_400(&state, &req, anyhow!("Invalid filename format"));
    }

    if filename.contains("..")
        || filename.contains('/')
        || filename.contains('\\')
    {
        return error_400(&state, &req, anyhow!("Invalid path characters"));
    }

    let original_filename = match filename.strip_suffix(".gz") {
        Some(s) => s.to_string(),
        None => return error_400(&state, &req, anyhow!("Invalid extension")),
    };

    let fallback_url = format!("{}/releases/src/{filename}", default_url());

    serve_manifest_file(
        &state,
        &req,
        &headers,
        "linux-x64",
        &original_filename,
        &filename,
        "application/gzip",
        &fallback_url,
        true, // archive_gzip
    )
    .await
}

pub async fn get_doc_index(
    State(_state): State<AppState>,
    req: RequestState,
) -> Response {
    let target = if req.is_embedded {
        "/docs/index.md?embed=1"
    } else {
        "/docs/index.md"
    };
    redirect_temporary(req.is_js_request, target)
}

pub async fn get_doc_page(
    State(state): State<AppState>,
    req: RequestState,
    path: axum::extract::Path<String>,
) -> Response {
    let path = path.as_str().trim_start_matches('/');

    if path == "lib" || path == "lib/" {
        // Redirect /docs/lib to the library docs index.html
        // No need for ?embed=1 on this one since it's generated documentation that doesn't go through the usual UI template.
        let target = "/docs/lib/ctoolbox/index.html";
        return redirect_temporary(req.is_js_request, target);
    }

    if path == "rust" || path.starts_with("rust/") {
        // The API got reorganized, so just discard the path since they'd 404 anyway.
        return redirect_permanent(req.is_js_request, "/docs/lib");
    }

    if path == "cli" || path == "cli/" {
        let target = if req.is_embedded {
            "/docs/cli/commands.md?embed=1"
        } else {
            "/docs/cli/commands.md"
        };
        return redirect_temporary(req.is_js_request, target);
    }

    if path == "cli/commands.md" {
        return respond_markdown_unsafe(
            &state,
            req,
            "/docs/cli/commands.generated.md",
        );
    }

    if path.ends_with(".md") && !path.starts_with("lib/") {
        // For markdown docs, we can render them on the fly.
        // Content embedded as assets should be safe
        return respond_markdown_unsafe(
            &state,
            req,
            format!("/docs/{path}").as_str(),
        );
    }

    asset_or_404(&state, req, format!("/docs/{path}").as_str())
}

pub async fn static_or_404(
    State(state): State<AppState>,
    req: RequestState,
    uri: Uri,
) -> Response {
    asset_or_404(&state, req, uri.path())
}

fn asset_or_404(state: &AppState, req: RequestState, path: &str) -> Response {
    let path = path.trim_start_matches('/');

    // Try serving conditionally branded asset
    let asset_dir = if branding::is_branded_build() {
        "web/official-branding"
    } else {
        "web/generic-branding"
    };
    let mut asset = get_asset(format!("{asset_dir}/{path}").as_str());

    if asset.is_none() {
        // Try serving embedded asset
        asset = get_asset(path);
        if asset.is_none() {
            asset = get_asset(format!("web/{path}").as_str());
        }
        if asset.is_none() {
            if let Some(tail) = path
                .strip_prefix("vendor/v86_images/")
                .or_else(|| path.strip_prefix("v86_images/"))
            {
                asset = get_asset(format!("images/{tail}").as_str());
                #[cfg(test)]
                if asset.is_none()
                    && std::path::Path::new(tail)
                        .components()
                        .all(|c| matches!(c, std::path::Component::Normal(_)))
                {
                    // Reason for fallback: when v86_images.rsrc is omitted (e.g. in CI with CTB_SKIP_V86_RSRC=1 or test VMs),
                    // fallback to loading vendor images from disk for testing only.
                    let mut candidate_roots = vec![
                        std::path::PathBuf::from("vendor/v86_images"),
                        std::path::PathBuf::from("../../../vendor/v86_images"),
                        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                            .join("../../../vendor/v86_images"),
                    ];
                    if let Ok(exe_path) = std::env::current_exe() {
                        // Reason for fallback: if binary executable path cannot be canonicalized, inspect the raw current_exe path
                        let exe_path = std::fs::canonicalize(&exe_path)
                            .unwrap_or(exe_path);
                        if let Some(ws_root) = ctb_utilities::workspace_path_resolution::workspace_root_for_cargo_target_exe(&exe_path) {
                            candidate_roots.push(ws_root.join("vendor/v86_images"));
                        }
                    }
                    if let Ok(root) = std::env::var("CTB_HOST_WORKSPACE_ROOT") {
                        candidate_roots.push(
                            std::path::PathBuf::from(root)
                                .join("vendor/v86_images"),
                        );
                    }
                    if let Ok(root) = std::env::var("CTB_WIN_TEST_ROOT") {
                        candidate_roots.push(
                            std::path::PathBuf::from(root)
                                .join("vendor/v86_images"),
                        );
                    }
                    candidate_roots.push(std::path::PathBuf::from(
                        r"C:\workspaces\ctoolbox\vendor\v86_images",
                    ));
                    for root in candidate_roots {
                        let candidate = root.join(tail);
                        if let Ok(file) = std::fs::File::open(&candidate) {
                            let tokio_file = tokio::fs::File::from_std(file);
                            let stream =
                                tokio_util::io::ReaderStream::new(tokio_file);
                            let mime_guess =
                                mime_guess::from_path(tail).first();
                            let mime_guess_str: Cow<'static, str> =
                                match mime_guess {
                                    Some(mime) => Cow::Owned(
                                        mime.essence_str().to_string(),
                                    ),
                                    None => Cow::Borrowed(
                                        "application/octet-stream",
                                    ),
                                };

                            let mut resp =
                                Response::new(Body::from_stream(stream));
                            resp.headers_mut().insert(
                                header::CONTENT_TYPE,
                                // Reason for fallback: invalid MIME type header string defaults to application/octet-stream
                                HeaderValue::from_str(mime_guess_str.as_ref())
                                    .unwrap_or_else(|_| {
                                        HeaderValue::from_static(
                                            "application/octet-stream",
                                        )
                                    }),
                            );
                            return resp;
                        }
                    }
                }
            }
        }
    }

    if let Some(bytes) = asset {
        let bytes = wrap_js_asset_with_librejs_tags(path, bytes);
        let mime_guess = mime_guess::from_path(path).first();
        let mime_guess_str: Cow<'static, str> = match mime_guess {
            Some(mime) => Cow::Owned(mime.essence_str().to_string()),
            None => Cow::Borrowed("application/octet-stream"),
        };

        let mut resp = Response::new(Body::from(bytes));
        resp.headers_mut().insert(
            header::CONTENT_TYPE,
            // Reason for fallback: invalid MIME type header string defaults to application/octet-stream
            HeaderValue::from_str(mime_guess_str.as_ref()).unwrap_or_else(
                |_| HeaderValue::from_static("application/octet-stream"),
            ),
        );
        return resp;
    }

    // Otherwise render 404 page
    error_404(
        state,
        &req,
        format!("The requested URL '{path}' was not found."),
    )
}

/// Determine the LibreJS opening `@license` tag for vendored or build-generated
/// JavaScript assets that do not store LibreJS tags on disk.
fn librejs_opening_tag_for_asset_path(path: &str) -> Option<&'static str> {
    use ctb_build_support::license_consts::{
        JS_LIBREJS_AGPL_START, JS_LIBREJS_BSD_2_CLAUSE_START,
        JS_LIBREJS_EXPAT_START,
    };

    let is_js = std::path::Path::new(path)
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            ext.eq_ignore_ascii_case("js") || ext.eq_ignore_ascii_case("mjs")
        });
    if !is_js {
        return None;
    }

    let clean_path: String = path
        .split('/')
        .filter(|seg| !seg.is_empty())
        .collect::<Vec<_>>()
        .join("/");
    // Reason for fallback: asset URLs requested without a leading "web/" prefix (such as "/vendor/...") are already relative to the web root
    let web_rel = clean_path.strip_prefix("web/").unwrap_or(&clean_path);

    if web_rel.starts_with("vendor/coi-serviceworker/")
        || web_rel.starts_with("vendor/jquery/")
        || web_rel.starts_with("vendor/sync-message/")
        || web_rel.starts_with("vendor/worker-webrtc/")
        || clean_path.starts_with("docs/lib/static.files/")
    {
        Some(JS_LIBREJS_EXPAT_START)
    } else if web_rel.starts_with("vendor/v86/") {
        Some(JS_LIBREJS_BSD_2_CLAUSE_START)
    } else if clean_path.starts_with("docs/lib/")
        || web_rel.starts_with("lib/ctoolbox/")
    {
        Some(JS_LIBREJS_AGPL_START)
    } else {
        None
    }
}

/// Wrap vendored or build-generated JavaScript payloads with LibreJS
/// `@license` and `@license-end` comments on the fly when served over HTTP.
fn wrap_js_asset_with_librejs_tags(path: &str, bytes: Vec<u8>) -> Vec<u8> {
    use ctb_build_support::license_consts::JS_LIBREJS_END;

    let Some(opening_line) = librejs_opening_tag_for_asset_path(path) else {
        return bytes;
    };

    // Reason for fallback: JavaScript files without an optional UTF-8 BOM prefix use the full byte slice directly
    let body_without_bom =
        bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
    let trimmed = body_without_bom.trim_ascii_start();
    if trimmed.starts_with(b"// @license")
        || trimmed.starts_with(b"/* @license")
    {
        return bytes;
    }

    let mut out = Vec::with_capacity(
        opening_line
            .len()
            .saturating_add(body_without_bom.len())
            .saturating_add(JS_LIBREJS_END.len())
            .saturating_add(4),
    );
    out.extend_from_slice(opening_line.as_bytes());
    out.push(b'\n');
    out.extend_from_slice(body_without_bom);
    if !body_without_bom.ends_with(b"\n") {
        out.push(b'\n');
    }
    out.push(b'\n');
    out.extend_from_slice(JS_LIBREJS_END.as_bytes());
    out.push(b'\n');
    out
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

    use crate::test_helpers::{
        TestApp, body_to_text, test_get_no_login, test_get_no_login_json,
        test_get_redirect_no_login,
    };
    use crate::utilities::{
        assert_string_contains, assert_string_not_contains,
    };
    use axum::http::{Method, StatusCode, header};

    #[crate::ctb_test("tokio")]
    async fn can_get_doc_index() {
        let (status, location) = test_get_redirect_no_login("/docs").await;
        assert_eq!(status, 303);
        assert_eq!(location, "/docs/index.md");
    }

    #[crate::ctb_test("tokio")]
    async fn test_docs_redirect_headers() {
        let app = TestApp::default();
        let resp = app
            .request_get_response::<()>(
                Method::GET,
                "/docs",
                None,
                None,
                None,
                None,
            )
            .await;

        assert_eq!(resp.status(), StatusCode::SEE_OTHER);
        let headers = resp.headers();
        assert_eq!(
            headers
                .get(header::CACHE_CONTROL)
                .unwrap()
                .to_str()
                .unwrap(),
            "no-store, no-cache, must-revalidate"
        );
        assert_eq!(
            headers.get(header::VARY).unwrap().to_str().unwrap(),
            "X-CollectiveToolbox-IsJsRequest"
        );
    }

    #[crate::ctb_test("tokio")]
    async fn test_docs_rust_redirect() {
        let (status, location) = test_get_redirect_no_login("/docs/rust").await;
        assert_eq!(status, 308);
        assert_eq!(location, "/docs/lib");

        let (status, location) = test_get_redirect_no_login(
            "/docs/rust/ctoolbox/macro.unwrap_or_result_error.html",
        )
        .await;
        assert_eq!(status, 308);
        assert_eq!(location, "/docs/lib");

        let (status, location) = test_get_redirect_no_login("/docs/cli").await;
        assert_eq!(status, 303);
        assert_eq!(location, "/docs/cli/commands.md");

        let (status, body) = test_get_no_login("/docs/cli/commands.md").await;
        assert_eq!(status, 200);
        assert!(body.contains(&format!(
            "{} CLI Reference",
            branding::application_name()
        )));
    }

    #[crate::ctb_test("tokio")]
    async fn can_get_library_docs_index() {
        let (status, location) = test_get_redirect_no_login("/docs/lib").await;
        assert_eq!(status, 303);
        assert_eq!(location, "/docs/lib/ctoolbox/index.html");
        let (status, body) =
            test_get_no_login("/docs/lib/ctoolbox/index.html").await;
        assert_eq!(status, 200);
        let contains_stub = body
            .contains(ctb_build_support::asset_packer::DEBUG_LIBRARY_DOCS_STUB);
        let contains_title = body.contains("<title>ctoolbox - Rust</title>");
        assert!(
            contains_stub || contains_title,
            "Body did not contain debug stub or library title. Body: {body}"
        );
    }

    #[crate::ctb_test("tokio")]
    async fn can_get_css() {
        let (status, body) = test_get_no_login("/app.css").await;
        assert_eq!(status, 200);
        assert!(body.contains("Abstract-Polygon-Background")); // Check for app code
        assert!(body.contains("SFMono-Regular")); // Check for encrecss code
    }

    #[crate::ctb_test("tokio")]
    async fn can_download_source() {
        let test_app = TestApp::new();
        let build_info = build_info();
        let version = build_info.version;
        let commit = build_info.commit;

        let resp = test_app
            .request_get_response::<()>(
                Method::GET,
                "/src.tar.gz",
                None,
                None,
                None,
                None,
            )
            .await;
        let status = resp.status();
        let location_header = resp.headers().get(header::LOCATION).cloned();

        assert_eq!(status, StatusCode::SEE_OTHER);
        assert_eq!(
            location_header,
            Some(
                format!("/releases/src/ctoolbox-src-{version}-{commit}.tar.gz")
                    .parse()
                    .unwrap()
            )
        );

        // Test the versioned release source URL redirect
        let resp2 = test_app
            .request_get_response::<()>(
                Method::GET,
                &format!(
                    "/releases/src/ctoolbox-src-{version}-{commit}.tar.gz"
                ),
                None,
                None,
                None,
                None,
            )
            .await;
        assert_eq!(resp2.status(), StatusCode::SEE_OTHER);
        assert_eq!(
            resp2.headers().get(header::LOCATION).cloned(),
            Some(
                format!(
                    "{}/releases/src/ctoolbox-src-{version}-{commit}.tar.gz",
                    default_url()
                )
                .parse()
                .unwrap()
            )
        );
    }

    #[crate::ctb_test("tokio")]
    async fn can_get_404() {
        let (status, body) = test_get_no_login("/nonexistent").await;
        assert_eq!(status, 404);
        assert_string_contains("was not found.</h1>", &body);
    }

    #[crate::ctb_test("tokio")]
    async fn can_get_404_json() {
        let (status, body) = test_get_no_login_json("/nonexistent").await;
        assert_eq!(status, 404);
        assert_string_contains("was not found.", &body);
        assert_string_not_contains("was not found.</h1>", &body);
    }

    #[crate::ctb_test("tokio")]
    async fn offline_bundle_404_redirect() {
        let test_app = TestApp::new();
        let resp = test_app
            .request_get_response::<()>(
                Method::GET,
                "/releases/linux-x64/latest.tar",
                None,
                None,
                None,
                None,
            )
            .await;

        let status = resp.status();
        let location_header = resp.headers().get(header::LOCATION).cloned();

        assert_eq!(status, StatusCode::SEE_OTHER);
        assert_eq!(
            location_header,
            Some(
                format!("{}/releases/linux-x64/latest.tar", default_url())
                    .parse()
                    .unwrap()
            )
        );
    }

    #[crate::ctb_test("tokio")]
    async fn manifest_file_range_request() {
        //bypass-tempdir-lint
        let test_app = TestApp::new();
        let storage_dir = test_app
            .state
            .storage_dir_override
            .as_ref()
            .unwrap()
            .join("releases");
        std::fs::create_dir_all(&storage_dir).unwrap();

        let chunks_dir = storage_dir.join("bh");
        std::fs::create_dir_all(&chunks_dir).unwrap();

        // Write a mock manifest ctb-linux-x64-latest.json
        let manifest_content = r#"{
            "format_version": 1,
            "ctoolbox_version": "0.1.0",
            "platform": "linux-x64",
            "date": "2026-06-16T22:43:00Z",
            "revoked_key_ids": [],
            "files": [
                {
                    "path": "ctoolbox-installer",
                    "checksum": "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9",
                    "file_size": 11,
                    "gzip_after_install": false,
                    "feature_id": "core",
                    "feature_name": {},
                    "requires": [],
                    "required": true,
                    "unavailable": false,
                    "chunks": [
                        {
                            "hash": "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9",
                            "offset": 0,
                            "length": 11
                        }
                    ]
                }
            ]
        }"#;

        std::fs::write(
            storage_dir.join("ctb-linux-x64-latest.json"),
            manifest_content,
        )
        .unwrap();

        // Write a mock chunk file compressed with Brotli containing "hello world"
        // "hello world" is 11 bytes.
        let mut compressed_data = Vec::new();
        {
            let mut encoder = brotli::CompressorWriter::new(
                &mut compressed_data,
                4096,
                11,
                22,
            );
            use std::io::Write;
            encoder.write_all(b"hello world").unwrap();
            encoder.flush().unwrap();
        }

        let chunk_hash =
            "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9";
        let chunk_prefix1 = chunk_hash.get(0..2).unwrap_or("");
        let chunk_prefix2 = chunk_hash.get(2..4).unwrap_or("");
        let chunk_path_dir = chunks_dir.join(chunk_prefix1).join(chunk_prefix2);
        std::fs::create_dir_all(&chunk_path_dir).unwrap();
        std::fs::write(
            chunk_path_dir.join(format!("{chunk_hash}.br")),
            compressed_data,
        )
        .unwrap();

        // 1. Request without range
        let resp = test_app
            .request_get_response::<()>(
                Method::GET,
                "/installer-linux-x64",
                None,
                None,
                None,
                None,
            )
            .await;

        assert_eq!(resp.status(), StatusCode::OK);
        assert_eq!(
            resp.headers().get(header::ACCEPT_RANGES),
            Some(&HeaderValue::from_static("bytes"))
        );
        assert_eq!(
            resp.headers().get(header::CONTENT_LENGTH),
            Some(&HeaderValue::from_static("11"))
        );
        let body = body_to_text(resp).await;
        assert_eq!(body, "hello world");

        // 2. Request with partial range (0-4)
        let mut headers = HeaderMap::new();
        headers.insert(header::RANGE, "bytes=0-4".parse().unwrap());
        let resp_range = test_app
            .request_get_response::<()>(
                Method::GET,
                "/installer-linux-x64",
                Some(headers),
                None,
                None,
                None,
            )
            .await;

        assert_eq!(resp_range.status(), StatusCode::PARTIAL_CONTENT);
        assert_eq!(
            resp_range.headers().get(header::ACCEPT_RANGES),
            Some(&HeaderValue::from_static("bytes"))
        );
        assert_eq!(
            resp_range.headers().get(header::CONTENT_LENGTH),
            Some(&HeaderValue::from_static("5"))
        );
        assert_eq!(
            resp_range.headers().get(header::CONTENT_RANGE),
            Some(&HeaderValue::from_static("bytes 0-4/11"))
        );
        let body_range = body_to_text(resp_range).await;
        assert_eq!(body_range, "hello");

        // Ensure serving /installer-* streams directly from bh/ without writing duplicate files to downloads_cache
        assert!(!storage_dir.join("downloads_cache").exists());
    }

    #[crate::ctb_test]
    fn test_wrap_js_asset_with_librejs_tags_unit() {
        use ctb_build_support::license_consts::{
            JS_LIBREJS_AGPL_START, JS_LIBREJS_BSD_2_CLAUSE_START,
            JS_LIBREJS_END, JS_LIBREJS_EXPAT_START,
        };

        let sample = b"const x = 1;".to_vec();

        // Expat (MIT) vendored packages and rustdoc static UI scripts
        for path in [
            "vendor/coi-serviceworker/coi-serviceworker.js",
            "web/vendor/jquery/src/jquery.js",
            "vendor/sync-message/index.js",
            "vendor/worker-webrtc/window.js",
            "docs/lib/static.files/main-abc.js",
        ] {
            let wrapped = wrap_js_asset_with_librejs_tags(path, sample.clone());
            let s = String::from_utf8(wrapped).unwrap();
            assert!(
                s.starts_with(&format!(
                    "{JS_LIBREJS_EXPAT_START}\nconst x = 1;\n"
                )),
                "unexpected Expat header for {path}: {s}"
            );
            assert!(
                s.ends_with(&format!("\n{JS_LIBREJS_END}\n")),
                "missing @license-end for {path}: {s}"
            );
        }

        // BSD-2-Clause for v86
        let v86_wrapped = wrap_js_asset_with_librejs_tags(
            "vendor/v86/src/browser/starter.js",
            sample.clone(),
        );
        let v86_str = String::from_utf8(v86_wrapped).unwrap();
        assert!(v86_str.starts_with(JS_LIBREJS_BSD_2_CLAUSE_START));
        assert!(v86_str.ends_with(&format!("{JS_LIBREJS_END}\n")));

        // AGPL-3.0-or-later for rustdoc crate items and wasm-bindgen glue
        for path in [
            "docs/lib/ctoolbox/sidebar-items.js",
            "lib/ctoolbox/ctoolbox.js",
        ] {
            let agpl_wrapped =
                wrap_js_asset_with_librejs_tags(path, sample.clone());
            let agpl_str = String::from_utf8(agpl_wrapped).unwrap();
            assert!(agpl_str.starts_with(JS_LIBREJS_AGPL_START));
            assert!(agpl_str.ends_with(&format!("{JS_LIBREJS_END}\n")));
        }

        // Idempotent if already tagged, and untouched for non-JS files
        let once = wrap_js_asset_with_librejs_tags(
            "vendor/jquery/src/jquery.js",
            sample.clone(),
        );
        let twice = wrap_js_asset_with_librejs_tags(
            "vendor/jquery/src/jquery.js",
            once.clone(),
        );
        assert_eq!(once, twice);

        let non_js = b"MIT License".to_vec();
        assert_eq!(
            wrap_js_asset_with_librejs_tags(
                "vendor/sync-message/LICENSE",
                non_js.clone()
            ),
            non_js
        );
    }

    #[crate::ctb_test("tokio")]
    async fn test_vendored_js_routes_include_librejs_headers_and_footers() {
        use ctb_build_support::license_consts::{
            JS_LIBREJS_AGPL_START, JS_LIBREJS_BSD_2_CLAUSE_START,
            JS_LIBREJS_END, JS_LIBREJS_EXPAT_START,
        };

        for url in [
            "/vendor/coi-serviceworker/coi-serviceworker.js",
            "/vendor/jquery/src/jquery.js",
            "/vendor/sync-message/index.js",
            "/vendor/worker-webrtc/window.js",
        ] {
            let (status, body) = test_get_no_login(url).await;
            assert_eq!(status, 200, "failed GET {url}");
            assert!(
                body.starts_with(&format!("{JS_LIBREJS_EXPAT_START}\n")),
                "{url} missing Expat LibreJS opening comment"
            );
            assert!(
                body.trim_end().ends_with(JS_LIBREJS_END),
                "{url} missing LibreJS @license-end comment"
            );
        }

        for url in [
            "/vendor/v86/src/browser/starter.js?v=1",
            "/vendor/v86/src/floppy.js",
        ] {
            let (status, body) = test_get_no_login(url).await;
            assert_eq!(status, 200, "failed GET {url}");
            assert!(
                body.starts_with(&format!("{JS_LIBREJS_BSD_2_CLAUSE_START}\n")),
                "{url} missing BSD-2-Clause LibreJS opening comment"
            );
            assert!(
                body.trim_end().ends_with(JS_LIBREJS_END),
                "{url} missing LibreJS @license-end comment"
            );
        }

        // Non-JS vendor assets must remain unmodified
        let (lic_status, lic_body) =
            test_get_no_login("/vendor/sync-message/LICENSE").await;
        assert_eq!(lic_status, 200);
        assert!(!lic_body.contains("@license"));

        // First-party JS assets must carry exactly one @license and @license-end
        let (app_status, app_body) = test_get_no_login("/app.js").await;
        assert_eq!(app_status, 200);
        assert!(app_body.starts_with(&format!("{JS_LIBREJS_AGPL_START}\n")));
        assert_eq!(app_body.matches("// @license magnet:").count(), 1);
        assert_eq!(app_body.matches(JS_LIBREJS_END).count(), 1);
    }
}
