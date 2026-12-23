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

//! 32-bit IA-32 and PowerPC classic Mach-O (`MH_EXECUTE`) linker for Mac OS X 10.4+.

pub mod cli;
pub mod eh_frame;
pub mod link;
pub mod ppc_abi;
pub mod ppc_link;
pub mod tbd;

pub use cli::{LinkInput, LinkerConfig, TargetArch};

/// Dispatches Mach-O linking according to `config.arch` (`i386` or `ppc`).
///
/// # Errors
/// Returns an error if input resolution, ABI signature validation, relocation
/// processing, or output emission fails.
pub fn run_linker(config: &LinkerConfig) -> anyhow::Result<()> {
    match config.arch {
        TargetArch::I386 => link::run_linker(config),
        TargetArch::Ppc => ppc_link::run_ppc_linker(config),
    }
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
    use std::path::Path;

    #[test]
    fn test_strip_darwin_compat_suffixes() {
        assert_eq!(
            link::strip_darwin_compat_suffixes(b"_open$UNIX2003"),
            b"_open"
        );
        assert_eq!(
            link::strip_darwin_compat_suffixes(b"_close$NOCANCEL$UNIX2003"),
            b"_close"
        );
        assert_eq!(
            link::strip_darwin_compat_suffixes(b"_select$1050"),
            b"_select"
        );
        assert_eq!(
            link::strip_darwin_compat_suffixes(
                b"_select$DARWIN_EXTSN$NOCANCEL"
            ),
            b"_select"
        );
        assert_eq!(
            link::strip_darwin_compat_suffixes(b"_stat$INODE64"),
            b"_stat$INODE64"
        );
    }

    #[test]
    fn test_tbd_v4_parser() {
        let sample = b"--- !tapi-tbd\n\
# comment\n\
tbd-version:     4\n\
targets:         [ i386-macos, ppc-macos, x86_64-macos ]\n\
install-name:    '/usr/lib/libSystem.B.dylib'\n\
current-version: 1292.100.5\n\
exports:\n\
  - targets:         [ i386-macos, ppc-macos, x86_64-macos ]\n\
    symbols:         [\n\
      '_printf',\n\
      '_exit'\n\
    ]\n\
...\n";
        let stub = tbd::DylibStub::parse_bytes(
            sample,
            Path::new("libSystem.B.tbd"),
            false,
        )
        .unwrap();
        assert_eq!(stub.install_name, "/usr/lib/libSystem.B.dylib");
        assert_eq!(stub.current_version, tbd::pack_macho_version(1292, 100, 5));
        assert!(stub.symbols.contains(&b"_printf".to_vec()));
        assert!(stub.symbols.contains(&b"_exit".to_vec()));
    }

    #[test]
    fn test_cli_wl_splitting_and_flags() {
        let args = vec![
            String::from("-arch"),
            String::from("ppc"),
            String::from("-Wl,-no_pie,-dead_strip"),
            String::from("-L/tmp/lib"),
            String::from("-lSystem"),
            String::from("-framework"),
            String::from("Foundation"),
            String::from("-framework"),
            String::from("CoreFoundation"),
            String::from("-o"),
            String::from("/tmp/out_bin"),
            String::from("foo.o"),
        ];
        let cfg = LinkerConfig::parse_args(&args).unwrap();
        assert_eq!(cfg.arch, TargetArch::Ppc);
        assert_eq!(cfg.output, Path::new("/tmp/out_bin"));
        assert_eq!(cfg.lib_dirs, vec![Path::new("/tmp/lib")]);
        assert_eq!(
            cfg.inputs,
            vec![
                LinkInput::Library {
                    name: String::from("System"),
                    weak: false,
                },
                LinkInput::Framework {
                    name: String::from("Foundation"),
                    weak: false,
                },
                LinkInput::Framework {
                    name: String::from("CoreFoundation"),
                    weak: false,
                },
                LinkInput::Path(Path::new("foo.o").to_path_buf()),
            ]
        );
    }
}
