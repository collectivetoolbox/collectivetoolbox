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

//! Command-line flag and `@response_file` parser for `ctb-macho-ld`.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::fs;
use std::path::{Path, PathBuf};

/// An input item supplied on the linker command line in link order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkInput {
    /// Direct path to an `.o`, `.a`, `.rlib`, `.tbd`, or `.dylib` file.
    Path(PathBuf),
    /// `-l<name>` library lookup request.
    Library {
        /// Library stem without `lib` prefix or file extension.
        name: String,
        /// Whether `-weak-l` was specified.
        weak: bool,
    },
    /// `-framework <name>` lookup request.
    Framework {
        /// Framework name without `.framework` suffix.
        name: String,
        /// Whether `-weak_framework` was specified.
        weak: bool,
    },
}

/// Target CPU architecture for Mach-O output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetArch {
    /// 32-bit IA-32 little-endian Mach-O (`CPU_TYPE_X86`).
    I386,
    /// 32-bit PowerPC big-endian Mach-O (`CPU_TYPE_POWERPC`).
    Ppc,
}

/// Parsed linker invocation configuration.
#[derive(Debug, Clone)]
pub struct LinkerConfig {
    /// Target Mach-O architecture (`-arch`).
    pub arch: TargetArch,
    /// Output `MH_EXECUTE` file path (`-o`).
    pub output: PathBuf,
    /// Optional sysroot path (`-syslibroot` / `--sysroot`).
    pub sysroot: Option<PathBuf>,
    /// Library search directories (`-L`).
    pub lib_dirs: Vec<PathBuf>,
    /// Framework search directories (`-F`).
    pub framework_dirs: Vec<PathBuf>,
    /// Ordered inputs to link.
    pub inputs: Vec<LinkInput>,
    /// Entry symbol name (`-e`, defaults to `start`).
    pub entry_symbol: String,
    /// Additional symbols forced undefined at link start (`-u`, `-exported_symbol`).
    pub forced_symbols: Vec<String>,
    /// Extra header padding bytes (`-headerpad`).
    pub headerpad: u32,
    /// Omit standard search directories (`-Z`).
    pub no_standard_dirs: bool,
    /// Emit `i386_NEW_THREAD_STATE` (`0xffffffff`) in `LC_UNIXTHREAD` for
    /// Mac OS X 10.4.0–10.4.3 DTK (`ADP2,1`) kernels instead of retail 10.4.4+
    /// `x86_THREAD_STATE32` (`1`).
    pub tiger_dtk_thread_state: bool,
    /// Emit a shared library (`MH_DYLIB`) instead of `MH_EXECUTE` (`-dynamiclib`).
    pub dylib: bool,
    /// Optional `LC_ID_DYLIB` install name (`-install_name`).
    pub install_name: Option<String>,
}

impl LinkerConfig {
    /// Parses raw command-line arguments (excluding `argv[0]`), expanding any
    /// `@response` files and `-filelist` files.
    ///
    /// # Errors
    /// Returns an error if required option arguments or response files are
    /// missing or malformed.
    pub fn parse_args(raw_args: &[String]) -> Result<Self> {
        let expanded = expand_response_files(raw_args)?;
        let mut flat = Vec::with_capacity(expanded.len());
        for tok in expanded {
            if let Some(wl_rest) = tok.strip_prefix("-Wl,") {
                for part in wl_rest.split(',') {
                    if !part.is_empty() {
                        flat.push(part.to_owned());
                    }
                }
            } else {
                flat.push(tok);
            }
        }

        let mut arch = TargetArch::I386;
        let mut output = PathBuf::from("a.out");
        let mut sysroot: Option<PathBuf> = None;
        let mut lib_dirs = Vec::new();
        let mut framework_dirs = Vec::new();
        let mut inputs = Vec::new();
        let mut entry_symbol = String::from("start");
        let mut forced_symbols = Vec::new();
        let mut headerpad: u32 = 0x40;
        let mut no_standard_dirs = false;
        let mut tiger_dtk_thread_state = false;
        let mut dylib = false;
        let mut install_name: Option<String> = None;

        let mut idx: usize = 0;
        while let Some(arg) = flat.get(idx) {
            idx = idx.checked_add(1).context("argument index overflow")?;
            match arg.as_str() {
                "-o" => {
                    let val = next_arg(&flat, &mut idx, "-o")?;
                    output = PathBuf::from(val);
                }
                "-arch" => {
                    let arch_str = next_arg(&flat, &mut idx, "-arch")?;
                    arch = match arch_str {
                        "i386" => TargetArch::I386,
                        "ppc" | "ppc750" | "ppc7400" | "ppc7450" => {
                            TargetArch::Ppc
                        }
                        _ => bail!(
                            "ctb-macho-ld supports only -arch i386 or -arch ppc, got '{arch_str}'"
                        ),
                    };
                }
                "-syslibroot" | "--sysroot" => {
                    let val = next_arg(&flat, &mut idx, arg)?;
                    sysroot = Some(PathBuf::from(val));
                }
                "-L" => {
                    let val = next_arg(&flat, &mut idx, "-L")?;
                    lib_dirs.push(PathBuf::from(val));
                }
                "-F" => {
                    let val = next_arg(&flat, &mut idx, "-F")?;
                    framework_dirs.push(PathBuf::from(val));
                }
                "-l" => {
                    let val = next_arg(&flat, &mut idx, "-l")?;
                    inputs.push(LinkInput::Library {
                        name: val.to_owned(),
                        weak: false,
                    });
                }
                "-framework" => {
                    let val = next_arg(&flat, &mut idx, "-framework")?;
                    inputs.push(LinkInput::Framework {
                        name: val.to_owned(),
                        weak: false,
                    });
                }
                "-weak_framework" => {
                    let val = next_arg(&flat, &mut idx, "-weak_framework")?;
                    inputs.push(LinkInput::Framework {
                        name: val.to_owned(),
                        weak: true,
                    });
                }
                "-needed_framework" => {
                    let val = next_arg(&flat, &mut idx, "-needed_framework")?;
                    inputs.push(LinkInput::Framework {
                        name: val.to_owned(),
                        weak: false,
                    });
                }
                "-weak_library" | "-needed_library" | "-force_load" => {
                    let val = next_arg(&flat, &mut idx, arg)?;
                    inputs.push(LinkInput::Path(PathBuf::from(val)));
                }
                "-filelist" => {
                    let list_path = next_arg(&flat, &mut idx, "-filelist")?;
                    parse_filelist(Path::new(list_path), &mut inputs)?;
                }
                "-e" => {
                    let val = next_arg(&flat, &mut idx, "-e")?;
                    entry_symbol = val.to_owned();
                }
                "-u" | "-exported_symbol" => {
                    let val = next_arg(&flat, &mut idx, arg)?;
                    forced_symbols.push(val.to_owned());
                }
                "-exported_symbols_list" => {
                    let list_path =
                        next_arg(&flat, &mut idx, "-exported_symbols_list")?;
                    parse_symbol_list(
                        Path::new(list_path),
                        &mut forced_symbols,
                    )?;
                }
                "-install_name" | "-dylib_install_name" => {
                    let val = next_arg(&flat, &mut idx, arg)?;
                    install_name = Some(val.to_owned());
                }
                "-unexported_symbol"
                | "-unexported_symbols_list"
                | "-non_global_symbols_no_strip_list"
                | "-non_global_symbols_strip_list"
                | "-macosx_version_min"
                | "-macos_version_min"
                | "-current_version"
                | "-dylib_current_version"
                | "-compatibility_version"
                | "-dylib_compatibility_version"
                | "-pagezero_size"
                | "-multiply_defined"
                | "-undefined"
                | "-rpath"
                | "-oso_prefix"
                | "-object_path_lto"
                | "-cache_path_lto"
                | "-final_output"
                | "-order_file"
                | "-mllvm"
                | "-mcpu" => {
                    let _ignored = next_arg(&flat, &mut idx, arg)?;
                }
                "-headerpad" => {
                    let hex_str = next_arg(&flat, &mut idx, "-headerpad")?;
                    let trimmed = hex_str
                        .strip_prefix("0x")
                        .or_else(|| hex_str.strip_prefix("0X"))
                        .unwrap_or(hex_str);
                    headerpad = u32::from_str_radix(trimmed, 16).with_context(
                        || format!("invalid -headerpad hex value '{hex_str}'"),
                    )?;
                }
                "-headerpad_max_install_names" => {
                    headerpad = headerpad.max(0x400);
                }
                "-platform_version" | "-segprot" | "-sectcreate"
                | "-segcreate" => {
                    let _a = next_arg(&flat, &mut idx, arg)?;
                    let _b = next_arg(&flat, &mut idx, arg)?;
                    let _c = next_arg(&flat, &mut idx, arg)?;
                }
                "-sectalign" | "-rename_section" => {
                    let _a = next_arg(&flat, &mut idx, arg)?;
                    let _b = next_arg(&flat, &mut idx, arg)?;
                    let _c = next_arg(&flat, &mut idx, arg)?;
                    if arg == "-rename_section" {
                        let _d = next_arg(&flat, &mut idx, arg)?;
                    }
                }
                "-Z" => {
                    no_standard_dirs = true;
                }
                "-tiger_dtk_thread_state" => {
                    tiger_dtk_thread_state = true;
                }
                "-dynamiclib" | "-dylib" | "-shared" => {
                    dylib = true;
                }
                "-dynamic"
                | "-execute"
                | "-pie"
                | "-no_pie"
                | "-dead_strip"
                | "-dead_strip_dylibs"
                | "-export_dynamic"
                | "-no_exported_symbols"
                | "-twolevel_namespace"
                | "-search_paths_first"
                | "-search_dylibs_first"
                | "-no_uuid"
                | "-no_function_starts"
                | "-function_starts"
                | "-data_in_code_info"
                | "-no_data_in_code_info"
                | "-no_adhoc_codesign"
                | "-no_deduplicate"
                | "-demangle"
                | "-ObjC"
                | "-all_load"
                | "-noall_load"
                | "--eh-frame-hdr"
                | "--as-needed"
                | "-S"
                | "-x"
                | "-v"
                | "-w" => {}
                other => {
                    if let Some(sys) = other.strip_prefix("--sysroot=") {
                        sysroot = Some(PathBuf::from(sys));
                    } else if let Some(dir) = other.strip_prefix("-L") {
                        lib_dirs.push(PathBuf::from(dir));
                    } else if let Some(dir) = other.strip_prefix("-F") {
                        framework_dirs.push(PathBuf::from(dir));
                    } else if let Some(lib) = other.strip_prefix("-l") {
                        inputs.push(LinkInput::Library {
                            name: lib.to_owned(),
                            weak: false,
                        });
                    } else if let Some(lib) = other.strip_prefix("-weak-l") {
                        inputs.push(LinkInput::Library {
                            name: lib.to_owned(),
                            weak: true,
                        });
                    } else if let Some(lib) = other.strip_prefix("-needed-l") {
                        inputs.push(LinkInput::Library {
                            name: lib.to_owned(),
                            weak: false,
                        });
                    } else if other.starts_with("-mmacosx-version-min=")
                        || other.starts_with("--target=")
                        || other.starts_with("-O")
                        || other.starts_with("--color-diagnostics")
                        || other.starts_with("--threads=")
                    {
                        // Compiler/driver pass-through optimization or diagnostic flags.
                    } else if other.starts_with('-') {
                        bail!(
                            "ctb-macho-ld: unrecognized linker option '{other}'"
                        );
                    } else {
                        inputs.push(LinkInput::Path(PathBuf::from(other)));
                    }
                }
            }
        }

        Ok(Self {
            arch,
            output,
            sysroot,
            lib_dirs,
            framework_dirs,
            inputs,
            entry_symbol,
            forced_symbols,
            headerpad,
            no_standard_dirs,
            tiger_dtk_thread_state,
            dylib,
            install_name,
        })
    }
}

fn next_arg<'a>(
    args: &'a [String],
    idx: &mut usize,
    flag: &str,
) -> Result<&'a str> {
    let val = args
        .get(*idx)
        .with_context(|| format!("missing argument after '{flag}'"))?;
    *idx = idx.checked_add(1).context("argument index overflow")?;
    Ok(val.as_str())
}

fn expand_response_files(raw_args: &[String]) -> Result<Vec<String>> {
    let mut out = Vec::with_capacity(raw_args.len());
    for arg in raw_args {
        if let Some(resp_path) = arg.strip_prefix('@') {
            let content = fs::read_to_string(resp_path).with_context(|| {
                format!("failed to read response file '{resp_path}'")
            })?;
            let tokens = split_response_tokens(&content);
            let nested = expand_response_files(&tokens)?;
            out.extend(nested);
        } else {
            out.push(arg.clone());
        }
    }
    Ok(out)
}

fn split_response_tokens(content: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_single = false;
    let mut in_double = false;
    let mut escaped = false;

    for ch in content.chars() {
        if escaped {
            current.push(ch);
            escaped = false;
            continue;
        }
        if ch == '\\' && !in_single {
            escaped = true;
            continue;
        }
        if ch == '\'' && !in_double {
            in_single = !in_single;
            continue;
        }
        if ch == '"' && !in_single {
            in_double = !in_double;
            continue;
        }
        if ch.is_whitespace() && !in_single && !in_double {
            if !current.is_empty() {
                tokens.push(std::mem::take(&mut current));
            }
            continue;
        }
        current.push(ch);
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

fn parse_filelist(path: &Path, inputs: &mut Vec<LinkInput>) -> Result<()> {
    let (file_part, prefix_dir) = if let Some((list_file, dir)) =
        path.to_str().and_then(|s| s.split_once(','))
    {
        (Path::new(list_file), Some(Path::new(dir)))
    } else {
        (path, None)
    };
    let text = fs::read_to_string(file_part).with_context(|| {
        format!("failed to read -filelist '{}'", file_part.display())
    })?;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let item_path = if let Some(dir) = prefix_dir {
            dir.join(trimmed)
        } else {
            PathBuf::from(trimmed)
        };
        inputs.push(LinkInput::Path(item_path));
    }
    Ok(())
}

fn parse_symbol_list(path: &Path, symbols: &mut Vec<String>) -> Result<()> {
    let text = fs::read_to_string(path).with_context(|| {
        format!("failed to read symbol list '{}'", path.display())
    })?;
    for line in text.lines() {
        let sym = line.split('#').next().unwrap_or("").trim();
        if !sym.is_empty() {
            symbols.push(sym.to_owned());
        }
    }
    Ok(())
}
