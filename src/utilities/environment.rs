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

//! Minimal runtime and OS environment helpers needed by utilities foundation.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use crate::bin2hex;
use crate::pc_settings::{self, PcSettingBoolKey, get_bool_setting};

/// Process role classification for execution contexts.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Default,
    serde::Serialize,
    serde::Deserialize,
)]
#[repr(u8)]
pub enum ProcessRole {
    /// Uninitialized or test runner context.
    #[default]
    Unknown = 0,
    /// Lightweight CLI command executing without booting the workspace.
    LightweightCli = 1,
    /// Root workspace supervisor process.
    WorkspaceMain = 2,
    /// Service child process managed by the workspace over IPC.
    ServiceSubprocess = 3,
}

impl ProcessRole {
    pub const fn to_u8(self) -> u8 {
        match self {
            Self::Unknown => 0,
            Self::LightweightCli => 1,
            Self::WorkspaceMain => 2,
            Self::ServiceSubprocess => 3,
        }
    }
}

static PROCESS_ROLE: AtomicU8 = AtomicU8::new(0);

/// Set the current process role.
pub fn set_process_role(role: ProcessRole) {
    PROCESS_ROLE.store(role.to_u8(), Ordering::Release);
}

/// Reset the process role (primarily used for unit testing).
pub fn reset_process_role_for_testing() {
    PROCESS_ROLE.store(0, Ordering::Release);
}

static WEBUI_MODE: AtomicBool = AtomicBool::new(false);

/// Set whether the current process is running in Web UI server mode.
pub fn set_webui_mode(active: bool) {
    WEBUI_MODE.store(active, Ordering::Release);
}

/// Return whether the current process is running in Web UI server mode.
#[must_use]
pub fn is_webui_mode() -> bool {
    WEBUI_MODE.load(Ordering::Acquire)
}

/// Reset Web UI mode (primarily used for unit testing).
pub fn reset_webui_mode_for_testing() {
    WEBUI_MODE.store(false, Ordering::Release);
}

/// Get the current process role.
pub fn get_process_role() -> ProcessRole {
    let raw = PROCESS_ROLE.load(Ordering::Acquire);
    match raw {
        1 => ProcessRole::LightweightCli,
        2 => ProcessRole::WorkspaceMain,
        3 => ProcessRole::ServiceSubprocess,
        _ => {
            if is_in_test() {
                ProcessRole::Unknown
            } else {
                eprintln!(
                    "Error: Process role was accessed before being initialized"
                );
                std::process::exit(1);
            }
        }
    }
}

pub fn ctb_version() -> &'static str {
    // Reason for fallback: builds without explicit CTB_VERSION env var default to unversioned 0.0.0 placeholder
    option_env!("CTB_VERSION").unwrap_or("0.0.0")
}

pub fn ctb_version_semver() -> semver::Version {
    // Reason for fallback: unparseable version string falls back to 0.0.0 semver
    semver::Version::parse(ctb_version())
        .unwrap_or_else(|_| semver::Version::new(0, 0, 0))
}

pub fn is_debug_build() -> bool {
    cfg!(debug_assertions)
}

pub fn is_cargo_target_binary() -> bool {
    crate::workspace_path_resolution::is_cargo_target_binary()
}

pub fn is_in_test() -> bool {
    crate::utilities::testing::is_in_test()
}

/// Returns whether the process is currently running under the Wine compatibility
/// layer on Windows.
pub fn is_wine() -> bool {
    #[cfg(target_os = "windows")]
    {
        static IS_WINE: OnceLock<bool> = OnceLock::new();
        *IS_WINE.get_or_init(|| {
            #[expect(
                unsafe_code,
                reason = "calls Win32 API to check for Wine ntdll export"
            )]
            unsafe {
                use windows_sys::Win32::System::LibraryLoader::{
                    GetModuleHandleA, GetProcAddress,
                };
                let ntdll = GetModuleHandleA(c"ntdll.dll".as_ptr().cast());
                if ntdll.is_null() {
                    false
                } else {
                    GetProcAddress(ntdll, c"wine_get_version".as_ptr().cast())
                        .is_some()
                }
            }
        })
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

/// Is this instance serving the public website and network services?
pub fn is_public_website() -> bool {
    get_bool_setting(PcSettingBoolKey::ServePublicWebSiteOnly)
}

/// Is this the public website/network services of the official instance?
pub fn is_official_public_website() -> bool {
    is_public_website() && pc_settings::get_settings().is_official_ctb_domain()
}

static OFFICIAL_SIGNATURE_CACHE: OnceLock<bool> = OnceLock::new();

/// Return the cached official signature verification result without network
/// queries. Until explicit verification runs, the build is not trusted.
pub fn is_official_signed_build() -> bool {
    if is_in_test() || !crate::branding::is_branded_build() {
        return false;
    }
    OFFICIAL_SIGNATURE_CACHE.get() == Some(&true)
}

/// Verify the running binary by querying the official server.
/// This slow, network-dependent operation is cached once run.
pub fn verify_official_signed_build() -> bool {
    if is_in_test() || !crate::branding::is_branded_build() {
        return false;
    }

    *OFFICIAL_SIGNATURE_CACHE.get_or_init(verify_official_signature_impl)
}

fn verify_official_signature_impl() -> bool {
    let handle = std::thread::spawn(verify_official_signature_in_thread);
    // Reason for fallback: thread panic during signature verification treats verification as failed
    handle.join().unwrap_or(false)
}

/// Inspects the leading bytes of a 32-bit little-endian Mach-O executable and
/// returns `Some(true)` if its `LC_UNIXTHREAD` load command uses the pre-retail
/// Apple Developer Transition Kit thread flavor (`0xffff_ffff`), `Some(false)`
/// if it is a valid 32-bit Mach-O without that flavor, or `None` if `bytes` is
/// not a readable 32-bit little-endian Mach-O header.
#[cfg(any(all(target_os = "macos", target_arch = "x86"), test))]
pub(crate) fn macho32_has_tiger_dtk_thread_state(bytes: &[u8]) -> Option<bool> {
    const MH_MAGIC_32_LE: u32 = 0xfeed_face;
    const LC_UNIXTHREAD: u32 = 0x5;
    const TIGER_DTK_THREAD_STATE_FLAVOR: u32 = 0xffff_ffff;
    const MACHO32_HEADER_LEN: usize = 28;

    let read_u32_le = |offset: usize| -> Option<u32> {
        let end = offset.checked_add(4)?;
        let slice = bytes.get(offset..end)?;
        let arr = <[u8; 4]>::try_from(slice).ok()?;
        Some(u32::from_le_bytes(arr))
    };

    if read_u32_le(0)? != MH_MAGIC_32_LE {
        return None;
    }
    let ncmds = usize::try_from(read_u32_le(16)?).ok()?;
    let sizeofcmds = usize::try_from(read_u32_le(20)?).ok()?;
    let cmds_end = MACHO32_HEADER_LEN.checked_add(sizeofcmds)?;
    if bytes.len() < MACHO32_HEADER_LEN {
        return None;
    }
    let limit = cmds_end.min(bytes.len());

    let mut offset = MACHO32_HEADER_LEN;
    for _ in 0..ncmds {
        let cmd_header_end = offset.checked_add(8)?;
        if cmd_header_end > limit {
            return None;
        }
        let cmd = read_u32_le(offset)?;
        let cmdsize =
            usize::try_from(read_u32_le(offset.checked_add(4)?)?).ok()?;
        if cmdsize < 8 {
            return None;
        }
        let next_offset = offset.checked_add(cmdsize)?;
        if next_offset > limit {
            return None;
        }
        if cmd == LC_UNIXTHREAD {
            if cmdsize < 16 {
                return None;
            }
            let flavor = read_u32_le(offset.checked_add(8)?)?;
            return Some(flavor == TIGER_DTK_THREAD_STATE_FLAVOR);
        }
        offset = next_offset;
    }
    Some(false)
}

/// Checks whether a Darwin `uname -r` kernel release string belongs to the
/// 2005 Intel Developer Transition Kit (`8.0.*` through `8.3.*`).
#[cfg(any(all(target_os = "macos", target_arch = "x86"), test))]
pub(crate) fn is_darwin_dtk_kernel_release(release: &str) -> bool {
    let trimmed = release.trim();
    trimmed.starts_with("8.0.")
        || trimmed.starts_with("8.1.")
        || trimmed.starts_with("8.2.")
        || trimmed.starts_with("8.3.")
        || matches!(trimmed, "8.0" | "8.1" | "8.2" | "8.3")
}

#[cfg(all(target_os = "macos", target_arch = "x86"))]
fn is_macos_x86_dtk_runtime() -> bool {
    use std::io::Read as _;
    static IS_DTK_CACHE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *IS_DTK_CACHE.get_or_init(|| {
        if let Ok(exe_path) = std::env::current_exe()
            && let Ok(file) = std::fs::File::open(exe_path)
        {
            let mut header_buf = Vec::with_capacity(4096);
            if std::io::Read::take(file, 4096)
                .read_to_end(&mut header_buf)
                .is_ok()
                && let Some(is_dtk) =
                    macho32_has_tiger_dtk_thread_state(&header_buf)
            {
                return is_dtk;
            }
        }
        if let Ok(out) = std::process::Command::new("/usr/bin/uname")
            .arg("-r")
            .output()
            && out.status.success()
            && let Ok(release) = std::str::from_utf8(&out.stdout)
        {
            return is_darwin_dtk_kernel_release(release);
        }
        false
    })
}

/// Returns the canonical release target slug for the running binary (e.g.
/// `"linux-x64"`, `"linux-x86"`, `"windows-x64"`, `"freebsd-x64"`, `"mac-x64"`,
/// `"mac-x86"`, `"mac-x86-dtk"`, `"mac-ppc"`, or `"mac-arm64"`).
#[must_use]
pub fn current_platform_str() -> &'static str {
    #[cfg(target_os = "linux")]
    {
        if cfg!(target_arch = "x86") {
            "linux-x86"
        } else {
            "linux-x64"
        }
    }
    #[cfg(target_os = "windows")]
    {
        "windows-x64"
    }
    #[cfg(target_os = "macos")]
    {
        #[cfg(target_arch = "aarch64")]
        {
            "mac-arm64"
        }
        #[cfg(target_arch = "powerpc")]
        {
            "mac-ppc"
        }
        #[cfg(target_arch = "x86")]
        {
            if is_macos_x86_dtk_runtime() {
                "mac-x86-dtk"
            } else {
                "mac-x86"
            }
        }
        #[cfg(not(any(
            target_arch = "aarch64",
            target_arch = "powerpc",
            target_arch = "x86"
        )))]
        {
            "mac-x64"
        }
    }
    #[cfg(target_os = "freebsd")]
    {
        "freebsd-x64"
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "windows",
        target_os = "macos",
        target_os = "freebsd"
    )))]
    {
        "linux-x64"
    }
}

fn verify_official_signature_in_thread() -> bool {
    let Ok(exe_path) = std::env::current_exe() else {
        return false;
    };

    let Ok(mut file) = std::fs::File::open(&exe_path) else {
        return false;
    };

    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    if std::io::copy(&mut file, &mut hasher).is_err() {
        return false;
    }
    let exe_hash = bin2hex(hasher.finalize());

    let official_domain = crate::branding::official_domain();
    let pubkey_url = format!("https://{official_domain}/releases/public-key");
    let Ok(client) = crate::https::blocking_client_no_crlite() else {
        return false;
    };
    let Ok(pubkey_bytes) = client
        .get(&pubkey_url)
        .and_then(super::https::BlockingResponse::bytes)
    else {
        return false;
    };

    #[derive(serde::Deserialize)]
    #[expect(
        dead_code,
        reason = "fields parsed from JSON but not directly read in Rust"
    )]
    struct PublicKeyResponse {
        public_key: String,
        key_id: String,
    }
    let Ok(pubkey_resp) =
        serde_json::from_slice::<PublicKeyResponse>(&pubkey_bytes)
    else {
        return false;
    };

    use base64::Engine;
    let Ok(pubkey_raw) = base64::engine::general_purpose::STANDARD
        .decode(&pubkey_resp.public_key)
    else {
        return false;
    };
    let Ok(pubkey_arr) = <[u8; 32]>::try_from(pubkey_raw) else {
        return false;
    };
    use ed25519_dalek::{Signature, Verifier, VerifyingKey};
    let Ok(verifying_key) = VerifyingKey::from_bytes(&pubkey_arr) else {
        return false;
    };

    let platform = current_platform_str();
    let version = ctb_version();
    let manifest_url =
        format!("https://{official_domain}/releases/{platform}/{version}.json");
    let Ok(manifest_bytes) = client
        .get(&manifest_url)
        .and_then(super::https::BlockingResponse::bytes)
    else {
        return false;
    };

    #[derive(serde::Deserialize)]
    struct ManifestParsed {
        format_version: u8,
        ctoolbox_version: semver::Version,
        platform: String,
        #[serde(with = "crate::time::serde_rfc3339_auto_si")]
        date: jiff::Timestamp,
        signature: Option<String>,
        revoked_key_ids: Vec<String>,
        files: Vec<FileEntryMinimal>,
    }

    #[derive(serde::Serialize, serde::Deserialize)]
    struct FileEntryMinimal {
        path: String,
        checksum: String,
        file_size: u64,
        gzip_after_install: bool,
        feature_id: String,
        feature_name: std::collections::HashMap<String, String>,
        requires: Vec<String>,
        #[serde(default)]
        required: bool,
        #[serde(default)]
        unavailable: bool,
        chunks: Vec<ChunkInfoMinimal>,
    }

    #[derive(serde::Serialize, serde::Deserialize)]
    struct ChunkInfoMinimal {
        hash: String,
        offset: u64,
        length: u64,
        #[serde(skip_serializing_if = "Option::is_none")]
        compressed_size: Option<u64>,
    }

    let Ok(manifest) =
        serde_json::from_slice::<ManifestParsed>(&manifest_bytes)
    else {
        return false;
    };

    let Some(sig_b64) = &manifest.signature else {
        return false;
    };
    let Ok(sig_bytes) =
        base64::engine::general_purpose::STANDARD.decode(sig_b64)
    else {
        return false;
    };
    let Ok(sig_arr) = <[u8; 64]>::try_from(sig_bytes) else {
        return false;
    };
    let signature = Signature::from_bytes(&sig_arr);

    #[derive(serde::Serialize)]
    struct ManifestForSigningMinimal<'a> {
        format_version: u8,
        ctoolbox_version: &'a semver::Version,
        platform: &'a str,
        #[serde(with = "crate::time::serde_rfc3339_auto_si")]
        date: &'a jiff::Timestamp,
        revoked_key_ids: &'a Vec<String>,
        files: &'a Vec<FileEntryMinimal>,
    }
    let for_signing = ManifestForSigningMinimal {
        format_version: manifest.format_version,
        ctoolbox_version: &manifest.ctoolbox_version,
        platform: &manifest.platform,
        date: &manifest.date,
        revoked_key_ids: &manifest.revoked_key_ids,
        files: &manifest.files,
    };
    let Ok(message_json) = serde_json::to_string(&for_signing) else {
        return false;
    };

    if verifying_key
        .verify(message_json.as_bytes(), &signature)
        .is_err()
    {
        return false;
    }

    manifest.files.iter().any(|entry| {
        matches!(
            entry.path.as_str(),
            "ctoolbox"
                | "ctoolbox.exe"
                | "bin/ctoolbox"
                | "bin/ctoolbox.exe"
                | "ctoolbox-installer"
                | "ctoolbox-installer.exe"
        ) && entry.checksum == exe_hash
    })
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
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "Standard test module overrides"
)]
mod tests {
    use super::*;

    fn synthetic_macho32_with_unixthread(flavor: u32) -> Vec<u8> {
        let mut buf = Vec::new();
        // Dummy LC_SEGMENT (cmd = 1, cmdsize = 56) + LC_UNIXTHREAD (cmd = 5, cmdsize = 80)
        let sizeofcmds: u32 = 56 + 80;
        buf.extend_from_slice(&0xfeed_face_u32.to_le_bytes()); // magic
        buf.extend_from_slice(&7_u32.to_le_bytes()); // CPU_TYPE_X86
        buf.extend_from_slice(&3_u32.to_le_bytes()); // CPU_SUBTYPE_I386_ALL
        buf.extend_from_slice(&2_u32.to_le_bytes()); // MH_EXECUTE
        buf.extend_from_slice(&2_u32.to_le_bytes()); // ncmds
        buf.extend_from_slice(&sizeofcmds.to_le_bytes()); // sizeofcmds
        buf.extend_from_slice(&0_u32.to_le_bytes()); // flags

        // Command 0: LC_SEGMENT (56 bytes)
        buf.extend_from_slice(&1_u32.to_le_bytes());
        buf.extend_from_slice(&56_u32.to_le_bytes());
        buf.extend_from_slice(&[0_u8; 48]);

        // Command 1: LC_UNIXTHREAD (80 bytes: cmd, cmdsize, flavor, count=16, 16x u32 regs)
        buf.extend_from_slice(&5_u32.to_le_bytes());
        buf.extend_from_slice(&80_u32.to_le_bytes());
        buf.extend_from_slice(&flavor.to_le_bytes());
        buf.extend_from_slice(&16_u32.to_le_bytes());
        buf.extend_from_slice(&[0_u8; 64]);
        buf
    }

    #[crate::ctb_test]
    fn test_macho32_dtk_thread_state_detection() {
        let dtk = synthetic_macho32_with_unixthread(0xffff_ffff);
        assert_eq!(macho32_has_tiger_dtk_thread_state(&dtk), Some(true));

        let retail = synthetic_macho32_with_unixthread(1);
        assert_eq!(macho32_has_tiger_dtk_thread_state(&retail), Some(false));

        // ELF / truncated inputs return None
        assert_eq!(macho32_has_tiger_dtk_thread_state(b"\x7fELF"), None);
        assert_eq!(macho32_has_tiger_dtk_thread_state(&dtk[..32]), None);
    }

    #[crate::ctb_test]
    fn test_darwin_dtk_kernel_release_classification() {
        assert!(is_darwin_dtk_kernel_release("8.1.0\n"));
        assert!(is_darwin_dtk_kernel_release("8.3.0"));
        assert!(!is_darwin_dtk_kernel_release("8.4.1"));
        assert!(!is_darwin_dtk_kernel_release("8.11.1"));
        assert!(!is_darwin_dtk_kernel_release("18.7.0"));
    }
}
