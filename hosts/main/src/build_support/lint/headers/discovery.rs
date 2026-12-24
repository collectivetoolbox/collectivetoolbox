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

//! Workspace source file discovery and directory filtering for license and file-length linting.

use super::*;

#[derive(Debug, Clone)]
pub struct Violation {
    pub file: PathBuf,
    pub line: usize,
    pub message: String,
}

/// Source files partitioned by language category for license and header linting.
#[derive(Debug, Default)]
pub struct DiscoveredFiles {
    pub rs_files: Vec<PathBuf>,
    pub scm_files: Vec<PathBuf>,
    pub docker_files: Vec<PathBuf>,
    pub shell_files: Vec<PathBuf>,
    pub python_files: Vec<PathBuf>,
    pub wat_files: Vec<PathBuf>,
    pub stagel_files: Vec<PathBuf>,
    pub em3_files: Vec<PathBuf>,
    pub c_asm_files: Vec<PathBuf>,
    pub js_files: Vec<PathBuf>,
    pub ts_files: Vec<PathBuf>,
    pub css_files: Vec<PathBuf>,
    pub html_files: Vec<PathBuf>,
    pub md_files: Vec<PathBuf>,
    pub violations: Vec<Violation>,
}

pub(crate) fn should_skip_dir(dir: &Path, path: &Path, rel_str: &str) -> bool {
    let name = path.file_name().and_then(|n| n.to_str());

    // "data" directories:
    // Excluding "data" directories in folders with a Cargo.toml wherever
    // they are is fine, except for compression data fixtures and boa_host/data
    // which contain first-party scripts that must have license headers.
    if name == Some("data") {
        let is_included_code_data = rel_str == "hosts/main/src/formats/compression/data"
            || rel_str == "compression/data"
            || path.ends_with("formats/compression/data")
            || path.ends_with("compression/data")
            || rel_str == "hosts/main/src/formats/javascript/boa_host/data"
            || rel_str == "javascript/boa_host/data"
            || path.ends_with("formats/javascript/boa_host/data")
            || path.ends_with("boa_host/data");
        if is_included_code_data {
            return false;
        }
        let has_cargo_toml = path.join("Cargo.toml").is_file();
        let parent_has_cargo_toml = dir.join("Cargo.toml").is_file();
        if !has_cargo_toml || parent_has_cargo_toml {
            return true;
        }
    }

    // "fixtures" directories:
    // Exclude test fixtures, except for compression fixtures which contains
    // first-party test scripts that must have license headers.
    if name == Some("fixtures") {
        let is_compression_fixtures = rel_str
            == "hosts/main/src/formats/compression/fixtures"
            || rel_str == "compression/fixtures"
            || path.ends_with("formats/compression/fixtures")
            || path.ends_with("compression/fixtures");
        if !is_compression_fixtures {
            return true;
        }
    }

    // Root-level directories: only skip if at the root of the search.
    if rel_str == "target"
        || rel_str == "vendor"
        || rel_str == ".git"
        || rel_str == "old"
        || rel_str == "built"
        || rel_str == "node_modules"
        || rel_str == "ci-logs"
        || rel_str == "notes"
        || rel_str == ".advisory-db"
        || (!rel_str.contains('/') && rel_str.starts_with("librejs-"))
    {
        return true;
    }

    // Specific known external or generated paths:
    if rel_str == "docs/reference-implementations"
        || rel_str == "notes/reference-implementations"
        || rel_str == "packaging/guix/generated"
        || rel_str == "packaging/homebrew-tap"
        || rel_str == "assets/resources/fonts"
        || rel_str == "assets/web/vendor"
        || rel_str == "assets/data/detection/magic/upstream"
        || rel_str == "hosts/main/src/formats/detection/fixtures/magic"
        || rel_str == "hosts/main/src/formats/detection/fixtures/droid/skeletons"
    {
        return true;
    }

    false
}

/// Recursively find all source files excluding target, vendor, old,
/// built, notes, generated, .git, data directories without code/Cargo.toml,
/// and third-party reference implementations.
pub fn find_files(dir: &Path) -> Result<DiscoveredFiles> {
    let mut out = DiscoveredFiles::default();
    find_files_internal(dir, dir, &mut out)?;
    Ok(out)
}

pub(crate) fn find_files_internal(
    root: &Path,
    dir: &Path,
    out: &mut DiscoveredFiles,
) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = path.file_name().and_then(|n| n.to_str());
        if path.is_dir() {
            let rel_path = path.strip_prefix(root).unwrap_or(&path);
            let rel_str = rel_path.to_string_lossy().replace('\\', "/");
            if should_skip_dir(dir, &path, &rel_str) {
                continue;
            }
            find_files_internal(root, &path, out)?;
        } else {
            let file_name = name.unwrap_or_default();
            if file_name.ends_with(".dockerignore") {
                continue;
            }
            let rel_path = path.strip_prefix(root).unwrap_or(&path);
            let rel_str = rel_path.to_string_lossy().replace('\\', "/");

            let ext = path.extension().and_then(|s| s.to_str());
            let ext_lower = ext.map(str::to_ascii_lowercase);
            let is_mini_wasmrt_header = ext == Some("h")
                && rel_str.starts_with("hosts/mini/")
                && (file_name.starts_with("wr_") || file_name.starts_with("wasm"));
            if ext == Some("rs") {
                out.rs_files.push(path);
            } else if ext == Some("scm") {
                out.scm_files.push(path);
            } else if ext == Some("py") {
                out.python_files.push(path);
            } else if ext == Some("sh") || ext == Some("bash") {
                out.shell_files.push(path);
            } else if ext == Some("wat") {
                out.wat_files.push(path);
            } else if ext == Some("sl3") || ext == Some("sr3") {
                out.stagel_files.push(path);
            } else if ext == Some("em3") {
                out.em3_files.push(path);
            } else if ext == Some("c") || ext == Some("S") || is_mini_wasmrt_header {
                out.c_asm_files.push(path);
            } else if matches!(
                ext_lower.as_deref(),
                Some("js" | "mjs" | "cjs" | "jsx")
            ) {
                out.js_files.push(path);
            } else if matches!(
                ext_lower.as_deref(),
                Some("ts" | "mts" | "cts" | "tsx")
            ) {
                out.ts_files.push(path);
            } else if ext_lower.as_deref() == Some("css") {
                out.css_files.push(path);
            } else if matches!(ext_lower.as_deref(), Some("html" | "htm")) {
                out.html_files.push(path);
            } else if matches!(ext_lower.as_deref(), Some("md" | "markdown")) {
                let is_excluded_md = file_name == "LICENSE.md"
                    || rel_str == "AGENTS.md"
                    || rel_str == "TRADEMARKS.md";
                if !is_excluded_md {
                    out.md_files.push(path);
                }
            } else if ext == Some("dockerfile")
                || file_name == "Dockerfile"
                || file_name.starts_with("Dockerfile.")
                || file_name.starts_with("Dockerfile-")
                || file_name == "Containerfile"
                || file_name.starts_with("Containerfile.")
                || file_name.starts_with("Containerfile-")
            {
                out.docker_files.push(path);
            } else if ext.is_none() {
                // Check if it is an extensionless script by reading the first line
                if let Ok(content) = fs::read_to_string(&path) {
                    let first_line =
                        content.lines().next().unwrap_or("").trim_end();
                    if first_line.starts_with("#!")
                        && !first_line.starts_with("#![")
                    {
                        if first_line == "#!/usr/bin/env bash" {
                            out.shell_files.push(path);
                        } else {
                            out.violations.push(Violation {
                                file: path.clone(),
                                line: 1,
                                message: format!(
                                    "Extensionless script shebang must be `#!/usr/bin/env bash`, found `{first_line}`"
                                ),
                            });
                            out.shell_files.push(path);
                        }
                    }
                }
            }
        }
    }
    Ok(())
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


    #[test]
    fn test_find_files_includes_compression_scripts_and_patches_scheme() {
        let temp_dir = std::env::temp_dir()
            .join(format!("test_find_files_coverage_{}", std::process::id()));
        fs::create_dir_all(&temp_dir).unwrap();

        // 1. Scheme patch under scripts/guix/patches/
        let patches_dir = temp_dir.join("scripts/guix/patches");
        fs::create_dir_all(&patches_dir).unwrap();
        let patch_file = patches_dir.join("abseil-cpp.scm");
        fs::write(&patch_file, ";;; test patch\n").unwrap();

        // 2. Extensionless script under formats/compression/fixtures/
        let comp_fixtures_dir =
            temp_dir.join("src/formats/compression/fixtures");
        fs::create_dir_all(&comp_fixtures_dir).unwrap();
        let test_compressors = comp_fixtures_dir.join("test-compressors");
        fs::write(&test_compressors, "#!/usr/bin/env bash\necho test\n")
            .unwrap();

        // 3. Python file in compression fixtures
        let oracle_py = comp_fixtures_dir.join("codec-oracle.py");
        fs::write(&oracle_py, "#!/usr/bin/env python3\n").unwrap();

        // 4. Other data directory without Cargo.toml (should be skipped)
        let other_data_dir = temp_dir.join("src/formats/other/data");
        fs::create_dir_all(&other_data_dir).unwrap();
        let other_file = other_data_dir.join("ignored.rs");
        fs::write(&other_file, "fn dummy() {}\n").unwrap();

        // 5. Vendor directory (should be skipped)
        let vendor_dir = temp_dir.join("vendor/some_crate");
        fs::create_dir_all(&vendor_dir).unwrap();
        let vendor_file = vendor_dir.join("lib.rs");
        fs::write(&vendor_file, "fn vendor() {}\n").unwrap();

        let DiscoveredFiles {
            rs_files,
            scm_files,
            shell_files,
            python_files,
            ..
        } = find_files(&temp_dir).unwrap();

        assert_eq!(scm_files, vec![patch_file]);
        assert_eq!(shell_files, vec![test_compressors]);
        assert_eq!(python_files, vec![oracle_py]);
        assert!(
            rs_files.is_empty(),
            "Other data and vendor should be excluded from rs_files"
        );

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn test_repo_find_files_covers_test_compressors_and_scheme_patches() {
        let repo_root = if let Ok(canon) = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
        {
            canon
        } else if let Ok(win_root) = std::env::var("CTB_WIN_TEST_ROOT") {
            let p = PathBuf::from(win_root);
            if !p.join("Cargo.toml").exists() {
                return;
            }
            p
        } else {
            return;
        };

        let DiscoveredFiles {
            scm_files,
            shell_files,
            ..
        } = find_files(&repo_root).unwrap();

        let has_test_compressors = shell_files.iter().any(|p| {
            p.ends_with("src/formats/compression/fixtures/test-compressors")
        });
        assert!(
            has_test_compressors,
            "find_files must include test-compressors in shell_files"
        );

        let has_generate_fixtures = shell_files.iter().any(|p| {
            p.ends_with("src/formats/compression/fixtures/generate-compression-fixtures")
        });
        assert!(
            has_generate_fixtures,
            "find_files must include generate-compression-fixtures in shell_files"
        );

        let patch_scm_count = scm_files
            .iter()
            .filter(|p| {
                p.to_string_lossy()
                    .replace('\\', "/")
                    .contains("scripts/guix/patches")
            })
            .count();
        assert!(
            patch_scm_count >= 80,
            "find_files must find all Scheme files in scripts/guix/patches, found {patch_scm_count}"
        );
    }

    #[test]
    fn test_find_files_skips_only_root_vendor_and_old_not_nested() {
        let temp_dir = std::env::temp_dir()
            .join(format!("test_find_files_paths_{}", std::process::id()));
        fs::create_dir_all(&temp_dir).unwrap();

        // 1. Root /vendor, /old, /target, /built should be skipped
        let root_vendor = temp_dir.join("vendor/some_pkg");
        fs::create_dir_all(&root_vendor).unwrap();
        fs::write(root_vendor.join("ignored.rs"), "fn ignored() {}\n").unwrap();

        let root_old = temp_dir.join("old/legacy");
        fs::create_dir_all(&root_old).unwrap();
        fs::write(root_old.join("old.rs"), "fn old() {}\n").unwrap();

        let root_target = temp_dir.join("target/debug");
        fs::create_dir_all(&root_target).unwrap();
        fs::write(root_target.join("target.rs"), "fn target() {}\n").unwrap();

        let root_built = temp_dir.join("built/assets");
        fs::create_dir_all(&root_built).unwrap();
        fs::write(root_built.join("built.rs"), "fn built() {}\n").unwrap();

        // 2. Nested directories with names "vendor", "old", "generated" should NOT be skipped
        let nested_vendor = temp_dir.join("src/my_crate/vendor");
        fs::create_dir_all(&nested_vendor).unwrap();
        let nested_vendor_rs = nested_vendor.join("included_vendor.rs");
        fs::write(&nested_vendor_rs, "fn included_vendor() {}\n").unwrap();

        let nested_old = temp_dir.join("scripts/old");
        fs::create_dir_all(&nested_old).unwrap();
        let nested_old_sh = nested_old.join("included_old.sh");
        fs::write(&nested_old_sh, "#!/usr/bin/env bash\necho included\n")
            .unwrap();

        let nested_gen = temp_dir.join("src/my_crate/generated");
        fs::create_dir_all(&nested_gen).unwrap();
        let nested_gen_rs = nested_gen.join("included_gen.rs");
        fs::write(&nested_gen_rs, "fn included_gen() {}\n").unwrap();

        // 3. Known external/generated directories SHOULD be skipped
        let ref_impl = temp_dir.join("docs/reference-implementations");
        fs::create_dir_all(&ref_impl).unwrap();
        fs::write(ref_impl.join("skipped_ref.rs"), "fn skipped() {}\n")
            .unwrap();

        let guix_gen = temp_dir.join("packaging/guix/generated");
        fs::create_dir_all(&guix_gen).unwrap();
        fs::write(guix_gen.join("skipped_guix.scm"), ";;; skipped\n").unwrap();

        // 4. Kaitai generated directory should NOT be skipped (license headers are verified)
        let kaitai_gen = temp_dir.join("src/formats/kaitai/generated");
        fs::create_dir_all(&kaitai_gen).unwrap();
        let kaitai_rs = kaitai_gen.join("included_kaitai.rs");
        fs::write(&kaitai_rs, "fn included() {}\n").unwrap();

        // 5. Data directory in folder with Cargo.toml should be skipped
        let crate_dir = temp_dir.join("src/crate_with_cargo");
        fs::create_dir_all(&crate_dir).unwrap();
        fs::write(crate_dir.join("Cargo.toml"), "[package]\nname = \"test\"\n")
            .unwrap();
        let crate_data = crate_dir.join("data");
        fs::create_dir_all(&crate_data).unwrap();
        fs::write(crate_data.join("sample.rs"), "fn sample() {}\n").unwrap();

        let DiscoveredFiles {
            rs_files,
            scm_files,
            shell_files,
            ..
        } = find_files(&temp_dir).unwrap();

        // Verify nested vendor, nested generated, and kaitai generated rs files are included
        assert!(
            rs_files.contains(&nested_vendor_rs),
            "Nested vendor/ must NOT be skipped"
        );
        assert!(
            rs_files.contains(&nested_gen_rs),
            "Nested generated/ in crate must NOT be skipped"
        );
        assert!(
            rs_files.contains(&kaitai_rs),
            "Kaitai generated/ must NOT be skipped"
        );
        assert_eq!(
            rs_files.len(),
            3,
            "Nested vendor, nested generated, and kaitai generated rs files should be found"
        );

        // Verify nested old shell script is included
        assert_eq!(
            shell_files,
            vec![nested_old_sh],
            "Nested old/ must NOT be skipped"
        );

        // Verify scm_files is empty (guix generated skipped)
        assert!(
            scm_files.is_empty(),
            "packaging/guix/generated must be skipped"
        );

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn test_mini_wasmrt_headers_strict_verbatim() {
        let temp_dir = std::env::temp_dir().join(format!(
            "test_mini_wasmrt_headers_{}",
            std::process::id()
        ));
        let mini_dir = temp_dir.join("hosts/mini");
        fs::create_dir_all(&mini_dir).unwrap();

        let mut allowed = BTreeSet::new();
        allowed.insert("AGPL-3.0-or-later".to_string());
        allowed.insert("Apache-2.0".to_string());

        let valid_h = mini_dir.join("wasmrt.h");
        fs::write(&valid_h, format!("{WASMRT_LICENSE_HEADER}\n#ifndef W\n#endif\n"))
            .unwrap();

        let valid_c = mini_dir.join("wr_v5.c");
        fs::write(
            &valid_c,
            format!("#include \"compat.h\"\n#define X 1\n{WASMRT_LICENSE_HEADER}\nint x;\n"),
        )
        .unwrap();

        let bad_c = mini_dir.join("wr_bad.c");
        fs::write(&bad_c, "// Copyright 2026 Abdi Moalim\nint y;\n").unwrap();

        let dup_c = mini_dir.join("wasm_dup.c");
        fs::write(
            &dup_c,
            format!("{WASMRT_LICENSE_HEADER}\n// Copyright 2026 Abdi Moalim\nint z;\n"),
        )
        .unwrap();

        let DiscoveredFiles { c_asm_files, .. } = find_files(&temp_dir).unwrap();
        assert!(c_asm_files.contains(&valid_h), "hosts/mini/wasmrt.h must be discovered");
        assert!(c_asm_files.contains(&valid_c), "hosts/mini/wr_v5.c must be discovered");

        let mut v = Vec::new();
        file_linters::lint_c_or_asm_file(&valid_h, &allowed, &mut v).unwrap();
        file_linters::lint_c_or_asm_file(&valid_c, &allowed, &mut v).unwrap();
        assert!(v.is_empty(), "valid wasmrt headers should pass: {v:?}");

        let mut v_bad = Vec::new();
        file_linters::lint_c_or_asm_file(&bad_c, &allowed, &mut v_bad).unwrap();
        assert_eq!(v_bad.len(), 1, "modified/partial header must fail");

        let mut v_dup = Vec::new();
        file_linters::lint_c_or_asm_file(&dup_c, &allowed, &mut v_dup).unwrap();
        assert_eq!(v_dup.len(), 1, "duplicate header must fail");

        fs::remove_dir_all(&temp_dir).ok();
    }
}
