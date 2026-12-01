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

//! Developer signing tool for release artifacts.
//!
//! This module implements the `--ctb-dev-sign` command which:
//! - Scans a configurable input directory for release artifacts
//! - Chunks each file using content-defined chunking
//! - Writes chunks to `output_dir/bh/{hash}`
//! - Builds a `ReleaseManifest` with all file entries
//! - Signs the manifest using the dev private key from `pc_settings`
//! - Writes the manifest to `output_dir/ctb-{platform}-{datetime}.json`

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::chunking::{
    AVG_CHUNK_SIZE, CHUNK_NORMALIZATION, MAX_CHUNK_SIZE, MIN_CHUNK_SIZE,
    compressed_chunk_file_path, stream_chunk_file_to_directory_compressed,
};
use crate::manifest::{ChunkInfo, FileEntry, Platform, ReleaseManifest};
use crate::signing::{KeyId, private_key_from_base64, sign_manifest};
use ctb_utilities::pc_settings::{PcSettingStrKey, PcSettings};

/// Default input directory for release artifacts.
fn default_input_dir() -> PathBuf {
    // Reason for fallback: home directory resolution failure falls back to relative current directory "."
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("ctb_release")
        .join("input")
}

/// Default output directory for signed releases.
fn default_output_dir() -> PathBuf {
    // Reason for fallback: home directory resolution failure falls back to relative current directory "."
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("ctb_release")
        .join("releases")
}

/// Detects the current target.
fn current_platform() -> Platform {
    // Reason for fallback: current_platform_str() only returns canonical Platform slugs, defaulting to LinuxX64 on unknown hosts
    Platform::from_slug(ctb_utilities::environment::current_platform_str())
        .unwrap_or(Platform::LinuxX64)
}

/// Parses a platform string into a Platform enum.
fn parse_platform(s: &str) -> Result<Platform> {
    let lower = s.to_lowercase();
    if let Some(exact) = Platform::from_slug(&lower) {
        return Ok(exact);
    }
    match lower.as_str() {
        "linux" | "linux-amd64" => Ok(Platform::LinuxX64),
        "linux-i386" | "linux-i686" => Ok(Platform::LinuxX86),
        "windows" | "win" | "win-x64" | "windows-amd64" => {
            Ok(Platform::WindowsX64)
        }
        "freebsd" | "freebsd-amd64" => Ok(Platform::FreebsdX64),
        "mac" | "macos" | "darwin" | "mac-amd64" | "macos-x64"
        | "macos-amd64" | "darwin-x64" | "darwin-amd64" => Ok(Platform::MacX64),
        "macos-x86" | "darwin-x86" | "mac-i386" | "mac-i686" => {
            Ok(Platform::MacX86)
        }
        "macos-x86-dtk" | "darwin-x86-dtk" => Ok(Platform::MacX86Dtk),
        "macos-ppc" | "darwin-ppc" | "mac-powerpc" => Ok(Platform::MacPpc),
        "macos-arm64" | "darwin-arm64" | "mac-aarch64" => {
            Ok(Platform::MacArm64)
        }
        _ => {
            bail!(
                "Unknown platform: '{s}'. Use e.g. 'linux-x64', 'linux-x86', 'windows-x64', 'freebsd-x64', 'mac-x64', 'mac-x86', 'mac-x86-dtk', 'mac-ppc', or 'mac-arm64'."
            )
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CachedArtifactChunks {
    checksum: String,
    chunks: Vec<ChunkInfo>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct DevSignChunkCache {
    entries: HashMap<String, CachedArtifactChunks>,
}

fn dev_sign_cache_path(output_dir: &Path) -> Option<PathBuf> {
    let abs_output = fs::canonicalize(output_dir).ok()?;
    abs_output
        .parent()
        .map(|parent| parent.join(".ctb-dev-sign-cache.json"))
}

fn load_dev_sign_cache(output_dir: &Path) -> DevSignChunkCache {
    let Some(cache_path) = dev_sign_cache_path(output_dir) else {
        return DevSignChunkCache::default();
    };
    let Ok(json) = fs::read_to_string(&cache_path) else {
        return DevSignChunkCache::default();
    };
    // Reason for fallback: unreadable or outdated local dev-sign cache JSON safely falls back to an empty cache
    serde_json::from_str(&json).unwrap_or_default()
}

fn save_dev_sign_cache(output_dir: &Path, cache: &DevSignChunkCache) {
    let Some(cache_path) = dev_sign_cache_path(output_dir) else {
        return;
    };
    if let Ok(json) = serde_json::to_string(cache) {
        let tmp_path = cache_path.with_extension("json.tmp");
        if fs::write(&tmp_path, json).is_ok() {
            let _ = fs::rename(&tmp_path, &cache_path);
        }
    }
}

fn artifact_cache_key(path: &Path) -> Result<(String, u64)> {
    let params_tag = format!(
        "cdc:{MIN_CHUNK_SIZE}:{AVG_CHUNK_SIZE}:{MAX_CHUNK_SIZE}:L{}",
        CHUNK_NORMALIZATION.bits()
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let meta = fs::metadata(path).with_context(|| {
            format!("Failed to stat artifact: {}", path.display())
        })?;
        Ok((
            format!(
                "{params_tag}:unix:{}:{}:{}:{}:{}",
                meta.dev(),
                meta.ino(),
                meta.size(),
                meta.mtime(),
                meta.mtime_nsec()
            ),
            meta.len(),
        ))
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        let file = fs::File::open(path).with_context(|| {
            format!("Failed to open artifact: {}", path.display())
        })?;
        let meta = file.metadata().with_context(|| {
            format!("Failed to stat artifact: {}", path.display())
        })?;
        let size = meta.file_size();
        let write_time = meta.last_write_time();
        if let Ok(host_id) =
            ctb_utilities::files::query_open_host_file_id(&file)
        {
            return Ok((
                format!(
                    "{params_tag}:win:{}:{}:{size}:{write_time}",
                    host_id.device_id, host_id.file_id
                ),
                size,
            ));
        }
        // Reason for fallback: filesystems without non-zero file IDs fall back to canonical path so distinct files never collide
        let canon =
            fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        Ok((
            format!(
                "{params_tag}:path:{}:{size}:{write_time}",
                canon.display()
            ),
            size,
        ))
    }
    #[cfg(not(any(unix, windows)))]
    {
        let meta = fs::metadata(path).with_context(|| {
            format!("Failed to stat artifact: {}", path.display())
        })?;
        // Reason for fallback: non-canonicalizable artifact path uses its raw PathBuf for cache key construction
        let canon =
            fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        let mtime_ns = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            // Reason for fallback: missing or pre-epoch mtime uses 0ns sentinel in cache key
            .map_or(0, |d| d.as_nanos());
        Ok((
            format!(
                "{params_tag}:path:{}:{}:{mtime_ns}",
                canon.display(),
                meta.len()
            ),
            meta.len(),
        ))
    }
}

fn cache_entry_is_valid(
    entry: &CachedArtifactChunks,
    file_size: u64,
    chunk_dir: &Path,
) -> bool {
    let total_len: u64 = entry.chunks.iter().map(|c| c.length).sum();
    if total_len != file_size {
        return false;
    }
    for chunk in &entry.chunks {
        let chunk_path = compressed_chunk_file_path(chunk_dir, &chunk.hash);
        let Ok(meta) = fs::metadata(&chunk_path) else {
            return false;
        };
        if let Some(expected_comp) = chunk.compressed_size
            && meta.len() != expected_comp
        {
            return false;
        }
    }
    true
}

/// Summary of the dev-sign operation.
#[derive(Debug)]
pub struct DevSignSummary {
    /// Number of files processed.
    pub files_processed: usize,
    /// Total number of chunks created.
    pub total_chunks: usize,
    /// Path to the output manifest.
    pub manifest_path: PathBuf,
    /// Key ID used for signing.
    pub key_id: String,
}

impl std::fmt::Display for DevSignSummary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Dev-sign completed successfully:")?;
        writeln!(f, "  Files processed: {}", self.files_processed)?;
        writeln!(f, "  Total chunks: {}", self.total_chunks)?;
        writeln!(f, "  Manifest: {}", self.manifest_path.display())?;
        writeln!(f, "  Signing key ID: {}", self.key_id)?;
        Ok(())
    }
}

/// Configuration for artifact signing.
#[derive(Debug, Clone, Deserialize)]
pub struct ArtifactConfig {
    /// Relative path within install directory.
    pub install_path: String,
    /// Feature ID this artifact belongs to.
    pub feature_id: String,
    /// Human-readable feature names by language code.
    pub feature_names: HashMap<String, String>,
    /// Whether to gzip after installation.
    pub gzip_after_install: bool,
    /// Whether this artifact is required.
    #[serde(default)]
    pub required: bool,
    /// Required feature IDs.
    pub requires: Vec<String>,
}

impl Default for ArtifactConfig {
    fn default() -> Self {
        Self {
            install_path: String::new(),
            feature_id: "core".to_string(),
            feature_names: {
                let mut names = HashMap::new();
                names.insert("en".to_string(), "Core".to_string());
                names
            },
            gzip_after_install: false,
            required: false,
            requires: Vec::new(),
        }
    }
}

/// Gets artifact configuration from a config file or generates defaults.
///
/// Looks for a `.ctb-artifact.json` file alongside the artifact, or uses
/// defaults based on the filename.
fn get_artifact_config(artifact_path: &Path) -> ArtifactConfig {
    // Try to load a sidecar config file
    let config_path = artifact_path.with_extension("ctb-artifact.json");
    if config_path.exists() {
        if let Ok(content) = fs::read_to_string(&config_path) {
            if let Ok(config) = serde_json::from_str::<ArtifactConfig>(&content)
            {
                return config;
            }
        }
    }

    // Generate defaults based on filename
    let filename = artifact_path
        .file_name()
        .and_then(|n| n.to_str())
        // Reason for fallback: artifact path without file_name component defaults filename to "unknown"
        .unwrap_or("unknown");

    let install_path = filename.to_string();

    // Determine feature based on filename patterns
    let (feature_id, feature_name, gzip_after_install, required) =
        if filename.contains("icecat") || filename.contains("browser") {
            (
            "browser".to_string(),
            "Web Browser (IceCat) (if deselected, system browser will be used)"
                .to_string(),
            true,
            false,
        )
        } else if filename.contains("dependencies") {
            (
                "dependencies".to_string(),
                "Dependency Source Code".to_string(),
                true,
                false,
            )
        } else if filename == "ctoolbox-installer"
            || std::path::Path::new(filename)
                .file_stem()
                .is_some_and(|stem| stem == "ctoolbox-installer")
        {
            (
                "installer".to_string(),
                "Application Installer (for generating offline installers)"
                    .to_string(),
                false,
                false,
            )
        } else if filename == "ctoolbox.rsrc" {
            (
                "assets".to_string(),
                "Application Assets".to_string(),
                false,
                true,
            )
        } else if filename == "system_graph_history.rsrc" {
            (
                "system_graph_history".to_string(),
                "Global graph history for system nodes".to_string(),
                false,
                false,
            )
        } else if filename == "v86_images.rsrc" || filename.contains("v86") {
            (
                "v86".to_string(),
                "v86 Linux Emulation (Guix OS Image)".to_string(),
                false,
                false,
            )
        } else if filename.contains("ctoolbox-src")
            || filename.contains("-src-")
            || filename.contains("src.tar")
        {
            (
                "src".to_string(),
                "Application Source Code".to_string(),
                true,
                false,
            )
        } else if filename == "ctoolbox"
            || std::path::Path::new(filename)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
        {
            (
                "core".to_string(),
                "Core Application".to_string(),
                false,
                true,
            )
        } else {
            (
                "assets".to_string(),
                "Additional Application Assets".to_string(),
                false,
                false,
            )
        };

    let mut feature_names = HashMap::new();
    feature_names.insert("en".to_string(), feature_name);

    ArtifactConfig {
        install_path,
        feature_id,
        feature_names,
        gzip_after_install,
        required,
        requires: Vec::new(),
    }
}

/// Scans a directory for release artifacts (non-hidden files).
fn scan_input_directory(input_dir: &Path) -> Result<Vec<PathBuf>> {
    if !input_dir.exists() {
        bail!(
            "Input directory does not exist: {}\n\
            Create it and place release artifacts inside.",
            input_dir.display()
        );
    }

    let mut artifacts = Vec::new();

    for entry in fs::read_dir(input_dir).with_context(|| {
        format!("Failed to read input directory: {}", input_dir.display())
    })? {
        let entry = entry.context("Failed to read directory entry")?;
        let path = entry.path();

        // Skip hidden files and directories
        if path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with('.'))
        {
            continue;
        }

        // Skip directories for now (could recursively scan in future)
        if path.is_file() {
            artifacts.push(path);
        }
    }

    if artifacts.is_empty() {
        bail!(
            "No release artifacts found in: {}\n\
            Place files to sign in this directory.",
            input_dir.display()
        );
    }

    // Sort for deterministic output
    artifacts.sort();

    Ok(artifacts)
}

/// Runs the dev-sign command.
///
/// # Arguments
/// - `input_dir`: Directory containing release artifacts (defaults to
///   `~/ctb_release/input`)
/// - `output_dir`: Directory to write chunks and manifest (defaults to
///   `~/ctb_release/releases`)
/// - `platform`: Target platform string (defaults to current platform)
///
/// # Errors
/// Returns an error if:
/// - No dev signing key is configured in `pc_settings`
/// - Input directory doesn't exist or is empty
/// - Any file cannot be read or chunked
/// - Output cannot be written
pub fn run_dev_sign(
    input_dir: Option<&Path>,
    output_dir: Option<&Path>,
    platform: Option<&str>,
) -> Result<DevSignSummary> {
    // Reason for fallback: unconfigured input directory option falls back to default input directory
    let input_dir = input_dir.map_or_else(default_input_dir, PathBuf::from);
    // Reason for fallback: unconfigured output directory option falls back to default output directory
    let output_dir = output_dir.map_or_else(default_output_dir, PathBuf::from);
    let chunk_dir = output_dir.join("bh");

    // Resolve platform
    let platform = match platform {
        Some(p) => parse_platform(p)?,
        None => current_platform(),
    };

    // Load signing key from pc_settings
    // Reason for fallback: unreadable pc_settings file defaults settings struct to default values
    let settings = PcSettings::load().unwrap_or_default();
    let private_key_b64 = settings
        .get_str(&PcSettingStrKey::DevSigningPrivateKey)
        .ok_or_else(|| {
            anyhow::anyhow!(
                "No dev signing key configured.\n\
                Generate a keypair and add dev_signing_private_key to pc_settings.json.\n\
                You can generate a keypair using `ctoolbox ctb-dev-key-create --write`."
            )
        })?;

    let private_key = private_key_from_base64(&private_key_b64)
        .context("Failed to decode dev signing private key from pc_settings")?;

    let public_key = private_key.public_key();
    let key_id = KeyId::from_public_key(&public_key);

    // Get ctoolbox version from environment or default
    let ctoolbox_version = environment::ctb_version_semver();

    // Create manifest
    let now = Timestamp::now();
    let mut manifest = ReleaseManifest::new(ctoolbox_version, platform, now);

    // Scan input directory
    let artifacts = scan_input_directory(&input_dir)?;

    // Create chunk directory
    fs::create_dir_all(&chunk_dir).with_context(|| {
        format!("Failed to create chunk directory: {}", chunk_dir.display())
    })?;

    let mut sign_cache = load_dev_sign_cache(&output_dir);
    let mut sign_cache_dirty = false;
    let mut total_chunks: usize = 0;

    // Process each artifact
    for artifact_path in &artifacts {
        let artifact_name = artifact_path
            .file_name()
            // Reason for fallback: artifact path without file_name component defaults to empty OsStr
            .unwrap_or_default()
            .to_string_lossy();

        // Get artifact configuration
        let config = get_artifact_config(artifact_path);

        let (cache_key, file_size) = artifact_cache_key(artifact_path)?;
        let (checksum, chunk_infos) = if let Some(cached) =
            sign_cache.entries.get(&cache_key)
            && cache_entry_is_valid(cached, file_size, &chunk_dir)
        {
            log_fmt!(
                "Reusing verified chunks ({} chunks): {artifact_name}",
                cached.chunks.len()
            );
            (cached.checksum.clone(), cached.chunks.clone())
        } else {
            log_fmt!("Processing: {artifact_name}");

            // Stream-hash, FastCDC-chunk, and Brotli-compress in bounded memory
            let (checksum, chunk_infos) =
                stream_chunk_file_to_directory_compressed(
                    artifact_path,
                    &chunk_dir,
                )
                .with_context(|| {
                    format!(
                        "Failed to chunk and compress artifact: {}",
                        artifact_path.display()
                    )
                })?;

            sign_cache.entries.insert(
                cache_key,
                CachedArtifactChunks {
                    checksum: checksum.clone(),
                    chunks: chunk_infos.clone(),
                },
            );
            sign_cache_dirty = true;
            (checksum, chunk_infos)
        };

        // Build file entry
        let mut entry = FileEntry::new(
            config.install_path,
            checksum,
            config.feature_id.clone(),
        );
        entry.gzip_after_install = config.gzip_after_install;
        entry.feature_name = config.feature_names;
        entry.required = config.required;
        entry.requires = config.requires;

        // Add chunk info to entry
        for info in &chunk_infos {
            entry.add_chunk(info.clone());
        }

        total_chunks = total_chunks.saturating_add(chunk_infos.len());
        manifest.add_file(entry);
    }

    if sign_cache_dirty {
        save_dev_sign_cache(&output_dir, &sign_cache);
    }

    // Sign the manifest
    let signature = sign_manifest(&manifest, &private_key)?;
    manifest.signature = Some(signature);

    // Write manifest
    let manifest_filename =
        format!("ctb-{}-{}.json", platform, now.strftime("%Y%m%d-%H%M%S"));
    let manifest_path = output_dir.join(&manifest_filename);

    let manifest_json = serde_json::to_string_pretty(&manifest)
        .context("Failed to serialize manifest to JSON")?;
    fs::write(&manifest_path, &manifest_json).with_context(|| {
        format!("Failed to write manifest: {}", manifest_path.display())
    })?;

    // Write detached signature of the manifest file
    let detached_signature = private_key.sign(manifest_json.as_bytes());
    let sig_filename = format!("{manifest_filename}.sig");
    let sig_path = output_dir.join(&sig_filename);
    fs::write(&sig_path, detached_signature.to_bytes()).with_context(|| {
        format!("Failed to write detached signature: {}", sig_path.display())
    })?;

    Ok(DevSignSummary {
        files_processed: artifacts.len(),
        total_chunks,
        manifest_path,
        key_id: key_id.to_hex(),
    })
}

/// Compresses a file using the deterministic gzip settings used by the web server
/// and computes/returns its SHA256 hex checksum.
pub fn compress_gz_sha256(path: &Path) -> Result<String> {
    use flate2::Compression;
    use flate2::GzBuilder;
    use std::io::Write;

    let bytes = fs::read(path).with_context(|| {
        format!("Failed to read file for compression: {}", path.display())
    })?;

    let mut encoder = GzBuilder::new()
        .mtime(0)
        .write(Vec::new(), Compression::best());
    encoder.write_all(&bytes)?;
    let compressed_bytes = encoder.finish()?;

    let sha = crate::chunking::compute_sha256_hex(&compressed_bytes);
    Ok(sha)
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
    use tempfile::TempDir;

    #[crate::ctb_test]
    fn test_default_directories() {
        let input = default_input_dir();
        let output = default_output_dir();

        assert!(input.to_string_lossy().contains("ctb_release"));
        assert!(input.to_string_lossy().contains("input"));
        assert!(output.to_string_lossy().contains("ctb_release"));
        assert!(output.to_string_lossy().contains("releases"));
    }

    #[crate::ctb_test]
    fn test_parse_platform() {
        assert_eq!(parse_platform("linux-x64").unwrap(), Platform::LinuxX64);
        assert_eq!(parse_platform("linux-x86").unwrap(), Platform::LinuxX86);
        assert_eq!(
            parse_platform("windows-x64").unwrap(),
            Platform::WindowsX64
        );
        assert_eq!(
            parse_platform("freebsd-x64").unwrap(),
            Platform::FreebsdX64
        );
        assert_eq!(parse_platform("freebsd").unwrap(), Platform::FreebsdX64);
        assert_eq!(parse_platform("mac-x64").unwrap(), Platform::MacX64);
        assert_eq!(parse_platform("mac-amd64").unwrap(), Platform::MacX64);
        assert_eq!(parse_platform("mac-x86").unwrap(), Platform::MacX86);
        assert_eq!(
            parse_platform("mac-x86-dtk").unwrap(),
            Platform::MacX86Dtk
        );
        assert_eq!(parse_platform("mac-ppc").unwrap(), Platform::MacPpc);
        assert_eq!(parse_platform("mac-powerpc").unwrap(), Platform::MacPpc);
        assert_eq!(parse_platform("mac-arm64").unwrap(), Platform::MacArm64);

        // Convenience aliases.
        assert_eq!(parse_platform("linux").unwrap(), Platform::LinuxX64);
        assert_eq!(parse_platform("Linux").unwrap(), Platform::LinuxX64);
        assert_eq!(parse_platform("win").unwrap(), Platform::WindowsX64);
        assert_eq!(parse_platform("darwin").unwrap(), Platform::MacX64);
        assert!(parse_platform("unknown").is_err());
    }

    #[crate::ctb_test]
    fn test_scan_empty_directory() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let input_dir = temp_dir.path().join("input");
        fs::create_dir_all(&input_dir)
            .expect("Failed to create input directory");

        let result = scan_input_directory(&input_dir);
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("No release artifacts")
        );
    }

    #[crate::ctb_test]
    fn test_scan_nonexistent_directory() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let input_dir = temp_dir.path().join("nonexistent");

        let result = scan_input_directory(&input_dir);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("does not exist"));
    }

    #[crate::ctb_test]
    fn test_scan_directory_with_files() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let input_dir = temp_dir.path().join("input");
        fs::create_dir_all(&input_dir)
            .expect("Failed to create input directory");

        // Create test files
        fs::write(input_dir.join("file1.bin"), b"content1").unwrap();
        fs::write(input_dir.join("file2.bin"), b"content2").unwrap();
        fs::write(input_dir.join(".hidden"), b"hidden").unwrap();

        let artifacts = scan_input_directory(&input_dir).unwrap();

        assert_eq!(artifacts.len(), 2);
        assert!(
            artifacts
                .iter()
                .any(|p| p.file_name().unwrap() == "file1.bin")
        );
        assert!(
            artifacts
                .iter()
                .any(|p| p.file_name().unwrap() == "file2.bin")
        );
        // Hidden file should be excluded
        assert!(
            !artifacts
                .iter()
                .any(|p| p.file_name().unwrap() == ".hidden")
        );
    }

    #[crate::ctb_test]
    fn test_get_artifact_config_defaults() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let artifact = temp_dir.path().join("ctoolbox");

        let config = get_artifact_config(&artifact);
        assert_eq!(config.feature_id, "core");
        assert_eq!(
            config.feature_names.get("en"),
            Some(&"Core Application".to_string())
        );
        assert!(!config.gzip_after_install);
        assert!(config.required);
    }

    #[crate::ctb_test]
    fn test_get_artifact_config_browser() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let artifact = temp_dir.path().join("icecat.tar");

        let config = get_artifact_config(&artifact);
        assert_eq!(config.feature_id, "browser");
        assert!(config.gzip_after_install);
        assert!(!config.required);
    }

    #[crate::ctb_test]
    fn test_get_artifact_config_installer() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let artifact = temp_dir.path().join("ctoolbox-installer");

        let config = get_artifact_config(&artifact);
        assert_eq!(config.feature_id, "installer");
        assert_eq!(
            config.feature_names.get("en"),
            Some(
                &"Application Installer (for generating offline installers)"
                    .to_string()
            )
        );
        assert!(!config.required);
    }

    #[crate::ctb_test]
    fn test_get_artifact_config_resource_bundle_required() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let artifact = temp_dir.path().join("ctoolbox.rsrc");

        let config = get_artifact_config(&artifact);
        assert_eq!(config.feature_id, "assets");
        assert_eq!(
            config.feature_names.get("en"),
            Some(&"Application Assets".to_string())
        );
        assert!(config.required);
    }

    #[crate::ctb_test]
    fn test_get_artifact_config_v86() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let artifact = temp_dir.path().join("v86_images.rsrc");

        let config = get_artifact_config(&artifact);
        assert_eq!(config.feature_id, "v86");
        assert_eq!(
            config.feature_names.get("en"),
            Some(&"v86 Linux Emulation (Guix OS Image)".to_string())
        );
        assert!(!config.required);
        assert!(!config.gzip_after_install);
    }

    #[crate::ctb_test]
    fn test_get_artifact_config_system_graph_history() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let artifact = temp_dir.path().join("system_graph_history.rsrc");

        let config = get_artifact_config(&artifact);
        assert_eq!(config.feature_id, "system_graph_history");
        assert_eq!(
            config.feature_names.get("en"),
            Some(&"Global graph history for system nodes".to_string())
        );
        assert!(!config.required);
        assert!(!config.gzip_after_install);
    }

    #[crate::ctb_test]
    fn test_dev_sign_summary_display() {
        let summary = DevSignSummary {
            files_processed: 5,
            total_chunks: 42,
            manifest_path: PathBuf::from("/tmp/test.json"),
            key_id: "abc12345".to_string(),
        };

        let display = format!("{summary}");
        assert!(display.contains("Files processed: 5"));
        assert!(display.contains("Total chunks: 42"));
        assert!(display.contains("abc12345"));
    }

    #[crate::ctb_test]
    fn test_hardlinked_artifact_cache_reuses_and_revalidates_chunks() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let input_linux = temp_dir.path().join("input").join("linux-x64");
        let input_freebsd = temp_dir.path().join("input").join("freebsd-x64");
        let output_dir = temp_dir.path().join("releases");
        let chunk_dir = output_dir.join("bh");
        fs::create_dir_all(&input_linux).unwrap();
        fs::create_dir_all(&input_freebsd).unwrap();
        fs::create_dir_all(&chunk_dir).unwrap();

        let shared_linux = input_linux.join("ctoolbox.rsrc");
        let shared_freebsd = input_freebsd.join("ctoolbox.rsrc");
        let unlinked_copy = input_freebsd.join("unlinked.rsrc");
        fs::write(&shared_linux, vec![0x5Au8; 700_000]).unwrap();
        fs::hard_link(&shared_linux, &shared_freebsd).unwrap();
        fs::write(&unlinked_copy, vec![0x5Au8; 700_000]).unwrap();

        let (key_linux, size_linux) =
            artifact_cache_key(&shared_linux).unwrap();
        let (key_freebsd, size_freebsd) =
            artifact_cache_key(&shared_freebsd).unwrap();
        let (key_unlinked, _) = artifact_cache_key(&unlinked_copy).unwrap();
        assert_eq!(key_linux, key_freebsd);
        assert_ne!(key_linux, key_unlinked);
        assert_eq!(size_linux, size_freebsd);

        let (checksum, chunks) = stream_chunk_file_to_directory_compressed(
            &shared_linux,
            &chunk_dir,
        )
        .unwrap();
        let cached = CachedArtifactChunks {
            checksum,
            chunks: chunks.clone(),
        };
        assert!(cache_entry_is_valid(&cached, size_freebsd, &chunk_dir));

        // Ensure cache file lives outside output_dir so rsync never uploads it
        let mut cache = DevSignChunkCache::default();
        cache.entries.insert(key_linux, cached.clone());
        save_dev_sign_cache(&output_dir, &cache);
        assert!(!output_dir.join(".ctb-dev-sign-cache.json").exists());
        assert!(temp_dir.path().join(".ctb-dev-sign-cache.json").exists());

        // Deleting a referenced .br chunk must invalidate the cache entry
        let first_chunk_path =
            compressed_chunk_file_path(&chunk_dir, &chunks[0].hash);
        fs::remove_file(&first_chunk_path).unwrap();
        assert!(!cache_entry_is_valid(&cached, size_freebsd, &chunk_dir));
    }
}
