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

//! Internet Archive `_files.xml` manifest parser, item URL target parser, and SHA-1/MD5 file hashing helpers.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

pub(super) fn perform_get(url: &str) -> Result<https::BlockingResponse> {
    let response = https::blocking_get_response_with_backoff(url, 3)
        .with_context(|| format!("Failed to GET {url}"))?;
    if !response.is_success() {
        bail!(
            "Unexpected response status {} for {url}",
            response.status_code()
        );
    }
    Ok(response)
}

pub(super) fn contains_with_client(
    client: &dyn ArchiveClient,
    target: &str,
    desired_file: &str,
) -> Result<Vec<u8>> {
    let archive_target = parse_archive_target(target)?;
    let metadata = client.fetch_metadata(&archive_target.identifier)?;
    let result = metadata.files.iter().any(|file| file.name == desired_file);
    let mut output = if result {
        b"true".to_vec()
    } else {
        b"false".to_vec()
    };
    output.push(b'\n');
    Ok(output)
}

pub(super) fn listplain_with_client(
    client: &dyn ArchiveClient,
    target: &str,
) -> Result<Vec<u8>> {
    let archive_target = parse_archive_target(target)?;
    let metadata = client.fetch_metadata(&archive_target.identifier)?;
    let mut names: Vec<String> =
        metadata.files.into_iter().map(|file| file.name).collect();
    names.sort();
    let mut output = names.join("\n").into_bytes();
    if !output.is_empty() {
        output.push(b'\n');
    }
    Ok(output)
}

pub(super) fn metadata_with_client(
    client: &dyn ArchiveClient,
    target: &str,
) -> Result<Vec<u8>> {
    let archive_target = parse_archive_target(target)?;
    let metadata = client.fetch_metadata(&archive_target.identifier)?;
    pretty_json_bytes(&metadata)
}

pub(super) fn filesxml_with_client(
    client: &dyn ArchiveClient,
    target: &str,
) -> Result<Vec<u8>> {
    let archive_target = parse_archive_target(target)?;
    client.fetch_files_xml_bytes(&archive_target.identifier)
}

pub(super) fn metaxml_with_client(
    client: &dyn ArchiveClient,
    target: &str,
) -> Result<Vec<u8>> {
    let archive_target = parse_archive_target(target)?;
    client.fetch_meta_xml_bytes(&archive_target.identifier)
}

pub(super) fn download_url(identifier: &str, file_name: &str) -> Result<reqwest::Url> {
    let mut url = reqwest::Url::parse("https://archive.org/download/")
        .context("Failed to construct download URL")?;
    {
        let mut segments = url
            .path_segments_mut()
            .map_err(|()| anyhow!("Failed to modify download URL segments"))?;
        segments.push(identifier);
        for segment in file_name.split('/') {
            segments.push(segment);
        }
    }
    Ok(url)
}

pub(super) fn parse_files_manifest(
    identifier: &str,
    bytes: &[u8],
) -> Result<FilesManifest> {
    let cursor = std::io::Cursor::new(bytes);
    let parser = EventReader::new(BufReader::new(cursor));
    let mut entries = BTreeMap::new();
    let mut current_entry: Option<ManifestEntry> = None;
    let mut current_tag: Option<String> = None;
    let mut current_text = String::new();

    for event in parser {
        match event.context("Failed to parse files XML")? {
            XmlEvent::StartElement {
                name, attributes, ..
            } => {
                if name.local_name == "file" {
                    let file_name = attributes
                        .iter()
                        .find(|attribute| attribute.name.local_name == "name")
                        .map(|attribute| attribute.value.clone())
                        .ok_or_else(|| {
                            anyhow!(
                                "Encountered <file> without a name attribute"
                            )
                        })?;
                    let source = attributes
                        .iter()
                        .find(|attribute| attribute.name.local_name == "source")
                        .map(|attribute| attribute.value.clone());
                    current_entry = Some(ManifestEntry {
                        name: file_name,
                        source,
                        md5: None,
                        sha1: None,
                        size: None,
                    });
                    current_tag = None;
                    current_text.clear();
                } else if current_entry.is_some() {
                    current_tag = Some(name.local_name);
                    current_text.clear();
                }
            }
            XmlEvent::Characters(text) | XmlEvent::CData(text) => {
                if current_entry.is_some() && current_tag.is_some() {
                    current_text.push_str(&text);
                }
            }
            XmlEvent::EndElement { name } => {
                if name.local_name == "file" {
                    if let Some(entry) = current_entry.take() {
                        entries.insert(entry.name.clone(), entry);
                    }
                    current_tag = None;
                    current_text.clear();
                    continue;
                }

                if let Some(entry) = current_entry.as_mut() {
                    if let Some(tag) = &current_tag {
                        let value = current_text.trim();
                        match tag.as_str() {
                            "md5" if !value.is_empty() => {
                                entry.md5 = Some(value.to_string());
                            }
                            "sha1" if !value.is_empty() => {
                                entry.sha1 = Some(value.to_string());
                            }
                            "size" if !value.is_empty() => {
                                entry.size = value.parse::<u64>().ok();
                            }
                            _ => {}
                        }
                    }
                }

                current_tag = None;
                current_text.clear();
            }
            XmlEvent::EndDocument => break,
            _ => {}
        }
    }

    Ok(FilesManifest {
        identifier: identifier.to_string(),
        entries,
    })
}

fn is_archive_org_host(host: &str) -> bool {
    // Reason for fallback: if host has no colon separator, use host as-is.
    let host_no_port = host.split(':').next().unwrap_or(host);
    // Reason for fallback: if host has no trailing dot, use host_no_port as-is.
    let host_clean = host_no_port.strip_suffix('.').unwrap_or(host_no_port);
    host_clean.eq_ignore_ascii_case("archive.org")
        || host_clean.to_ascii_lowercase().ends_with(".archive.org")
}

fn is_wayback_host(host: &str) -> bool {
    // Reason for fallback: if host has no colon separator, use host as-is.
    let host_no_port = host.split(':').next().unwrap_or(host);
    // Reason for fallback: if host has no trailing dot, use host_no_port as-is.
    let host_clean = host_no_port.strip_suffix('.').unwrap_or(host_no_port);
    host_clean.eq_ignore_ascii_case("web.archive.org")
}

pub(super) fn parse_archive_target(target: &str) -> Result<ArchiveTarget> {
    let trimmed = target.trim();
    if trimmed.is_empty() {
        bail!("An Internet Archive identifier is required");
    }

    let url_candidate =
        if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
            Some(trimmed.to_string())
        } else if let Some((host_candidate, _)) = trimmed.split_once('/') {
            if is_archive_org_host(host_candidate) {
                Some(format!("https://{trimmed}"))
            } else {
                None
            }
        } else {
            None
        };

    if is_archive_org_host(trimmed) {
        bail!("An Internet Archive identifier is required");
    }

    if let Some(url_str) = url_candidate {
        let url = reqwest::Url::parse(&url_str)
            .map_err(|e| anyhow!("Failed to parse URL '{url_str}': {e}"))?;
        let Some(host) = url.host_str() else {
            bail!("URL has no host: {url_str}");
        };
        if is_wayback_host(host) {
            bail!(
                "Wayback Machine URLs (web.archive.org) are not supported as item targets"
            );
        }
        if !is_archive_org_host(host) {
            bail!("'{host}' is not an Internet Archive host");
        }

        let segments: Vec<&str> = url
            .path_segments()
            // Reason for fallback: URL without a path produces empty segments; empty list safely avoids panic.
            .map(|segs| segs.filter(|segment| !segment.is_empty()).collect())
            .unwrap_or_default();

        let keyword_pos = segments.iter().position(|segment| {
            matches!(
                *segment,
                "details"
                    | "download"
                    | "metadata"
                    | "stream"
                    | "embed"
                    | "items"
            )
        });

        let (ident_segment, path_slice) = if let Some(idx) = keyword_pos {
            let Some(ident_raw) = segments.get(idx.saturating_add(1)) else {
                bail!("An Internet Archive identifier is required");
            };
            let path_slice = match segments.get(idx.saturating_add(2)..) {
                Some(slice) => slice,
                None => &[],
            };
            (*ident_raw, path_slice)
        } else {
            let Some(first) = segments.first() else {
                bail!("An Internet Archive identifier is required");
            };
            let path_slice = match segments.get(1..) {
                Some(slice) => slice,
                None => &[],
            };
            (*first, path_slice)
        };

        let ident = percent_encoding::percent_decode_str(ident_segment)
            .decode_utf8()
            .context("Invalid UTF-8 in identifier")?;
        if !is_probable_identifier(&ident) {
            bail!("{ident} is not a plausible Internet Archive identifier");
        }

        let archive_path = if path_slice.is_empty() {
            None
        } else {
            let mut parts = Vec::new();
            for part in path_slice {
                let decoded = percent_encoding::percent_decode_str(part)
                    .decode_utf8()
                    .context("Invalid UTF-8 in archive path")?;
                parts.push(decoded.into_owned());
            }
            let path_str = parts.join("/");
            if path_str.is_empty() {
                None
            } else {
                Some(path_str)
            }
        };

        return Ok(ArchiveTarget {
            identifier: ident.into_owned(),
            archive_path,
        });
    }

    parse_archive_target_path(trimmed)
}

fn parse_archive_target_path(target: &str) -> Result<ArchiveTarget> {
    let trimmed = target.trim_matches('/');
    if trimmed.is_empty() {
        bail!("An Internet Archive identifier is required");
    }
    let mut parts = trimmed.splitn(2, '/');
    // Reason for fallback: non-empty check on line 1069 guarantees splitn iterator yields at least one item; empty string fallback safely avoids panic.
    let identifier = parts.next().unwrap_or_default();
    if !is_probable_identifier(identifier) {
        bail!("{identifier} is not a plausible Internet Archive identifier");
    }
    let archive_path = parts
        .next()
        .filter(|path| !path.is_empty())
        .map(std::string::ToString::to_string);
    Ok(ArchiveTarget {
        identifier: identifier.to_string(),
        archive_path,
    })
}

pub(super) fn identifier_from_metadata_name(name: &str) -> Option<String> {
    for suffix in KNOWN_IDENTIFIER_SUFFIXES {
        if let Some(identifier) = name.strip_suffix(suffix)
            && is_probable_identifier(identifier)
        {
            return Some(identifier.to_string());
        }
    }
    None
}

pub(super) fn is_probable_identifier(candidate: &str) -> bool {
    !candidate.is_empty()
        && candidate.chars().all(|character| {
            character.is_ascii_alphanumeric()
                || matches!(character, '-' | '_' | '.')
        })
}

const FILE_HASH_BUFFER_SIZE: usize = 65536;

pub(super) fn sha1_and_md5_hex_for_file(
    path: &Path,
    file_progress: Option<&FileItemProgress>,
) -> Result<(String, String)> {
    let mut file = File::open(path)
        .with_context(|| format!("Failed to open {}", path.display()))?;
    let mut sha1_hasher = Sha1::new();
    let mut md5_hasher = Md5::new();
    let mut buffer = [0_u8; FILE_HASH_BUFFER_SIZE];
    let mut total_read = 0_u64;
    loop {
        let bytes_read = file
            .read(&mut buffer)
            .with_context(|| format!("Failed to read {}", path.display()))?;
        if bytes_read == 0 {
            break;
        }
        let slice = buffer
            .get(..bytes_read)
            .context("Invalid bytes read length")?;
        sha1_hasher.update(slice);
        md5_hasher.update(slice);
        if let Ok(n_u64) = u64::try_from(bytes_read) {
            total_read = total_read.saturating_add(n_u64);
            if let Some(fp) = file_progress {
                fp.set_bytes_done(total_read);
            }
        }
    }
    Ok((
        format!("{:x}", sha1_hasher.finalize()),
        format!("{:x}", md5_hasher.finalize()),
    ))
}

pub(super) fn sha1_hex_for_file(path: &Path) -> Result<String> {
    sha1_hex_for_file_with_progress(path, None)
}

pub(super) fn sha1_hex_for_file_with_progress(
    path: &Path,
    file_progress: Option<&FileItemProgress>,
) -> Result<String> {
    let mut file = File::open(path)
        .with_context(|| format!("Failed to open {}", path.display()))?;
    let mut hasher = Sha1::new();
    let mut buffer = [0_u8; FILE_HASH_BUFFER_SIZE];
    let mut total_read = 0_u64;
    loop {
        let bytes_read = file
            .read(&mut buffer)
            .with_context(|| format!("Failed to read {}", path.display()))?;
        if bytes_read == 0 {
            break;
        }
        hasher.update(
            buffer
                .get(..bytes_read)
                .context("Invalid bytes read length")?,
        );
        if let Ok(n_u64) = u64::try_from(bytes_read) {
            total_read = total_read.saturating_add(n_u64);
            if let Some(fp) = file_progress {
                fp.set_bytes_done(total_read);
            }
        }
    }
    Ok(format!("{:x}", hasher.finalize()))
}

pub(super) fn md5_hex_for_file(path: &Path) -> Result<String> {
    md5_hex_for_file_with_progress(path, None)
}

pub(super) fn md5_hex_for_file_with_progress(
    path: &Path,
    file_progress: Option<&FileItemProgress>,
) -> Result<String> {
    let mut file = File::open(path)
        .with_context(|| format!("Failed to open {}", path.display()))?;
    let mut hasher = Md5::new();
    let mut buffer = [0_u8; FILE_HASH_BUFFER_SIZE];
    let mut total_read = 0_u64;
    loop {
        let bytes_read = file
            .read(&mut buffer)
            .with_context(|| format!("Failed to read {}", path.display()))?;
        if bytes_read == 0 {
            break;
        }
        hasher.update(
            buffer
                .get(..bytes_read)
                .context("Invalid bytes read length")?,
        );
        if let Ok(n_u64) = u64::try_from(bytes_read) {
            total_read = total_read.saturating_add(n_u64);
            if let Some(fp) = file_progress {
                fp.set_bytes_done(total_read);
            }
        }
    }
    Ok(format!("{:x}", hasher.finalize()))
}

pub(super) fn sha1_hex_for_bytes(bytes: &[u8]) -> String {
    let mut hasher = Sha1::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

pub(super) fn md5_hex_for_bytes(bytes: &[u8]) -> String {
    let mut hasher = Md5::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

pub(super) fn pretty_json_bytes<T: Serialize>(value: &T) -> Result<Vec<u8>> {
    let compact =
        serde_json::to_string(value).context("Failed to serialize JSON")?;
    let formatted = json::jq_formatted(".", &compact)
        .context("Failed to format Internet Archive JSON output")?;
    Ok(formatted.into_bytes())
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
    fn test_parse_archive_target_urls() {
        let details_url =
            "https://archive.org/details/populationschedu1331unix";
        let target = parse_archive_target(details_url).unwrap();
        assert_eq!(target.identifier, "populationschedu1331unix");
        assert_eq!(target.archive_path, None);

        let details_slash =
            "https://archive.org/details/populationschedu1331unix/";
        let target = parse_archive_target(details_slash).unwrap();
        assert_eq!(target.identifier, "populationschedu1331unix");
        assert_eq!(target.archive_path, None);

        let details_with_file =
            "https://archive.org/details/populationschedu1331unix/sub/file.pdf";
        let target = parse_archive_target(details_with_file).unwrap();
        assert_eq!(target.identifier, "populationschedu1331unix");
        assert_eq!(target.archive_path, Some("sub/file.pdf".to_string()));

        let download_url = "https://archive.org/download/populationschedu1331unix/01%20Track%2001.m4a";
        let target = parse_archive_target(download_url).unwrap();
        assert_eq!(target.identifier, "populationschedu1331unix");
        assert_eq!(target.archive_path, Some("01 Track 01.m4a".to_string()));

        let metadata_url =
            "https://archive.org/metadata/populationschedu1331unix";
        let target = parse_archive_target(metadata_url).unwrap();
        assert_eq!(target.identifier, "populationschedu1331unix");
        assert_eq!(target.archive_path, None);

        let stream_url = "https://archive.org/stream/populationschedu1331unix";
        let target = parse_archive_target(stream_url).unwrap();
        assert_eq!(target.identifier, "populationschedu1331unix");
        assert_eq!(target.archive_path, None);

        let embed_url = "https://archive.org/embed/populationschedu1331unix";
        let target = parse_archive_target(embed_url).unwrap();
        assert_eq!(target.identifier, "populationschedu1331unix");
        assert_eq!(target.archive_path, None);

        let items_url = "https://archive.org/items/populationschedu1331unix";
        let target = parse_archive_target(items_url).unwrap();
        assert_eq!(target.identifier, "populationschedu1331unix");
        assert_eq!(target.archive_path, None);

        let www_http_query = "http://www.archive.org/details/populationschedu1331unix?query=1#frag";
        let target = parse_archive_target(www_http_query).unwrap();
        assert_eq!(target.identifier, "populationschedu1331unix");
        assert_eq!(target.archive_path, None);

        let no_scheme = "archive.org/details/populationschedu1331unix";
        let target = parse_archive_target(no_scheme).unwrap();
        assert_eq!(target.identifier, "populationschedu1331unix");
        assert_eq!(target.archive_path, None);

        let plain_ident = "populationschedu1331unix";
        let target = parse_archive_target(plain_ident).unwrap();
        assert_eq!(target.identifier, "populationschedu1331unix");
        assert_eq!(target.archive_path, None);

        let plain_with_path = "populationschedu1331unix/01 Track 01.m4a";
        let target = parse_archive_target(plain_with_path).unwrap();
        assert_eq!(target.identifier, "populationschedu1331unix");
        assert_eq!(target.archive_path, Some("01 Track 01.m4a".to_string()));

        let data_node_url = "https://dn711000.ca.archive.org/0/items/prideandprejudice_1005_librivox/prideandprejudice_01_austen.ogg";
        let target = parse_archive_target(data_node_url).unwrap();
        assert_eq!(target.identifier, "prideandprejudice_1005_librivox");
        assert_eq!(
            target.archive_path,
            Some("prideandprejudice_01_austen.ogg".to_string())
        );

        let data_node_no_scheme = "dn711000.ca.archive.org/0/items/prideandprejudice_1005_librivox/prideandprejudice_01_austen.ogg";
        let target = parse_archive_target(data_node_no_scheme).unwrap();
        assert_eq!(target.identifier, "prideandprejudice_1005_librivox");
        assert_eq!(
            target.archive_path,
            Some("prideandprejudice_01_austen.ogg".to_string())
        );

        let us_node_url = "https://ia800100.us.archive.org/3/items/prideandprejudice_1005_librivox/prideandprejudice_01_austen.ogg";
        let target = parse_archive_target(us_node_url).unwrap();
        assert_eq!(target.identifier, "prideandprejudice_1005_librivox");
        assert_eq!(
            target.archive_path,
            Some("prideandprejudice_01_austen.ogg".to_string())
        );

        let node_no_disk_url = "https://ia600201.us.archive.org/items/prideandprejudice_1005_librivox/prideandprejudice_01_austen.ogg";
        let target = parse_archive_target(node_no_disk_url).unwrap();
        assert_eq!(target.identifier, "prideandprejudice_1005_librivox");
        assert_eq!(
            target.archive_path,
            Some("prideandprejudice_01_austen.ogg".to_string())
        );

        let node_item_only = "https://dn711000.ca.archive.org/0/items/prideandprejudice_1005_librivox";
        let target = parse_archive_target(node_item_only).unwrap();
        assert_eq!(target.identifier, "prideandprejudice_1005_librivox");
        assert_eq!(target.archive_path, None);

        parse_archive_target("").unwrap_err();
        parse_archive_target("https://archive.org/details/").unwrap_err();
        parse_archive_target("https://archive.org/").unwrap_err();
        parse_archive_target("https://dn711000.ca.archive.org/0/items/")
            .unwrap_err();
        parse_archive_target("https://dn711000.ca.archive.org/").unwrap_err();
        parse_archive_target(
            "https://web.archive.org/web/20261018/https://example.com",
        )
        .unwrap_err();
        parse_archive_target("https://example.com/items/test/file.ogg")
            .unwrap_err();
    }
}
