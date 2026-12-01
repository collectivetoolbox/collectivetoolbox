#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# This file is part of Collective Toolbox, a database and document workspace and utilities.
# Copyright (C) 2026 Collective Toolbox Developers
# Contact: info@collectivetoolbox.com
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version.
#
# This program is distributed in the hope that it will be useful, but WITHOUT ANY
# WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR
# A PARTICULAR PURPOSE.  See the GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License along
# with this program.  If not, see <https://www.gnu.org/licenses/>.

import json
import os
import pathlib
import shutil
import stat
import subprocess
import tempfile
import unittest

REPO_ROOT = pathlib.Path(__file__).resolve().parents[1]


class DeployFlagsTests(unittest.TestCase):
    def test_deploy_help(self):
        res = subprocess.run(
            ["./deploy", "--help"],
            cwd=REPO_ROOT,
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(res.returncode, 0)
        self.assertIn("--target", res.stdout)
        self.assertIn("--no-build", res.stdout)
        self.assertIn("--reuse-built", res.stdout)
        self.assertIn("--dry-run", res.stdout)
        self.assertIn("--mock-artifacts", res.stdout)
        self.assertIn("--allow-dirty", res.stdout)
        self.assertIn("windows-x64", res.stdout)
        self.assertIn("freebsd-x64", res.stdout)
        self.assertIn("mac-x64", res.stdout)
        self.assertIn("mac-arm64", res.stdout)
        self.assertIn("mac-x86", res.stdout)
        self.assertIn("mac-x86-dtk", res.stdout)
        self.assertIn("mac-ppc", res.stdout)
        self.assertIn("--rotate-global-pass", res.stdout)
        self.assertIn("--new-global-pass-file", res.stdout)
        self.assertIn("--retries", res.stdout)

        plat_res = subprocess.run(
            ["./build", "--list-platforms"],
            cwd=REPO_ROOT,
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(plat_res.returncode, 0)
        listed = set(plat_res.stdout.splitlines())
        for expected in ("linux-x64", "linux-x86", "windows-x64", "freebsd-x64", "mac-x64", "mac-arm64", "mac-x86", "mac-x86-dtk", "mac-ppc"):
            self.assertIn(expected, listed)

    def test_linux_vm_help(self):
        res = subprocess.run(
            ["./scripts/vm", "linux", "--help"],
            cwd=REPO_ROOT,
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(res.returncode, 0)
        self.assertIn("test-deploy", res.stdout)
        self.assertIn("start", res.stdout)
        self.assertIn("snapshot", res.stdout)
        self.assertIn("ssh", res.stdout)

    def test_setup_linux_vm_image_help(self):
        res = subprocess.run(
            ["./scripts/setup-linux-vm-image", "--help"],
            cwd=REPO_ROOT,
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(res.returncode, 0)
        self.assertIn("--image", res.stdout)
        self.assertIn("--url", res.stdout)

    def test_setup_permissions_groups_help_without_root(self):
        res = subprocess.run(
            ["./scripts/setup-permissions-groups", "--help"],
            cwd=REPO_ROOT,
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(res.returncode, 0, res.stderr)
        self.assertIn("--server-user", res.stdout)
        self.assertIn("--deployer-user", res.stdout)

    def test_missing_vm_ssh_key_error(self):
        res = subprocess.run(
            ["./deploy", "--target", "vm", "--ssh-key", "/tmp/nonexistent-key-12345", "--allow-dirty"],
            cwd=REPO_ROOT,
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(res.returncode, 1)
        self.assertIn("VM SSH key not found at", res.stderr)

    def test_invalid_target_rejected_instead_of_live_fallback(self):
        res = subprocess.run(
            ["./deploy", "--target", "nonexistent-target-xyz", "--skip-clean", "--allow-dirty"],
            cwd=REPO_ROOT,
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(res.returncode, 1)
        self.assertIn("Invalid --target", res.stderr)

    def test_missing_config_dir_rejected(self):
        res = subprocess.run(
            ["./deploy", "--config-dir", "/tmp/nonexistent-ctb-cfg-99999", "--skip-clean", "--allow-dirty"],
            cwd=REPO_ROOT,
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(res.returncode, 1)
        self.assertIn("Configuration directory not found", res.stderr)

    def test_target_directory_reads_config_files(self):
        with tempfile.TemporaryDirectory() as cfg_dir:
            cfg = pathlib.Path(cfg_dir)
            (cfg / "ctb-deploy.username").write_text("deployer\n", encoding="utf-8")
            (cfg / "ctb-deploy.sudoer-username").write_text("sudoer\n", encoding="utf-8")
            (cfg / "ctb-deploy.server-username").write_text("server\n", encoding="utf-8")
            (cfg / "ctb-deploy.ip").write_text("127.0.0.1\n", encoding="utf-8")
            (cfg / "ctb-deploy.port").write_text("2224\n", encoding="utf-8")

            res = subprocess.run(
                [
                    "./deploy",
                    "--target",
                    cfg_dir,
                    "--ssh-key",
                    "/tmp/nonexistent-key-12345",
                    "--skip-clean",
                    "--allow-dirty",
                ],
                cwd=REPO_ROOT,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(res.returncode, 1)
            self.assertIn("SSH key specified at /tmp/nonexistent-key-12345 not found", res.stderr)

    def test_missing_option_argument_rejected(self):
        for flag in ("--target", "--config-dir", "--ssh-key", "--new-global-pass-file", "--retries"):
            res = subprocess.run(
                ["./deploy", "--allow-dirty", flag],
                cwd=REPO_ROOT,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(res.returncode, 1)
            self.assertIn("requires", res.stderr)

        res_bad_retries = subprocess.run(
            ["./deploy", "--allow-dirty", "--retries", "not-a-number"],
            cwd=REPO_ROOT,
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(res_bad_retries.returncode, 1)
        self.assertIn("non-negative integer", res_bad_retries.stderr)

    def test_no_build_rejects_missing_binary(self):
        with tempfile.NamedTemporaryFile() as key_file:
            res = subprocess.run(
                [
                    "./deploy",
                    "--target", "vm",
                    "--ssh-key", key_file.name,
                    "--no-build",
                    "--allow-dirty",
                ],
                cwd=REPO_ROOT,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertNotEqual(res.returncode, 0)
            self.assertTrue(
                "Cannot use --no-build" in res.stderr
                or "Stale binary rejected" in res.stderr
                or "Error: Binary for target" in res.stderr,
                res.stderr,
            )

    def test_dirty_working_tree_rejected(self):
        with tempfile.NamedTemporaryFile(dir=REPO_ROOT, prefix="test_dirty_"):
            res = subprocess.run(
                ["./deploy", "--target", "vm"],
                cwd=REPO_ROOT,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(res.returncode, 1)
            self.assertIn("unstaged or uncommitted changes", res.stderr)

    def test_dirty_working_tree_allowed_with_flag(self):
        with tempfile.NamedTemporaryFile(dir=REPO_ROOT, prefix="test_dirty_"):
            res = subprocess.run(
                ["./deploy", "--target", "vm", "--allow-dirty", "--ssh-key", "/tmp/nonexistent-key-12345"],
                cwd=REPO_ROOT,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(res.returncode, 1)
            self.assertNotIn("unstaged or uncommitted changes", res.stderr)
            self.assertIn("VM SSH key not found at", res.stderr)

    def test_cross_target_binary_commit_extraction(self):
        expected_sha = "0123456789abcdef0123456789abcdef01234567"
        with tempfile.TemporaryDirectory() as tmpdir:
            tmp = pathlib.Path(tmpdir)

            # Non-executable mock PE/cross binary with single embedded ctb-build-info marker
            valid_pe = tmp / "ctoolbox.exe"
            valid_pe.write_bytes(
                b"MZ\x90\x00\x03\x00\x00\x00ctoolbox 0.1.0 (build "
                + expected_sha.encode("ascii")
                + b")\x00trailing"
            )
            res_ok = subprocess.run(
                [
                    "bash",
                    "-c",
                    'source ./scripts/run-dev-ctb && ctb_binary_commit "$1"',
                    "_",
                    str(valid_pe),
                ],
                cwd=REPO_ROOT,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(res_ok.returncode, 0, res_ok.stderr)
            self.assertEqual(res_ok.stdout.strip(), expected_sha)

            # Ambiguous binary with two different markers must be rejected
            ambiguous_pe = tmp / "ambiguous.exe"
            ambiguous_pe.write_bytes(
                b"MZ (build 0123456789abcdef0123456789abcdef01234567) "
                b"(build fedcba9876543210fedcba9876543210fedcba98)"
            )
            res_bad = subprocess.run(
                [
                    "bash",
                    "-c",
                    'source ./scripts/run-dev-ctb && ctb_binary_commit "$1"',
                    "_",
                    str(ambiguous_pe),
                ],
                cwd=REPO_ROOT,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertNotEqual(res_bad.returncode, 0)

    def test_deploy_rejects_existing_version_tag_when_not_dry_run(self):
        # Verify Cargo.toml version lookup + early tag collision guard logic
        meta = subprocess.check_output(
            ["cargo", "metadata", "--format-version=1", "--no-deps"],
            cwd=REPO_ROOT,
            text=True,
        )
        pkgs = json.loads(meta)["packages"]
        ctb_ver = next(p["version"] for p in pkgs if p["name"] == "ctoolbox")
        tag_name = f"v{ctb_ver}"
        tag_exists = (
            subprocess.run(
                ["git", "rev-parse", "-q", "--verify", f"refs/tags/{tag_name}"],
                cwd=REPO_ROOT,
                capture_output=True,
                check=False,
            ).returncode
            == 0
        )
        if tag_exists:
            with tempfile.TemporaryDirectory() as cfg_dir:
                cfg = pathlib.Path(cfg_dir)
                for name, val in (
                    ("username", "deployer"),
                    ("sudoer-username", "sudoer"),
                    ("server-username", "server"),
                    ("ip", "127.0.0.1"),
                    ("port", "2224"),
                    ("global-graph-pass", "pass123"),
                    ("key", "dummy-key"),
                ):
                    (cfg / f"ctb-deploy.{name}").write_text(f"{val}\n", encoding="utf-8")
                res = subprocess.run(
                    [
                        "./deploy",
                        "quick",
                        "--target",
                        cfg_dir,
                        "--no-build",
                        "--allow-dirty",
                    ],
                    cwd=REPO_ROOT,
                    capture_output=True,
                    text=True,
                    check=False,
                )
                self.assertEqual(res.returncode, 1)
                self.assertIn(f"Git tag '{tag_name}' already exists", res.stderr)

    def test_backup_server_help_and_flag_validation(self):
        res = subprocess.run(
            ["./scripts/backup-server", "--help"],
            cwd=REPO_ROOT,
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(res.returncode, 0, res.stderr)
        self.assertIn("--dest", res.stdout)
        self.assertIn("--exclude-releases", res.stdout)
        self.assertIn("--stop-service", res.stdout)
        self.assertIn("/var", res.stdout)

        # Reject destination inside git repository without creating it
        inside_repo_dest = REPO_ROOT / "tmp_should_not_be_created_backup_dir"
        with tempfile.TemporaryDirectory() as cfg_dir:
            cfg = pathlib.Path(cfg_dir)
            for name, val in (
                ("username", "deployer"),
                ("sudoer-username", "sudoer"),
                ("server-username", "server"),
                ("ip", "127.0.0.1"),
                ("port", "2224"),
            ):
                (cfg / f"ctb-deploy.{name}").write_text(f"{val}\n", encoding="utf-8")
            key_path = cfg / "ctb-deploy.key"
            key_path.write_text("dummy-key\n", encoding="utf-8")

            res_inside = subprocess.run(
                [
                    "./scripts/backup-server",
                    "--target",
                    cfg_dir,
                    "--dest",
                    str(inside_repo_dest),
                ],
                cwd=REPO_ROOT,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(res_inside.returncode, 1)
            self.assertIn("must be outside the git repository", res_inside.stderr)
            self.assertFalse(inside_repo_dest.exists())

    def test_backup_server_syncs_home_and_excludes_os_dirs_and_ephemeral_cache(self):
        with tempfile.TemporaryDirectory() as tmpdir:
            tmp = pathlib.Path(tmpdir)
            remote_root = tmp / "mock_remote_fs"
            # Populate mock remote /home and mock remote /var (which must NEVER be backed up)
            server_home = remote_root / "home" / "ctb-server"
            deployer_home = remote_root / "home" / "ctb-deployer"
            (server_home / ".local" / "share" / "collectivetoolbox" / "graphs" / "1").mkdir(
                parents=True
            )
            (
                server_home
                / ".local"
                / "share"
                / "collectivetoolbox"
                / "graphs"
                / "1"
                / "node.bin"
            ).write_bytes(b"important-graph-bytes")
            users_db = (
                server_home / ".local" / "share" / "collectivetoolbox" / "users.db"
            )
            users_db.write_bytes(b"users-db-v1-00")
            fixed_mtime = (1700000000, 1700000000)
            os.utime(users_db, fixed_mtime)
            (
                server_home / ".local" / "share" / "collectivetoolbox" / "setup_token"
            ).write_text("ephemeral-token\n", encoding="utf-8")
            (
                server_home / ".local" / "share" / "collectivetoolbox" / "releases" / "bh"
            ).mkdir(parents=True)
            (
                server_home
                / ".local"
                / "share"
                / "collectivetoolbox"
                / "releases"
                / "bh"
                / "chunk.br"
            ).write_bytes(b"release-chunk")
            (
                server_home / ".cache" / "collectivetoolbox" / "downloads_cache"
            ).mkdir(parents=True)
            (
                server_home
                / ".cache"
                / "collectivetoolbox"
                / "downloads_cache"
                / "stale.tar.gz"
            ).write_bytes(b"disposable-cache")
            deployer_home.mkdir(parents=True)
            (deployer_home / ".bashrc").write_text("# deployer rc\n", encoding="utf-8")

            (remote_root / "var" / "log").mkdir(parents=True)
            (remote_root / "var" / "log" / "syslog").write_text(
                "os-log-do-not-backup\n", encoding="utf-8"
            )

            # Create mock ssh + rsync wrapper bin directory (no network ports used!)
            bin_dir = tmp / "mock_bin"
            bin_dir.mkdir()
            real_rsync = subprocess.check_output(["which", "rsync"], text=True).strip()

            mock_ssh = bin_dir / "ssh"
            mock_ssh.write_text(
                f"""#!/usr/bin/env bash
set -euo pipefail
# Skip ssh flags to get user@host and command
while [[ $# -gt 0 ]]; do
    case "$1" in
        -i|-p|-o) shift 2 ;;
        -*) shift ;;
        *) break ;;
    esac
done
shift # user@host
cmd="${{*:-}}"
if [[ "$cmd" == "sudo -n true" ]]; then
    exit 0
fi
if [[ "$cmd" == sudo\\ -n\\ test\\ -d\\ * ]]; then
    rel_path="${{cmd#sudo -n test -d }}"
    rel_path="${{rel_path#\'}}"
    rel_path="${{rel_path%\'}}"
    [[ -d "{remote_root}${{rel_path}}" ]]
    exit $?
fi
exit 0
""",
                encoding="utf-8",
            )
            mock_ssh.chmod(mock_ssh.stat().st_mode | stat.S_IXUSR)

            rsync_log = tmp / "rsync_invocations.jsonl"
            mock_rsync = bin_dir / "rsync"
            mock_rsync.write_text(
                f"""#!/usr/bin/env python3
import json, os, subprocess, sys
with open({str(rsync_log)!r}, "a", encoding="utf-8") as logf:
    logf.write(json.dumps(sys.argv[1:]) + "\\n")
args = []
i = 1
while i < len(sys.argv):
    a = sys.argv[i]
    if a == "-e":
        i += 2
        continue
    if a.startswith("--rsync-path="):
        i += 1
        continue
    if ":" in a and not a.startswith("-"):
        _, remote_path = a.split(":", 1)
        args.append({str(remote_root)!r} + remote_path)
    else:
        args.append(a)
    i += 1
rc = subprocess.call([{real_rsync!r}] + args)
# Simulate a live same-size, same-mtime edit right after Pass 1 (e.g. mmap/same-second DB write)
if "--checksum" not in sys.argv[1:]:
    db_path = {str(users_db)!r}
    with open(db_path, "wb") as f:
        f.write(b"users-db-v2-99")
    os.utime(db_path, (1700000000, 1700000000))
sys.exit(rc)
""",
                encoding="utf-8",
            )
            mock_rsync.chmod(mock_rsync.stat().st_mode | stat.S_IXUSR)

            cfg = tmp / "cfg"
            cfg.mkdir()
            (cfg / "ctb-deploy.username").write_text("ctb-deployer\n", encoding="utf-8")
            (cfg / "ctb-deploy.sudoer-username").write_text("ctb-sudoer\n", encoding="utf-8")
            (cfg / "ctb-deploy.server-username").write_text("ctb-server\n", encoding="utf-8")
            (cfg / "ctb-deploy.ip").write_text("198.51.100.10\n", encoding="utf-8")
            (cfg / "ctb-deploy.port").write_text("22\n", encoding="utf-8")
            (cfg / "ctb-deploy.key").write_text("mock-key\n", encoding="utf-8")

            backup_dest = tmp / "backup_out"
            env = os.environ.copy()
            env["PATH"] = f"{bin_dir}:{env['PATH']}"

            res = subprocess.run(
                [
                    "./scripts/backup-server",
                    "--target",
                    str(cfg),
                    "--exclude-releases",
                    str(backup_dest),
                ],
                cwd=REPO_ROOT,
                env=env,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(res.returncode, 0, res.stderr)

            # Verify two full passes over /home/: Pass 1 without --checksum, Pass 2 with --checksum
            invocations = [
                json.loads(line)
                for line in rsync_log.read_text(encoding="utf-8").splitlines()
                if line.strip()
            ]
            self.assertEqual(len(invocations), 2, invocations)
            self.assertNotIn("--checksum", invocations[0])
            self.assertIn("--checksum", invocations[1])
            for inv in invocations:
                self.assertNotIn("-avz", inv)
                self.assertNotIn("-a", inv)

            # Same-size, same-mtime edit to users.db after Pass 1 must be caught by Pass 2 --checksum
            self.assertEqual(
                (
                    backup_dest
                    / "home"
                    / "ctb-server"
                    / ".local"
                    / "share"
                    / "collectivetoolbox"
                    / "users.db"
                ).read_bytes(),
                b"users-db-v2-99",
            )

            # /home accounts & graph data backed up
            self.assertEqual(
                (
                    backup_dest
                    / "home"
                    / "ctb-server"
                    / ".local"
                    / "share"
                    / "collectivetoolbox"
                    / "graphs"
                    / "1"
                    / "node.bin"
                ).read_bytes(),
                b"important-graph-bytes",
            )
            self.assertTrue((backup_dest / "home" / "ctb-deployer" / ".bashrc").is_file())

            # /var and OS folders NEVER backed up
            self.assertFalse((backup_dest / "var").exists())

            # Ephemeral cache/tokens and --exclude-releases respected
            self.assertFalse(
                (
                    backup_dest
                    / "home"
                    / "ctb-server"
                    / ".cache"
                    / "collectivetoolbox"
                    / "downloads_cache"
                ).exists()
            )
            self.assertFalse(
                (
                    backup_dest
                    / "home"
                    / "ctb-server"
                    / ".local"
                    / "share"
                    / "collectivetoolbox"
                    / "setup_token"
                ).exists()
            )
            self.assertFalse(
                (
                    backup_dest
                    / "home"
                    / "ctb-server"
                    / ".local"
                    / "share"
                    / "collectivetoolbox"
                    / "releases"
                ).exists()
            )

            # Metadata manifest recorded
            meta = json.loads((backup_dest / "backup-metadata.json").read_text(encoding="utf-8"))
            self.assertEqual(meta["scope"], "/home")
            self.assertIn("/var", meta["excluded_os_dirs"])
            self.assertTrue(meta["exclude_releases"])

    def test_backup_server_stop_service_reunlocks_global_user_and_handles_spaces_in_key_and_root_sudoer(
        self,
    ):
        with tempfile.TemporaryDirectory() as tmpdir:
            tmp = pathlib.Path(tmpdir)
            remote_root = tmp / "mock_remote"
            server_home = remote_root / "home" / "ctb-server"
            deployer_home = remote_root / "home" / "ctb-deployer"
            (server_home / ".local" / "share" / "collectivetoolbox").mkdir(parents=True)
            (server_home / ".local" / "share" / "collectivetoolbox" / "users.db").write_bytes(
                b"cold-db"
            )
            deployer_home.mkdir(parents=True)
            (deployer_home / "note.txt").write_text("ok\n", encoding="utf-8")
            # Note: sudoer_user is 'root', so /home/root intentionally does NOT exist!

            ssh_events_log = tmp / "ssh_events.jsonl"
            bin_dir = tmp / "mock_bin"
            bin_dir.mkdir()
            real_rsync = subprocess.check_output(["which", "rsync"], text=True).strip()

            mock_ssh = bin_dir / "ssh"
            mock_ssh.write_text(
                f"""#!/usr/bin/env python3
import json, os, pathlib, sys

args = sys.argv[1:]
i = 0
while i < len(args):
    a = args[i]
    if a in ("-i", "-p", "-o"):
        i += 2
    elif a.startswith("-"):
        i += 1
    else:
        break

target = args[i]
remote_cmd = " ".join(args[i + 1:])
stdin_data = ""
if "setup-global-user" in remote_cmd or remote_cmd == "bash":
    stdin_data = sys.stdin.read()

with open({str(ssh_events_log)!r}, "a", encoding="utf-8") as logf:
    logf.write(json.dumps({{"target": target, "cmd": remote_cmd, "stdin": stdin_data}}) + "\\n")

if remote_cmd == "sudo -n true":
    # Simulate non-NOPASSWD sudo so fallback per-user sync is exercised
    sys.exit(1)

if remote_cmd.startswith("test -d "):
    rel = remote_cmd[len("test -d "):].strip().strip("'")
    exists = pathlib.Path({str(remote_root)!r} + rel).is_dir()
    sys.exit(0 if exists else 1)

if "setup-global-user" in remote_cmd:
    payload = json.loads(stdin_data)
    assert payload == {{"password": "secret-global-pass-xyz"}}, payload
    print("ctoolbox.service restarted and global graph user re-unlocked successfully.")
    sys.exit(0)

sys.exit(0)
""",
                encoding="utf-8",
            )
            mock_ssh.chmod(mock_ssh.stat().st_mode | stat.S_IXUSR)

            mock_rsync = bin_dir / "rsync"
            mock_rsync.write_text(
                f"""#!/usr/bin/env python3
import subprocess, sys
args = []
i = 1
while i < len(sys.argv):
    a = sys.argv[i]
    if a == "-e":
        rsh = sys.argv[i + 1]
        assert "'/" in rsh and "key with spaces" in rsh, f"Expected quoted key path in -e: {{rsh}}"
        i += 2
        continue
    if ":" in a and not a.startswith("-"):
        _, remote_path = a.split(":", 1)
        args.append({str(remote_root)!r} + remote_path)
    else:
        args.append(a)
    i += 1
sys.exit(subprocess.call([{real_rsync!r}] + args))
""",
                encoding="utf-8",
            )
            mock_rsync.chmod(mock_rsync.stat().st_mode | stat.S_IXUSR)

            cfg = tmp / "cfg"
            cfg.mkdir()
            (cfg / "ctb-deploy.username").write_text("ctb-deployer\n", encoding="utf-8")
            (cfg / "ctb-deploy.sudoer-username").write_text("root\n", encoding="utf-8")
            (cfg / "ctb-deploy.server-username").write_text("ctb-server\n", encoding="utf-8")
            (cfg / "ctb-deploy.ip").write_text("198.51.100.11\n", encoding="utf-8")
            (cfg / "ctb-deploy.port").write_text("22\n", encoding="utf-8")
            (cfg / "ctb-deploy.global-graph-pass").write_text(
                "secret-global-pass-xyz\n", encoding="utf-8"
            )

            key_dir = tmp / "dir with spaces"
            key_dir.mkdir()
            spaced_key = key_dir / "key with spaces"
            spaced_key.write_text("mock-private-key\n", encoding="utf-8")

            backup_dest = tmp / "cold_backup_out"
            env = os.environ.copy()
            env["PATH"] = f"{bin_dir}:{env['PATH']}"

            res = subprocess.run(
                [
                    "./scripts/backup-server",
                    "--target",
                    str(cfg),
                    "--ssh-key",
                    str(spaced_key),
                    "--stop-service",
                    str(backup_dest),
                ],
                cwd=REPO_ROOT,
                env=env,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(res.returncode, 0, f"stdout={res.stdout}\nstderr={res.stderr}")
            self.assertIn("Skipping /home/root", res.stdout)
            self.assertTrue(
                (
                    backup_dest
                    / "home"
                    / "ctb-server"
                    / ".local"
                    / "share"
                    / "collectivetoolbox"
                    / "users.db"
                ).is_file()
            )
            self.assertFalse((backup_dest / "home" / "root").exists())

            events = [
                json.loads(ln)
                for ln in ssh_events_log.read_text(encoding="utf-8").splitlines()
                if ln.strip()
            ]
            # Service must be stopped before sync and re-unlocked via stdin (never in cmd) on exit
            self.assertTrue(
                any("systemctl --user stop ctoolbox" in ev["stdin"] for ev in events),
                events,
            )
            unlock_events = [ev for ev in events if "setup-global-user" in ev["cmd"]]
            self.assertEqual(len(unlock_events), 1, events)
            self.assertNotIn("secret-global-pass-xyz", unlock_events[0]["cmd"])
            self.assertIn("secret-global-pass-xyz", unlock_events[0]["stdin"])

    def test_deploy_version_bump_locks_cargo_lock_skips_stale_noise_and_passes_clean_targets(
        self,
    ):
        with tempfile.TemporaryDirectory() as tmpdir:
            tmp = pathlib.Path(tmpdir)
            repo = tmp / "repo"
            (repo / "scripts").mkdir(parents=True)
            (repo / "built" / "linux-x64").mkdir(parents=True)

            # Copy deploy and run-dev-ctb into isolated temp git repo
            deploy_dst = repo / "deploy"
            deploy_dst.write_text(
                (REPO_ROOT / "deploy").read_text(encoding="utf-8"), encoding="utf-8"
            )
            deploy_dst.chmod(0o755)
            (repo / "scripts" / "run-dev-ctb").write_text(
                (REPO_ROOT / "scripts" / "run-dev-ctb").read_text(encoding="utf-8"),
                encoding="utf-8",
            )
            (repo / "scripts" / "remote-server-helpers.sh").write_text(
                (REPO_ROOT / "scripts" / "remote-server-helpers.sh").read_text(encoding="utf-8"),
                encoding="utf-8",
            )

            # Seed stale/unversioned binaries in built/linux-x64 to verify no noise by default
            (repo / "built" / "linux-x64" / "ctoolbox").write_bytes(
                b"\x7fELF-legacy-no-build-marker"
            )
            (repo / "built" / "linux-x64" / "ctoolbox-installer").write_bytes(
                b"\x7fELF-legacy-installer-no-marker"
            )
            (repo / "built" / "ctoolbox.rsrc").write_bytes(b"rsrc-stub")

            (repo / "Cargo.toml").write_text(
                '[package]\nname = "ctoolbox"\nversion = "0.1.49"\nedition = "2024"\n',
                encoding="utf-8",
            )
            (repo / "Cargo.lock").write_text(
                'version = 4\n\n[[package]]\nname = "ctoolbox"\nversion = "0.1.49"\n',
                encoding="utf-8",
            )
            (repo / ".gitignore").write_text("/built/\n", encoding="utf-8")

            build_args_log = tmp / "build_args.jsonl"
            cargo_args_log = tmp / "cargo_args.jsonl"
            mock_build = repo / "build"
            mock_build.write_text(
                f"""#!/usr/bin/env python3
import json, sys
with open({str(build_args_log)!r}, "a", encoding="utf-8") as f:
    f.write(json.dumps(sys.argv[1:]) + "\\n")
# Exit cleanly with sentinel error so deploy stops right after ./build invocation
sys.stderr.write("SENTINEL_STOP_AFTER_BUILD\\n")
sys.exit(42)
""",
                encoding="utf-8",
            )
            mock_build.chmod(0o755)

            bin_dir = tmp / "mock_bin"
            bin_dir.mkdir()
            mock_cargo = bin_dir / "cargo"
            mock_cargo.write_text(
                f"""#!/usr/bin/env python3
import json, pathlib, re, sys
args = sys.argv[1:]
with open({str(cargo_args_log)!r}, "a", encoding="utf-8") as f:
    f.write(json.dumps(args) + "\\n")
if args and args[0] == "metadata":
    toml_txt = pathlib.Path("Cargo.toml").read_text(encoding="utf-8")
    m = re.search(r'^version\\s*=\\s*"([^"]+)"', toml_txt, re.M)
    ver = m.group(1) if m else "0.0.0"
    # Real cargo metadata ONLY updates Cargo.lock when --no-deps is NOT passed!
    if "--no-deps" not in args:
        lock_path = pathlib.Path("Cargo.lock")
        lock_txt = lock_path.read_text(encoding="utf-8")
        lock_txt = re.sub(
            r'(name = "ctoolbox"\\nversion = ")[^"]+(")',
            r"\\g<1>" + ver + r"\\g<2>",
            lock_txt,
        )
        lock_path.write_text(lock_txt, encoding="utf-8")
    print(json.dumps({{"packages": [{{"name": "ctoolbox", "version": ver}}]}}))
    sys.exit(0)
if args and args[0] == "clean":
    sys.exit(0)
sys.exit(0)
""",
                encoding="utf-8",
            )
            mock_cargo.chmod(0o755)

            subprocess.run(["git", "init", "-q"], cwd=repo, check=True)
            subprocess.run(
                ["git", "config", "user.email", "test@example.com"], cwd=repo, check=True
            )
            subprocess.run(["git", "config", "user.name", "Test"], cwd=repo, check=True)
            subprocess.run(
                ["git", "add", "Cargo.toml", "Cargo.lock", ".gitignore", "deploy", "build", "scripts"],
                cwd=repo,
                check=True,
            )
            subprocess.run(["git", "commit", "-q", "-m", "init"], cwd=repo, check=True)

            cfg = tmp / "cfg"
            cfg.mkdir()
            for name, val in (
                ("username", "deployer"),
                ("sudoer-username", "sudoer"),
                ("server-username", "server"),
                ("ip", "127.0.0.1"),
                ("port", "2224"),
                ("global-graph-pass", "pass123"),
                ("key", "dummy-key"),
            ):
                (cfg / f"ctb-deploy.{name}").write_text(f"{val}\n", encoding="utf-8")

            env = os.environ.copy()
            env["PATH"] = f"{bin_dir}:{env['PATH']}"

            # 1) Default ./deploy quick --clean: bumps Cargo.toml + Cargo.lock in one commit,
            #    emits ZERO stale/metadata noise, and passes --clean-targets to ./build.
            res_clean = subprocess.run(
                ["./deploy", "quick", "--clean", "--target", str(cfg)],
                cwd=repo,
                env=env,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(res_clean.returncode, 42, res_clean.stderr)
            self.assertIn("SENTINEL_STOP_AFTER_BUILD", res_clean.stderr)
            self.assertNotIn("Cannot read build metadata", res_clean.stderr)
            self.assertNotIn("binaries are stale", res_clean.stdout)
            self.assertIn('version = "0.1.50"', (repo / "Cargo.toml").read_text(encoding="utf-8"))
            self.assertIn('version = "0.1.50"', (repo / "Cargo.lock").read_text(encoding="utf-8"))
            git_status = subprocess.check_output(
                ["git", "status", "--porcelain"], cwd=repo, text=True
            ).strip()
            self.assertEqual(git_status, "", "Cargo.lock must be clean/committed after version bump")

            build_calls = [
                json.loads(ln)
                for ln in build_args_log.read_text(encoding="utf-8").splitlines()
                if ln.strip()
            ]
            self.assertEqual(len(build_calls), 1)
            self.assertIn("--clean-targets", build_calls[0])

            # 2) ./deploy quick --reuse-built: probes binaries cleanly WITHOUT raw
            #    'Cannot read build metadata' stderr noise, while reporting structured staleness.
            res_reuse = subprocess.run(
                ["./deploy", "quick", "--reuse-built", "--dry-run", "--target", str(cfg)],
                cwd=repo,
                env=env,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(res_reuse.returncode, 42, res_reuse.stderr)
            self.assertNotIn("Cannot read build metadata", res_reuse.stderr)
            self.assertIn("Target 'linux-x64' binaries are stale", res_reuse.stdout)
            build_calls = [
                json.loads(ln)
                for ln in build_args_log.read_text(encoding="utf-8").splitlines()
                if ln.strip()
            ]
            self.assertEqual(len(build_calls), 2)
            self.assertNotIn("--clean-targets", build_calls[1])

    def test_build_per_target_clean_and_low_disk_guard(self):
        with tempfile.TemporaryDirectory() as tmpdir:
            tmp = pathlib.Path(tmpdir)
            repo = tmp / "repo"
            (repo / ".cargo").mkdir(parents=True)
            (repo / ".cargo" / "config.default.toml").write_text("", encoding="utf-8")
            (repo / "built" / "v86_out" / "build").mkdir(parents=True)
            (repo / "built" / "v86_out" / "bios").mkdir(parents=True)
            (repo / "built" / "v86_out" / "build" / "v86.wasm").write_bytes(b"wasm")
            (repo / "built" / "v86_out" / "bios" / "seabios.bin").write_bytes(b"bios")
            (repo / "built" / "v86_out" / "bios" / "vgabios.bin").write_bytes(b"vga")
            (repo / "built" / "ctoolbox.rsrc").write_bytes(b"rsrc")

            build_dst = repo / "build"
            build_dst.write_text(
                (REPO_ROOT / "build").read_text(encoding="utf-8"), encoding="utf-8"
            )
            build_dst.chmod(0o755)

            cargo_log = tmp / "cargo_clean_calls.jsonl"
            bin_dir = tmp / "mock_bin"
            bin_dir.mkdir()

            mock_cargo = bin_dir / "cargo"
            mock_cargo.write_text(
                f"""#!/usr/bin/env python3
import json, pathlib, shutil, sys
args = sys.argv[1:]
with open({str(cargo_log)!r}, "a", encoding="utf-8") as f:
    f.write(json.dumps(args) + "\\n")
if args and args[0] in ("build", "rustc"):
    bin_name = args[args.index("--bin") + 1]
    if "--target" in args:
        raw_target = args[args.index("--target") + 1]
        target = pathlib.Path(raw_target).stem if raw_target.endswith(".json") else raw_target
        out_dir = pathlib.Path("target") / target / "release"
    else:
        out_dir = pathlib.Path("target") / "release"
    out_dir.mkdir(parents=True, exist_ok=True)
    # Also create shared host build dir to verify per-target clean preserves it!
    (pathlib.Path("target") / "release" / "build").mkdir(parents=True, exist_ok=True)
    (out_dir / bin_name).write_bytes(b"\\x7fELF-static")
    sys.exit(0)
if args and args[0] == "clean":
    if "--target" in args:
        triple = args[args.index("--target") + 1]
        assert (pathlib.Path("target") / "release" / "build").is_dir()
        tdir = pathlib.Path("target") / triple
        if tdir.is_dir():
            shutil.rmtree(tdir)
    else:
        tdir = pathlib.Path("target")
        if tdir.is_dir():
            shutil.rmtree(tdir)
    sys.exit(0)
sys.exit(0)
""",
                encoding="utf-8",
            )
            mock_cargo.chmod(0o755)

            for tool, out_txt in (
                ("ldd", "statically linked\n"),
                ("file", "ELF 64-bit LSB executable, statically linked\n"),
            ):
                p = bin_dir / tool
                p.write_text(
                    f"#!/usr/bin/env bash\nprintf '%s' {out_txt!r}\n", encoding="utf-8"
                )
                p.chmod(0o755)

            env = os.environ.copy()
            env["PATH"] = f"{bin_dir}:{env['PATH']}"

            # Case 1: --clean-targets cleans per-target triple between targets, then full cargo clean at end
            res1 = subprocess.run(
                [
                    "./build",
                    "--release",
                    "--no-docs",
                    "--skip-codegen",
                    "--no-lints",
                    "--no-tests",
                    "--clean-targets",
                    "linux-x64",
                    "linux-x86",
                ],
                cwd=repo,
                env=env,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(res1.returncode, 0, res1.stderr)
            calls1 = [
                json.loads(ln)
                for ln in cargo_log.read_text(encoding="utf-8").splitlines()
                if ln.strip()
            ]
            clean_calls1 = [c for c in calls1 if c[0] == "clean"]
            self.assertEqual(
                clean_calls1,
                [
                    ["clean", "--target", "x86_64-unknown-linux-musl"],
                    ["clean", "--target", "i586-unknown-linux-musl"],
                    ["clean"],
                ],
            )
            self.assertTrue((repo / "built" / "linux-x64" / "ctoolbox").is_file())
            self.assertTrue((repo / "built" / "linux-x86" / "ctoolbox").is_file())

            # Case 2: Without --clean-targets, when free disk space < CTB_MIN_FREE_KIB,
            # stale other-target dirs AND completed intermediate target dirs are reclaimed automatically!
            cargo_log.unlink()
            (repo / "target" / "x86_64-win7-windows-gnu").mkdir(parents=True)
            env_low_disk = env.copy()
            # Set threshold above any realistic disk so low-disk eviction triggers deterministically
            env_low_disk["CTB_MIN_FREE_KIB"] = str(10**15)
            res2 = subprocess.run(
                [
                    "./build",
                    "--release",
                    "--no-docs",
                    "--skip-codegen",
                    "--no-lints",
                    "--no-tests",
                    "linux-x64",
                    "linux-x86",
                ],
                cwd=repo,
                env=env_low_disk,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(res2.returncode, 0, res2.stderr)
            calls2 = [
                json.loads(ln)
                for ln in cargo_log.read_text(encoding="utf-8").splitlines()
                if ln.strip()
            ]
            clean_calls2 = [c for c in calls2 if c[0] == "clean"]
            self.assertIn(
                ["clean", "--target", "x86_64-win7-windows-gnu"], clean_calls2
            )
            self.assertIn(
                ["clean", "--target", "x86_64-unknown-linux-musl"], clean_calls2
            )

            # Case 3: mac-amd64 normalizes to mac-x64, and consecutive mac-x86 + mac-x86-dtk
            # retain target/i686-apple-darwin8 between them even under --clean-targets, passing
            # -Wl,-tiger_dtk_thread_state via cargo rustc only for mac-x86-dtk!
            cargo_log.unlink()
            (repo / "built" / "macos-sysroot" / "usr" / "lib").mkdir(parents=True)
            (repo / "built" / "macos-sysroot" / "usr" / "lib" / "libSystem.B.dylib").write_bytes(b"stub")
            (repo / "built" / "macos-sysroot" / "usr" / "lib" / "libSystem.B.tbd").write_text("targets: [ i386-macos, ppc-macos, x86_64-macos, arm64-macos ]\n", encoding="utf-8")
            (repo / "built" / "macos-sysroot" / "usr" / "lib" / "libctb_darwin_legacy_shim.a").write_bytes(b"shim")
            (repo / "built" / "macos-sysroot" / "usr" / "lib" / "libctb_darwin_legacy_shim_ppc.a").write_bytes(b"ppcshim")
            (repo / "built" / "macos-sysroot" / "rust-src" / "library").mkdir(parents=True)
            (repo / "src" / "build_support" / "macos").mkdir(parents=True)
            (repo / "src" / "build_support" / "macos" / "i686-apple-darwin8.json").write_text("{}", encoding="utf-8")
            (repo / "src" / "build_support" / "macos" / "powerpc-apple-darwin8.json").write_text("{}", encoding="utf-8")

            res3 = subprocess.run(
                [
                    "./build",
                    "--release",
                    "--no-docs",
                    "--skip-codegen",
                    "--no-lints",
                    "--no-tests",
                    "--clean-targets",
                    "mac-amd64",
                    "mac-aarch64",
                    "mac-x86",
                    "mac-x86-dtk",
                    "mac-powerpc",
                ],
                cwd=repo,
                env=env,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(res3.returncode, 0, res3.stderr)
            calls3 = [
                json.loads(ln)
                for ln in cargo_log.read_text(encoding="utf-8").splitlines()
                if ln.strip()
            ]
            clean_calls3 = [c for c in calls3 if c[0] == "clean"]
            # i686-apple-darwin8 must be cleaned ONCE (after mac-x86-dtk), NOT between mac-x86 and mac-x86-dtk!
            self.assertEqual(
                clean_calls3,
                [
                    ["clean", "--target", "x86_64-apple-darwin"],
                    ["clean", "--target", "aarch64-apple-darwin"],
                    ["clean", "--target", "i686-apple-darwin8"],
                    ["clean", "--target", "powerpc-apple-darwin8"],
                    ["clean"],
                ],
            )
            rustc_calls3 = [c for c in calls3 if c[0] == "rustc"]
            self.assertEqual(len(rustc_calls3), 2, rustc_calls3)
            for rc in rustc_calls3:
                self.assertIn("-C", rc)
                self.assertIn("link-arg=-Wl,-tiger_dtk_thread_state", rc)
            self.assertTrue((repo / "built" / "mac-x64" / "ctoolbox").is_file())
            self.assertTrue((repo / "built" / "mac-arm64" / "ctoolbox").is_file())
            self.assertTrue((repo / "built" / "mac-x86" / "ctoolbox").is_file())
            self.assertTrue((repo / "built" / "mac-x86-dtk" / "ctoolbox").is_file())
            self.assertTrue((repo / "built" / "mac-ppc" / "ctoolbox").is_file())

    def test_fix_target_permissions_and_cargo_ar_repair_readonly_headers(self):
        with tempfile.TemporaryDirectory() as tmpdir:
            out_dir = pathlib.Path(tmpdir) / "zstd-out"
            include_dir = out_dir / "include"
            include_dir.mkdir(parents=True)
            out_dir.chmod(0o755)
            include_dir.chmod(0o755)

            header = include_dir / "zstd.h"
            header.write_bytes(b"/* zstd header */\n")
            os.utime(header, (1700000000, 1700000000))
            header.chmod(0o444)

            mock_bin = pathlib.Path(tmpdir) / "bin"
            mock_bin.mkdir()
            mock_ar = mock_bin / "ar"
            mock_ar.write_text(
                "#!/usr/bin/env bash\n"
                "set -euo pipefail\n"
                'printf "archiver-output" > "$2"\n'
                'chmod 0644 "$2"\n',
                encoding="utf-8",
            )
            mock_ar.chmod(0o755)

            env = os.environ.copy()
            env["OUT_DIR"] = str(out_dir)
            env["TARGET"] = "x86_64-unknown-linux-gnu"
            env["PATH"] = f"{mock_bin}:{env.get('PATH', '')}"

            archive_path = out_dir / "libzstd.a"
            res = subprocess.run(
                [str(REPO_ROOT / "scripts" / "cargo-ar"), "crs", str(archive_path)],
                cwd=tmpdir,
                env=env,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(res.returncode, 0, res.stderr)
            self.assertEqual(header.read_bytes(), b"/* zstd header */\n")
            self.assertEqual(int(header.stat().st_mtime), 1700000000)
            self.assertEqual(header.stat().st_mode & 0o666, 0o666)
            self.assertEqual(archive_path.stat().st_mode & 0o666, 0o666)
            self.assertEqual(include_dir.stat().st_mode & 0o777, 0o777)

            # Also verify cross-UID case: a root-owned 0666 zstd.h MUST be replaced
            # when cargo-ar runs as a non-root host UID so Rust std::fs::copy's
            # fchmod() does not fail with EPERM (Os { code: 1 }).
            if os.getuid() == 0 and shutil.which("setpriv") is not None:
                pathlib.Path(tmpdir).chmod(0o777)
                out_dir.chmod(0o777)
                include_dir.chmod(0o777)
                mock_bin.chmod(0o755)
                os.chown(header, 0, 0)
                header.chmod(0o666)
                os.utime(header, (1700000000, 1700000000))
                if archive_path.exists():
                    archive_path.unlink()

                res_nonroot = subprocess.run(
                    [
                        "setpriv",
                        "--reuid=1000",
                        "--regid=1000",
                        "--groups=1000",
                        str(REPO_ROOT / "scripts" / "cargo-ar"),
                        "crs",
                        str(archive_path),
                    ],
                    cwd=tmpdir,
                    env=env,
                    capture_output=True,
                    text=True,
                    check=False,
                )
                self.assertEqual(res_nonroot.returncode, 0, res_nonroot.stderr)
                self.assertEqual(header.stat().st_uid, 1000)
                self.assertEqual(int(header.stat().st_mtime), 1700000000)

                fchmod_res = subprocess.run(
                    [
                        "setpriv",
                        "--reuid=1000",
                        "--regid=1000",
                        "--groups=1000",
                        "python3",
                        "-c",
                        f"import os; fd = os.open({str(header)!r}, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o666); os.fchmod(fd, 0o644); os.close(fd)",
                    ],
                    capture_output=True,
                    text=True,
                    check=False,
                )
                self.assertEqual(fchmod_res.returncode, 0, fchmod_res.stderr)

    def test_deploy_packaging_order_preserves_reuse_built_and_recovers_from_connection_drops(
        self,
    ):
        with tempfile.TemporaryDirectory() as tmpdir:
            tmp = pathlib.Path(tmpdir)
            repo = tmp / "repo"
            (repo / "scripts").mkdir(parents=True)
            (repo / "packaging" / "guix").mkdir(parents=True)

            deploy_dst = repo / "deploy"
            deploy_dst.write_text(
                (REPO_ROOT / "deploy").read_text(encoding="utf-8"), encoding="utf-8"
            )
            deploy_dst.chmod(0o755)
            (repo / "scripts" / "run-dev-ctb").write_text(
                (REPO_ROOT / "scripts" / "run-dev-ctb").read_text(encoding="utf-8"),
                encoding="utf-8",
            )
            (repo / "scripts" / "remote-server-helpers.sh").write_text(
                (REPO_ROOT / "scripts" / "remote-server-helpers.sh").read_text(encoding="utf-8"),
                encoding="utf-8",
            )
            setup_perm = repo / "scripts" / "setup-permissions-groups"
            setup_perm.write_text("#!/usr/bin/env bash\nexit 0\n", encoding="utf-8")
            setup_perm.chmod(0o755)
            (repo / "scripts" / "ctoolbox.service").write_text(
                "[Unit]\nDescription=Mock ctoolbox\n", encoding="utf-8"
            )

            (repo / "Cargo.toml").write_text(
                '[package]\nname = "ctoolbox"\nversion = "0.1.49"\nedition = "2024"\n',
                encoding="utf-8",
            )
            (repo / "Cargo.lock").write_text(
                'version = 4\n\n[[package]]\nname = "ctoolbox"\nversion = "0.1.49"\n',
                encoding="utf-8",
            )
            (repo / ".gitignore").write_text("/built/\n", encoding="utf-8")
            (repo / "packaging" / "guix" / "rust-crates.tmpl").write_text(
                ";; guix template\n", encoding="utf-8"
            )

            # Create nested git repos for vendor, vendor/ctb-vendored, and packaging/homebrew-tap
            def git_init_commit(path: pathlib.Path, files: dict[str, str], msg: str) -> None:
                path.mkdir(parents=True, exist_ok=True)
                subprocess.run(["git", "init", "-q"], cwd=path, check=True)
                subprocess.run(
                    ["git", "config", "user.email", "test@example.com"], cwd=path, check=True
                )
                subprocess.run(["git", "config", "user.name", "Test"], cwd=path, check=True)
                for rel, content in files.items():
                    fp = path / rel
                    fp.parent.mkdir(parents=True, exist_ok=True)
                    fp.write_text(content, encoding="utf-8")
                subprocess.run(["git", "add", "."], cwd=path, check=True)
                subprocess.run(["git", "commit", "-q", "-m", msg], cwd=path, check=True)

            ctb_vendored_src = tmp / "ctb_vendored_origin"
            git_init_commit(ctb_vendored_src, {"vendored.txt": "v1\n"}, "init ctb-vendored")

            vendor_src = tmp / "vendor_origin"
            git_init_commit(vendor_src, {"c_dep.c": "int x = 1;\n"}, "init vendor")
            subprocess.run(
                [
                    "git",
                    "-c",
                    "protocol.file.allow=always",
                    "submodule",
                    "-q",
                    "add",
                    str(ctb_vendored_src),
                    "ctb-vendored",
                ],
                cwd=vendor_src,
                check=True,
            )
            subprocess.run(
                ["git", "commit", "-q", "-m", "add ctb-vendored"], cwd=vendor_src, check=True
            )

            tap_src = tmp / "tap_origin"
            git_init_commit(
                tap_src, {"Formula/ctoolbox.rb": "# old formula\n"}, "init homebrew-tap"
            )

            vendor_script = repo / "scripts" / "vendor-dependencies"
            vendor_script.write_text(
                """#!/usr/bin/env bash
set -euo pipefail
echo "vendored-updated" > vendored.txt
git add vendored.txt
git commit -q -m "deps: update vendored" || true
cd ..
git add ctb-vendored
git commit -q -m "deps: update ctb-vendored pointer" || true
""",
                encoding="utf-8",
            )
            vendor_script.chmod(0o755)

            build_log = tmp / "build_invocations.jsonl"
            mock_build = repo / "build"
            mock_build.write_text(
                """#!/usr/bin/env python3
import hashlib, json, os, pathlib, subprocess, sys
head = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
with open(__BUILD_LOG__, "a", encoding="utf-8") as f:
    f.write(json.dumps({"args": sys.argv[1:], "head": head}) + "\\n")

(pathlib.Path("built") / "docs").mkdir(parents=True, exist_ok=True)
(pathlib.Path("built") / "docs" / "index.html").write_text("<html></html>\\n", encoding="utf-8")
(pathlib.Path("built") / "linux-x64").mkdir(parents=True, exist_ok=True)
rsrc_bytes = b"RSRC-PAYLOAD-" + (b"X" * 8192)
(pathlib.Path("built") / "ctoolbox.rsrc").write_bytes(rsrc_bytes)
(pathlib.Path("built") / "linux-x64" / "ctoolbox.rsrc").write_bytes(rsrc_bytes)

ctb_script = '''#!/usr/bin/env python3
import hashlib, json, pathlib, sys
args = sys.argv[1:]
if args == ["--version-json"]:
    print(json.dumps({"name": "ctoolbox", "commit": "__HEAD__"}))
    sys.exit(0)
if args and args[0] == "ctb-dev-gz-sha256":
    data = pathlib.Path(args[1]).read_bytes()
    print(hashlib.sha256(data).hexdigest())
    sys.exit(0)
if args and args[0] == "json-escape":
    print(json.dumps(sys.stdin.read()))
    sys.exit(0)
if args and args[0] == "ctb-dev-sign":
    out_dir = pathlib.Path(args[args.index("--output-dir") + 1])
    plat = args[args.index("--platform") + 1]
    (out_dir / "bh").mkdir(parents=True, exist_ok=True)
    (out_dir / "bh" / "chunk01.br").write_bytes(b"CHUNK-DATA-" * 512)
    mpath = out_dir / f"ctb-{plat}-__HEAD__-20261127T050000Z.json"
    mpath.write_text('{"version":"0.1.50"}', encoding="utf-8")
    (out_dir / f"{mpath.name}.sig").write_text("sig", encoding="utf-8")
    print("Dev-sign completed successfully:")
    print(f"  Manifest: {mpath}")
    sys.exit(0)
sys.exit(0)
'''.replace("__HEAD__", head)
for name in ("ctoolbox", "ctoolbox-installer"):
    bp = pathlib.Path("built") / "linux-x64" / name
    bp.write_text(ctb_script, encoding="utf-8")
    bp.chmod(0o755)
""".replace("__BUILD_LOG__", repr(str(build_log))),
                encoding="utf-8",
            )
            mock_build.chmod(0o755)

            subprocess.run(["git", "init", "-q"], cwd=repo, check=True)
            subprocess.run(
                ["git", "config", "user.email", "test@example.com"], cwd=repo, check=True
            )
            subprocess.run(["git", "config", "user.name", "Test"], cwd=repo, check=True)
            subprocess.run(
                [
                    "git",
                    "-c",
                    "protocol.file.allow=always",
                    "submodule",
                    "-q",
                    "add",
                    str(vendor_src),
                    "vendor",
                ],
                cwd=repo,
                check=True,
            )
            subprocess.run(
                ["git", "-c", "protocol.file.allow=always", "submodule", "-q", "update", "--init", "--recursive"],
                cwd=repo,
                check=True,
            )
            subprocess.run(
                [
                    "git",
                    "-c",
                    "protocol.file.allow=always",
                    "submodule",
                    "-q",
                    "add",
                    str(tap_src),
                    "packaging/homebrew-tap",
                ],
                cwd=repo,
                check=True,
            )
            subprocess.run(["git", "add", "."], cwd=repo, check=True)
            subprocess.run(["git", "commit", "-q", "-m", "initial repo"], cwd=repo, check=True)

            bin_dir = tmp / "mock_bin"
            bin_dir.mkdir()
            real_rsync = subprocess.check_output(["which", "rsync"], text=True).strip()

            mock_cargo = bin_dir / "cargo"
            mock_cargo.write_text(
                """#!/usr/bin/env python3
import json, pathlib, re, sys
args = sys.argv[1:]
if args and args[0] == "metadata":
    toml_txt = pathlib.Path("Cargo.toml").read_text(encoding="utf-8")
    m = re.search(r'^version\\s*=\\s*"([^"]+)"', toml_txt, re.M)
    ver = m.group(1) if m else "0.0.0"
    if "--no-deps" not in args:
        lock_path = pathlib.Path("Cargo.lock")
        lock_txt = lock_path.read_text(encoding="utf-8")
        lock_txt = re.sub(
            r'(name = "ctoolbox"\\nversion = ")[^"]+(")',
            r"\\g<1>" + ver + r"\\g<2>",
            lock_txt,
        )
        lock_path.write_text(lock_txt, encoding="utf-8")
    print(json.dumps({"packages": [{"name": "ctoolbox", "version": ver}]}))
sys.exit(0)
""",
                encoding="utf-8",
            )
            mock_cargo.chmod(0o755)

            mock_guix = bin_dir / "guix"
            mock_guix.write_text(
                """#!/usr/bin/env python3
import pathlib, sys
for a in sys.argv[1:]:
    if a.startswith("--insert="):
        target = pathlib.Path(a.split("=", 1)[1])
        lock_txt = pathlib.Path("Cargo.lock").read_text(encoding="utf-8")
        target.write_text(";; generated from Cargo.lock\\n;; " + lock_txt.splitlines()[-1] + "\\n", encoding="utf-8")
        sys.exit(0)
sys.exit(1)
""",
                encoding="utf-8",
            )
            mock_guix.chmod(0o755)

            remote_root = tmp / "remote_fs"
            (remote_root / "tmp").mkdir(parents=True)
            (remote_root / "home" / "server" / "deploy").mkdir(parents=True)
            (remote_root / "home" / "server" / ".config" / "systemd" / "user").mkdir(parents=True)
            (
                remote_root
                / "home"
                / "server"
                / ".local"
                / "share"
                / "collectivetoolbox"
                / "config"
            ).mkdir(parents=True)

            fault_state = tmp / "fault_state.json"
            fault_state.write_text(
                json.dumps(
                    {
                        "fail_rsrc_rsync_run1": True,
                        "fail_release_rsync_once": False,
                        "fail_setup_ssh_once": False,
                    }
                ),
                encoding="utf-8",
            )
            ssh_log = tmp / "ssh_calls.jsonl"
            rsync_log = tmp / "rsync_calls.jsonl"

            mock_rsync = bin_dir / "rsync"
            mock_rsync.write_text(
                f"""#!/usr/bin/env python3
import json, pathlib, subprocess, sys
raw_args = sys.argv[1:]
with open({str(rsync_log)!r}, "a", encoding="utf-8") as lf:
    lf.write(json.dumps(raw_args) + "\\n")

state_path = pathlib.Path({str(fault_state)!r})
state = json.loads(state_path.read_text(encoding="utf-8"))

local_args = []
remote_dst_mapped = ""
i = 0
while i < len(raw_args):
    a = raw_args[i]
    if a == "-e":
        assert "ServerAliveInterval=15" in raw_args[i + 1], raw_args[i + 1]
        i += 2
        continue
    if ":" in a and not a.startswith("-"):
        _, rpath = a.split(":", 1)
        remote_dst_mapped = {str(remote_root)!r} + rpath
        local_args.append(remote_dst_mapped)
    else:
        local_args.append(a)
    i += 1

if state.get("fail_rsrc_rsync_run1") and remote_dst_mapped.endswith(".rsrc"):
    # Simulate connection drop halfway through uploading ctoolbox-<commit>.rsrc,
    # leaving partial data in .rsync-partial-deployer/
    dst_file = pathlib.Path(remote_dst_mapped)
    partial_dir = dst_file.parent / ".rsync-partial-deployer"
    partial_dir.mkdir(parents=True, exist_ok=True)
    (partial_dir / dst_file.name).write_bytes(b"RSRC-PAYLOAD-" + (b"X" * 4096))
    sys.exit(12)

if state.get("fail_release_rsync_once") and remote_dst_mapped.endswith("/releases/"):
    state["fail_release_rsync_once"] = False
    state_path.write_text(json.dumps(state), encoding="utf-8")
    sys.exit(30)

sys.exit(subprocess.call([{real_rsync!r}] + local_args))
""",
                encoding="utf-8",
            )
            mock_rsync.chmod(0o755)

            mock_ssh = bin_dir / "ssh"
            mock_ssh.write_text(
                f"""#!/usr/bin/env python3
import json, os, pathlib, subprocess, sys
args = sys.argv[1:]
has_dash_n = False
saw_keepalive = False
i = 0
while i < len(args):
    a = args[i]
    if a in ("-i", "-p", "-o"):
        if a == "-o" and args[i + 1].startswith("ServerAliveInterval="):
            saw_keepalive = True
        i += 2
    elif a == "-n":
        has_dash_n = True
        i += 1
    elif a.startswith("-"):
        i += 1
    else:
        break
assert saw_keepalive, args
target = args[i]
remote_args = args[i + 1:]
stdin_data = "" if has_dash_n else sys.stdin.read()

with open({str(ssh_log)!r}, "a", encoding="utf-8") as lf:
    lf.write(json.dumps({{"target": target, "args": remote_args, "stdin": stdin_data}}) + "\\n")

state_path = pathlib.Path({str(fault_state)!r})
state = json.loads(state_path.read_text(encoding="utf-8"))

joined = " ".join(remote_args)
if "setup-global-user" in joined:
    if state.get("fail_setup_ssh_once"):
        state["fail_setup_ssh_once"] = False
        state_path.write_text(json.dumps(state), encoding="utf-8")
        # Drop SSH after consuming stdin so remote_ssh MUST replay buffered stdin on retry!
        sys.exit(255)
    payload = json.loads(stdin_data)
    assert payload == {{"password": "pass123"}}, payload
    print("Global user setup successful!")
    sys.exit(0)

if joined.startswith("sudo -n true"):
    sys.exit(0)

if "mkdir -p " in joined:
    for token in remote_args:
        if "/releases" in token:
            rel = token.split("mkdir -p ", 1)[-1].strip().strip("'")
            pathlib.Path({str(remote_root)!r} + rel).mkdir(parents=True, exist_ok=True)
    sys.exit(0)

if joined.startswith("bash -s"):
    # Rewrite absolute /home/server and /tmp paths inside remote root for symlink/cleanup scripts,
    # and execute via POSIX /bin/sh -c just like OpenSSH sshd!
    rewritten = stdin_data.replace("/home/", {str(remote_root / "home")!r} + "/")
    rewritten = rewritten.replace("/tmp/ctb-setup", {str(remote_root / "tmp")!r} + "/ctb-setup")
    rewritten = rewritten.replace("/tmp/.rsync-partial", {str(remote_root / "tmp")!r} + "/.rsync-partial")
    rewritten_cmd = joined.replace(" '/home/", " '" + {str(remote_root / "home")!r} + "/")
    if "Polling " in rewritten and "/api/update-status" in rewritten:
        if state.get("fail_start_poll"):
            sys.exit(1)
        print("Server is responsive and reporting version 0.1.50!")
        sys.exit(0)
    res = subprocess.run(["/bin/sh", "-c", rewritten_cmd], input=rewritten, text=True)
    sys.exit(res.returncode)

sys.exit(0)
""",
                encoding="utf-8",
            )
            mock_ssh.chmod(0o755)

            cfg = tmp / "cfg"
            cfg.mkdir()
            for name, val in (
                ("username", "deployer"),
                ("sudoer-username", "sudoer"),
                ("server-username", "server"),
                ("ip", "198.51.100.20"),
                ("port", "2224"),
                ("global-graph-pass", "pass123"),
                ("key", "dummy-key"),
            ):
                (cfg / f"ctb-deploy.{name}").write_text(f"{val}\n", encoding="utf-8")

            env = os.environ.copy()
            env["PATH"] = f"{bin_dir}:{env['PATH']}"

            # --- RUN 1: Fails mid-upload of ctoolbox.rsrc with --retries 0 ---
            res_run1 = subprocess.run(
                ["./deploy", "quick", "--skip-clean", "--retries", "0", "--target", str(cfg)],
                cwd=repo,
                env=env,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(res_run1.returncode, 12, f"stdout={res_run1.stdout}\nstderr={res_run1.stderr}")

            # Verify pre-build packaging (Cargo.toml, Cargo.lock, Guix, vendor) already committed BEFORE ./build
            builds_after_run1 = [
                json.loads(ln)
                for ln in build_log.read_text(encoding="utf-8").splitlines()
                if ln.strip()
            ]
            self.assertEqual(len(builds_after_run1), 1)
            head_after_run1 = subprocess.check_output(
                ["git", "rev-parse", "HEAD"], cwd=repo, text=True
            ).strip()
            self.assertEqual(
                builds_after_run1[0]["head"],
                head_after_run1,
                "HEAD must NOT advance after ./build when deploy aborts mid-upload!",
            )
            self.assertEqual(
                subprocess.check_output(["git", "status", "--porcelain"], cwd=repo, text=True).strip(),
                "",
                "Working tree must remain clean when deploy aborts mid-upload!",
            )
            self.assertTrue(
                (repo / "packaging" / "guix" / "generated" / "ctb-workspace-rust-crates.scm").is_file()
            )
            # Homebrew formula, VERSION, and v0.1.50 tag must NOT be committed before upload succeeds
            self.assertEqual(
                (repo / "packaging" / "homebrew-tap" / "Formula" / "ctoolbox.rb").read_text(
                    encoding="utf-8"
                ),
                "# old formula\n",
            )
            self.assertFalse((repo / "VERSION").exists())
            # Partial .rsrc file from interrupted Run 1 is waiting in .rsync-partial-deployer
            self.assertTrue(
                (
                    remote_root
                    / "home"
                    / "server"
                    / "deploy"
                    / ".rsync-partial-deployer"
                    / f"ctoolbox-{head_after_run1}.rsrc"
                ).is_file()
            )

            # --- RUN 2: Resume with --reuse-built while surviving transient rsync(30) + ssh(255) drops ---
            fault_state.write_text(
                json.dumps(
                    {
                        "fail_rsrc_rsync_run1": False,
                        "fail_release_rsync_once": True,
                        "fail_setup_ssh_once": True,
                    }
                ),
                encoding="utf-8",
            )
            res_run2 = subprocess.run(
                ["./deploy", "quick", "--reuse-built", "--retries", "2", "--target", str(cfg)],
                cwd=repo,
                env=env,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(res_run2.returncode, 0, f"stdout={res_run2.stdout}\nstderr={res_run2.stderr}")
            self.assertIn("Skipping compilation", res_run2.stdout)
            self.assertIn("resuming in 2s (retry 1/2)", res_run2.stderr)
            self.assertIn("retrying in 2s (attempt 1/2)", res_run2.stderr)

            # ./build must NOT have been invoked a second time!
            builds_after_run2 = [
                json.loads(ln)
                for ln in build_log.read_text(encoding="utf-8").splitlines()
                if ln.strip()
            ]
            self.assertEqual(len(builds_after_run2), 1)

            # Partial file must have been resumed to full 8205-byte payload and .rsync-partial* cleaned up
            deployed_rsrc = (
                remote_root / "home" / "server" / "deploy" / f"ctoolbox-{head_after_run1}.rsrc"
            )
            self.assertEqual(deployed_rsrc.read_bytes(), b"RSRC-PAYLOAD-" + (b"X" * 8192))
            self.assertFalse(
                (remote_root / "home" / "server" / "deploy" / ".rsync-partial-deployer").exists()
            )

            # Verify --partial-dir and --timeout=60 were passed on every rsync call,
            # and setgid (Dg=rxs) + symlink exclusions were passed on /releases/ rsync
            rsync_calls = [
                json.loads(ln)
                for ln in rsync_log.read_text(encoding="utf-8").splitlines()
                if ln.strip()
            ]
            release_rsync_calls = [
                c for c in rsync_calls if any(a.endswith("/releases/") for a in c)
            ]
            self.assertGreaterEqual(len(release_rsync_calls), 1, rsync_calls)
            for call in release_rsync_calls:
                self.assertIn("--chmod=Du=rwx,Dg=rxs,Do=,Fu=rw,Fg=r,Fo=", call)
                self.assertIn("--exclude=/ctb-*-latest.json", call)
                self.assertIn("--exclude=/ctb-*-latest.json.sig", call)
            for call in rsync_calls:
                self.assertTrue(
                    any(a.startswith("--partial-dir=.rsync-partial-") for a in call), call
                )
                self.assertIn("--timeout=60", call)
                self.assertIn("--info=progress2", call)
                self.assertIn("--human-readable", call)

            # Post-deploy git commits & tag finalized cleanly only after full success
            self.assertEqual((repo / "VERSION").read_text(encoding="utf-8").strip(), "0.1.50")
            self.assertEqual(
                (repo / "COMMIT").read_text(encoding="utf-8").strip(), head_after_run1
            )
            formula_txt = (
                repo / "packaging" / "homebrew-tap" / "Formula" / "ctoolbox.rb"
            ).read_text(encoding="utf-8")
            self.assertIn(f"ctoolbox-src-0.1.50-{head_after_run1}.tar.gz", formula_txt)
            self.assertEqual(
                subprocess.check_output(["git", "status", "--porcelain"], cwd=repo, text=True).strip(),
                "",
            )
            tag_check = subprocess.run(
                ["git", "rev-parse", "-q", "--verify", "refs/tags/v0.1.50"],
                cwd=repo,
                capture_output=True,
                check=False,
            )
            self.assertEqual(tag_check.returncode, 0)

            # --- RUN 3: Simulate failed startup after flipping symlinks; verify rollback ---
            ssh_log.write_text("", encoding="utf-8")
            fault_state.write_text(
                json.dumps(
                    {
                        "fail_rsrc_rsync_run1": False,
                        "fail_release_rsync_once": False,
                        "fail_setup_ssh_once": False,
                        "fail_start_poll": True,
                    }
                ),
                encoding="utf-8",
            )
            res_run3 = subprocess.run(
                ["./deploy", "quick", "--skip-clean", "--retries", "0", "--target", str(cfg)],
                cwd=repo,
                env=env,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertNotEqual(res_run3.returncode, 0)
            # Both binary symlink AND latest release manifest symlink must have rolled back to Run 2's commit
            active_bin = os.readlink(remote_root / "home" / "server" / "deploy" / "ctoolbox")
            self.assertTrue(active_bin.endswith(f"/ctoolbox-{head_after_run1}"), active_bin)
            latest_manifest = os.readlink(
                remote_root
                / "home"
                / "server"
                / ".local"
                / "share"
                / "collectivetoolbox"
                / "releases"
                / "ctb-linux-x64-latest.json"
            )
            self.assertEqual(
                latest_manifest, f"ctb-linux-x64-{head_after_run1}-20261127T050000Z.json"
            )
            # Rollback must also have re-unlocked the global graph user on the restarted previous service
            run3_ssh_calls = [
                json.loads(ln)
                for ln in ssh_log.read_text(encoding="utf-8").splitlines()
                if ln.strip()
            ]
            unlock_calls = [
                c for c in run3_ssh_calls if "setup-global-user" in " ".join(c["args"])
            ]
            self.assertEqual(len(unlock_calls), 1, run3_ssh_calls)
            self.assertEqual(json.loads(unlock_calls[0]["stdin"]), {"password": "pass123"})
            # Rollback MUST use `systemctl --user restart ctoolbox` (not `start`) so an active
            # unverified binary is replaced by the rolled-back binary, and unlock command must
            # parse cleanly under POSIX `/bin/sh -c` without `bash: -c: option requires an argument`!
            self.assertTrue(
                any("systemctl --user restart ctoolbox" in " ".join(c["args"]) for c in run3_ssh_calls),
                run3_ssh_calls,
            )
            sh_syntax_check = subprocess.run(
                ["/bin/sh", "-n", "-c", " ".join(unlock_calls[0]["args"])],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(sh_syntax_check.returncode, 0, sh_syntax_check.stderr)

    def test_deploy_releases_rsync_preserves_setgid_and_server_group_read_access(self):
        deploy_txt = (REPO_ROOT / "deploy").read_text(encoding="utf-8")
        self.assertIn("--chmod=Du=rwx,Dg=rxs,Do=,Fu=rw,Fg=r,Fo=", deploy_txt)
        self.assertNotIn("--chmod=Du=rwx,Dg=rx,Do=", deploy_txt)

        real_rsync = shutil.which("rsync")
        self.assertIsNotNone(real_rsync, "rsync must be installed in test environment")

        with tempfile.TemporaryDirectory() as tmpdir:
            tmp = pathlib.Path(tmpdir)
            tmp.chmod(0o755)
            src = tmp / "output_dir"
            dst = tmp / "remote_releases"
            (src / "bh" / "ff" / "fd").mkdir(parents=True)
            (src / "bh" / "ff" / "fd" / "chunk.br").write_bytes(b"compressed-chunk")
            (src / "ctb-linux-x64-20261128T000000Z.json").write_text("{}", encoding="utf-8")
            (src / "ctb-linux-x64-20261128T000000Z.json.sig").write_text("sig", encoding="utf-8")
            (src / "ctb-linux-x64-latest.json").symlink_to("ctb-linux-x64-20261128T000000Z.json")

            dst.mkdir()
            use_multi_user = os.getuid() == 0 and shutil.which("setpriv") is not None
            if use_multi_user:
                os.chown(dst, 1001, 1002)
            dst.chmod(0o2750)

            rsync_cmd = [
                real_rsync,
                "--partial-dir=.rsync-partial-deployer",
                "-rlptzv",
                "--no-o",
                "--no-g",
                "--chmod=Du=rwx,Dg=rxs,Do=,Fu=rw,Fg=r,Fo=",
                "--exclude=/ctb-*-latest.json",
                "--exclude=/ctb-*-latest.json.sig",
                f"{src}/",
                f"{dst}/",
            ]
            if use_multi_user:
                rsync_cmd = [
                    "setpriv",
                    "--reuid=1001",
                    "--regid=1001",
                    "--groups=1001,1002",
                    *rsync_cmd,
                ]
            res = subprocess.run(rsync_cmd, capture_output=True, text=True, check=False)
            self.assertEqual(res.returncode, 0, res.stderr)
            self.assertFalse((dst / "ctb-linux-x64-latest.json").exists())

            for check_dir in (dst, dst / "bh", dst / "bh" / "ff", dst / "bh" / "ff" / "fd"):
                st = check_dir.stat()
                self.assertEqual(
                    st.st_mode & 0o7777,
                    0o2750,
                    f"setgid (02750) stripped from {check_dir}: {oct(st.st_mode)}",
                )
                if use_multi_user:
                    self.assertEqual(st.st_gid, 1002)

            if use_multi_user:
                for rel_file in (
                    "ctb-linux-x64-20261128T000000Z.json",
                    "ctb-linux-x64-20261128T000000Z.json.sig",
                    "bh/ff/fd/chunk.br",
                ):
                    read_res = subprocess.run(
                        [
                            "setpriv",
                            "--reuid=1002",
                            "--regid=1002",
                            "--groups=1002",
                            "cat",
                            str(dst / rel_file),
                        ],
                        capture_output=True,
                        text=True,
                        check=False,
                    )
                    self.assertEqual(read_res.returncode, 0, read_res.stderr)

    def test_build_docs_config_omits_search_index_kaitai_and_wasm_substitutes(self):
        kaitai_toml = (REPO_ROOT / "src" / "formats" / "kaitai" / "Cargo.toml").read_text(
            encoding="utf-8"
        )
        wasm_sub_toml = (
            REPO_ROOT / "src" / "formats" / "wasm_substitutes" / "Cargo.toml"
        ).read_text(encoding="utf-8")
        self.assertGreaterEqual(kaitai_toml.count("doc = false"), 3, kaitai_toml)
        self.assertIn("doc = false", wasm_sub_toml)

        with tempfile.TemporaryDirectory() as tmpdir:
            tmp = pathlib.Path(tmpdir)
            repo = tmp / "repo"
            (repo / ".cargo").mkdir(parents=True)
            (repo / ".cargo" / "config.default.toml").write_text("", encoding="utf-8")
            (repo / "built" / "v86_out" / "build").mkdir(parents=True)
            (repo / "built" / "v86_out" / "bios").mkdir(parents=True)
            (repo / "built" / "v86_out" / "build" / "v86.wasm").write_bytes(b"wasm")
            (repo / "built" / "v86_out" / "bios" / "seabios.bin").write_bytes(b"bios")
            (repo / "built" / "v86_out" / "bios" / "vgabios.bin").write_bytes(b"vga")
            (repo / "built" / "ctoolbox.rsrc").write_bytes(b"rsrc")
            (repo / "docs").mkdir(parents=True)
            (repo / "docs" / "workspace-dependencies.generated.svg").write_text(
                "<svg/>", encoding="utf-8"
            )

            # Seed stale excluded directories in BOTH target/.../doc and built/docs
            target_doc = repo / "target" / "x86_64-unknown-linux-musl" / "doc"
            built_doc = repo / "built" / "docs"
            for d in (target_doc, built_doc):
                (d / "search.index").mkdir(parents=True)
                (d / "search.index" / "old.js").write_text("old", encoding="utf-8")
                (d / "ctb_formats_kaitai").mkdir(parents=True)
                (d / "ctb_formats_kaitai" / "index.html").write_text("old", encoding="utf-8")
                (d / "src" / "ctb_formats_kaitai").mkdir(parents=True)
                (d / "src" / "ctb_wasm_substitutes").mkdir(parents=True)
                (d / "ctb_wasm_substitutes").mkdir(parents=True)
                (d / "help.html").write_text("<html/>", encoding="utf-8")

            build_dst = repo / "build"
            build_dst.write_text(
                (REPO_ROOT / "build").read_text(encoding="utf-8"), encoding="utf-8"
            )
            build_dst.chmod(0o755)

            doc_calls = tmp / "cargo_doc_calls.jsonl"
            bin_dir = tmp / "mock_bin"
            bin_dir.mkdir()
            mock_cargo = bin_dir / "cargo"
            mock_cargo.write_text(
                f"""#!/usr/bin/env python3
import json, pathlib, sys
args = sys.argv[1:]
with open({str(doc_calls)!r}, "a", encoding="utf-8") as f:
    f.write(json.dumps(args) + "\\n")
if args and args[0] == "doc":
    tdoc = pathlib.Path("target/x86_64-unknown-linux-musl/doc")
    # Pre-existing stale ctb_formats_kaitai MUST have been wiped before cargo doc ran!
    assert not (tdoc / "ctb_formats_kaitai").exists(), "stale target doc not cleaned before cargo doc"
    (tdoc / "ctoolbox").mkdir(parents=True, exist_ok=True)
    (tdoc / "src" / "ctoolbox").mkdir(parents=True, exist_ok=True)
    (tdoc / "help.html").write_text("<html>help</html>", encoding="utf-8")
    (tdoc / "ctoolbox" / "index.html").write_text("<html>ctb</html>", encoding="utf-8")
    (tdoc / "src" / "ctoolbox" / "lib.rs.html").write_text("<html>src</html>", encoding="utf-8")
    # Simulate rustdoc unconditionally emitting search.index/
    (tdoc / "search.index").mkdir(parents=True, exist_ok=True)
    (tdoc / "search.index" / "root.js").write_text("idx", encoding="utf-8")
    if "--workspace" in args:
        if "ctb-formats-kaitai" not in args:
            (tdoc / "ctb_formats_kaitai").mkdir(parents=True, exist_ok=True)
        if "ctb-wasm-substitutes" not in args:
            (tdoc / "ctb_wasm_substitutes").mkdir(parents=True, exist_ok=True)
sys.exit(0)
""",
                encoding="utf-8",
            )
            mock_cargo.chmod(0o755)

            env = os.environ.copy()
            env["PATH"] = f"{bin_dir}:{env['PATH']}"

            # Without explicit --docs, stale excluded artifacts in built/docs must still trigger doc rebuild!
            res = subprocess.run(
                ["./build", "--prep-only", "--skip-codegen", "--no-lints", "--no-tests"],
                cwd=repo,
                env=env,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(res.returncode, 0, f"stdout={res.stdout}\nstderr={res.stderr}")

            calls = [
                json.loads(ln)
                for ln in doc_calls.read_text(encoding="utf-8").splitlines()
                if ln.strip()
            ]
            ws_doc_calls = [c for c in calls if c[0] == "doc" and "--workspace" in c]
            self.assertEqual(len(ws_doc_calls), 1, calls)
            self.assertIn("--exclude", ws_doc_calls[0])
            self.assertIn("ctb-formats-kaitai", ws_doc_calls[0])
            self.assertIn("ctb-wasm-substitutes", ws_doc_calls[0])

            for d in (target_doc, built_doc):
                self.assertFalse((d / "search.index").exists(), d)
                self.assertFalse((d / "ctb_formats_kaitai").exists(), d)
                self.assertFalse((d / "src" / "ctb_formats_kaitai").exists(), d)
                self.assertFalse((d / "ctb_wasm_substitutes").exists(), d)
                self.assertFalse((d / "src" / "ctb_wasm_substitutes").exists(), d)
                self.assertTrue((d / "ctoolbox" / "index.html").is_file(), d)
                self.assertTrue((d / "src" / "ctoolbox" / "lib.rs.html").is_file(), d)
            self.assertTrue((built_doc / "workspace-dependencies.generated.svg").is_file())

    def test_remote_server_helpers_posix_sh_quoting_cdn_mtls_and_local_cacert_fallback(self):
        with tempfile.TemporaryDirectory() as tmpdir:
            tmp = pathlib.Path(tmpdir)
            remote_root = tmp / "remote"
            srv_home = remote_root / "home" / "ctb"
            (srv_home / "deploy").mkdir(parents=True)
            cfg_dir = srv_home / ".local" / "share" / "collectivetoolbox" / "config"
            cfg_dir.mkdir(parents=True)

            # Mock ctoolbox supporting `jq -r <expr> [file]` using Python json
            mock_ctb = srv_home / "deploy" / "ctoolbox"
            mock_ctb.write_text(
                """#!/usr/bin/env python3
import json, sys
args = sys.argv[1:]
assert args[:2] == ["jq", "-r"], args
expr = args[2]
raw = pathlib.Path(args[3]).read_text(encoding="utf-8") if len(args) > 3 else sys.stdin.read()
data = json.loads(raw) if raw.strip() else {}
key = expr.split()[0].lstrip(".")
val = data.get(key)
if val is not None and val != "":
    print(val)
""".replace("pathlib.Path", "__import__('pathlib').Path"),
                encoding="utf-8",
            )
            mock_ctb.chmod(0o755)

            curl_log = tmp / "curl_calls.jsonl"
            curl_mode_file = tmp / "curl_mode.txt"
            bin_dir = tmp / "bin"
            bin_dir.mkdir()

            mock_systemctl = bin_dir / "systemctl"
            mock_systemctl.write_text("#!/usr/bin/env bash\nexit 0\n", encoding="utf-8")
            mock_systemctl.chmod(0o755)

            mock_curl = bin_dir / "curl"
            mock_curl.write_text(
                f"""#!/usr/bin/env python3
import json, pathlib, sys
args = sys.argv[1:]
assert "-k" not in args and "--insecure" not in args, f"Insecure curl prohibited: {{args}}"
mode = pathlib.Path({str(curl_mode_file)!r}).read_text(encoding="utf-8").strip()

out_file = None
write_fmt = None
cacert_pem = None
has_resolve = "--resolve" in args
is_post = "-X" in args and args[args.index("-X") + 1] == "POST"
setup_token_hdr = None
url = args[-1]

i = 0
while i < len(args):
    a = args[i]
    if a == "-o":
        out_file = args[i + 1]; i += 2; continue
    if a == "-w":
        write_fmt = args[i + 1]; i += 2; continue
    if a == "--cacert":
        cacert_pem = pathlib.Path(args[i + 1]).read_text(encoding="utf-8")
        i += 2; continue
    if a == "-H":
        hdr = args[i + 1]
        if hdr.startswith("X-Ctb-Setup-Token:"):
            setup_token_hdr = hdr.split(":", 1)[1].strip()
        i += 2; continue
    i += 1

stdin_body = sys.stdin.read() if is_post else ""
with open({str(curl_log)!r}, "a", encoding="utf-8") as lf:
    lf.write(json.dumps({{
        "url": url,
        "has_resolve": has_resolve,
        "has_cacert": cacert_pem is not None,
        "is_post": is_post,
        "setup_token": setup_token_hdr,
        "stdin": stdin_body,
    }}) + "\\n")

if mode == "cdn_mtls":
    # Simulate Cloudflare Origin CA + Authenticated Origin Pulls mTLS:
    # Direct --resolve 127.0.0.1 connections would fail TLS handshake (exit 35/60);
    # public https://collectivetoolbox.com:443 without --resolve succeeds!
    if has_resolve:
        sys.stderr.write("SSL peer handshake failed: client certificate required\\n")
        sys.exit(35)
elif mode == "local_self_signed":
    # Public DNS fails (no DNS / hairpin NAT); direct --resolve with --cacert succeeds!
    if not has_resolve:
        sys.stderr.write("Could not resolve host: staging.internal\\n")
        sys.exit(6)
    if cacert_pem is None or "BEGIN CERTIFICATE" not in cacert_pem:
        sys.stderr.write("SSL certificate problem: self-signed certificate\\n")
        sys.exit(60)

if "/api/update-status" in url:
    sys.stdout.write('{{"server_version":"0.1.56","available":false}}')
    sys.exit(0)

if "/api/sync/setup-global-user" in url:
    token_file = pathlib.Path({str(srv_home / ".local/share/collectivetoolbox/setup_token")!r})
    assert token_file.is_file(), "setup_token file must exist before POST"
    assert token_file.read_text(encoding="utf-8").strip() == setup_token_hdr
    # Server consumes single-use token
    token_file.unlink()
    resp = '{{"success":true,"session_token":"tok"}}'
    if out_file:
        pathlib.Path(out_file).write_text(resp, encoding="utf-8")
    if write_fmt == "%{{http_code}}":
        sys.stdout.write("200")
    else:
        sys.stdout.write(resp)
    sys.exit(0)

sys.exit(22)
""",
                encoding="utf-8",
            )
            mock_curl.chmod(0o755)

            helpers_src = (REPO_ROOT / "scripts" / "remote-server-helpers.sh").read_text(
                encoding="utf-8"
            ).replace("/home/", f"{remote_root}/home/")
            (tmp / "scripts").mkdir(exist_ok=True)
            local_helpers = tmp / "scripts" / "remote-server-helpers.sh"
            local_helpers.write_text(helpers_src, encoding="utf-8")

            driver = tmp / "run_remote_flow.sh"
            driver_src = """#!/usr/bin/env bash
set -euo pipefail
source __HELPERS_PATH__

# Build exact remote commands and execute them via `/bin/sh -c` just like OpenSSH sshd!
read -r -d '' poll_body <<'POLL_EOF' || true
set -euo pipefail
ctb_init_endpoint_strategies "$1"
ctb_poll_update_status "$1" "$2" 2
POLL_EOF
poll_cmd="$(build_remote_bash_c_cmd "${CTB_REMOTE_HTTP_HELPERS}"$'\\n'"${poll_body}" "ctb" "0.1.56")"
/bin/sh -c "$poll_cmd"

read -r -d '' unlock_body <<'UNLOCK_EOF' || true
set -euo pipefail
ctb_unlock_global_user_from_stdin "$1" "$2" "$3"
UNLOCK_EOF
unlock_cmd="$(build_remote_bash_c_cmd "${CTB_REMOTE_HTTP_HELPERS}"$'\\n'"${unlock_body}" "ctb" "1" "rollback")"
cat <<'PAYLOAD_EOF' | tr -d '\\n' | /bin/sh -c "$unlock_cmd"
{"password":"s3cr3t$1'quote"}
PAYLOAD_EOF
""".replace("__HELPERS_PATH__", repr(str(local_helpers)))
            driver.write_text(driver_src, encoding="utf-8")
            driver.chmod(0o755)

            env = os.environ.copy()
            env["PATH"] = f"{bin_dir}:{env['PATH']}"

            # --- Case 1: CDN + Origin CA + Authenticated Origin Pulls mTLS ---
            (cfg_dir / "pc_settings.json").write_text(
                json.dumps(
                    {
                        "domain_name": "collectivetoolbox.com",
                        "fixed_https_port": 443,
                        "bind_to_ip": "0.0.0.0",
                        "tls_certificate": "-----BEGIN CERTIFICATE-----\nORIGIN\n-----END CERTIFICATE-----",
                        "tls_client_verification_cert": "-----BEGIN CERTIFICATE-----\nCF_AOP_CA\n-----END CERTIFICATE-----",
                    }
                ),
                encoding="utf-8",
            )
            curl_mode_file.write_text("cdn_mtls\n", encoding="utf-8")
            curl_log.write_text("", encoding="utf-8")

            res_cdn = subprocess.run(
                [str(driver)], env=env, capture_output=True, text=True, check=False
            )
            self.assertEqual(res_cdn.returncode, 0, f"stdout={res_cdn.stdout}\nstderr={res_cdn.stderr}")
            cdn_calls = [json.loads(ln) for ln in curl_log.read_text(encoding="utf-8").splitlines()]
            self.assertGreaterEqual(len(cdn_calls), 2, cdn_calls)
            # With mTLS client CA set, --resolve MUST NOT even be attempted!
            for call in cdn_calls:
                self.assertFalse(call["has_resolve"], call)
                self.assertTrue(call["url"].startswith("https://collectivetoolbox.com:443/api/"), call)
            post_calls = [c for c in cdn_calls if c["is_post"]]
            self.assertEqual(len(post_calls), 1)
            self.assertEqual(json.loads(post_calls[0]["stdin"]), {"password": "s3cr3t$1'quote"})

            # --- Case 2: Local/staging self-signed HTTPS without mTLS (fallback to --cacert --resolve) ---
            (cfg_dir / "pc_settings.json").write_text(
                json.dumps(
                    {
                        "domain_name": "staging.internal",
                        "fixed_https_port": 8443,
                        "bind_to_ip": "0.0.0.0",
                        "tls_certificate": "-----BEGIN CERTIFICATE-----\nSELF_SIGNED\n-----END CERTIFICATE-----",
                    }
                ),
                encoding="utf-8",
            )
            curl_mode_file.write_text("local_self_signed\n", encoding="utf-8")
            curl_log.write_text("", encoding="utf-8")

            res_local = subprocess.run(
                [str(driver)], env=env, capture_output=True, text=True, check=False
            )
            self.assertEqual(res_local.returncode, 0, f"stdout={res_local.stdout}\nstderr={res_local.stderr}")
            local_calls = [json.loads(ln) for ln in curl_log.read_text(encoding="utf-8").splitlines()]
            local_posts = [c for c in local_calls if c["is_post"]]
            # Because ctb_poll_update_status selected resolve_cacert, POST immediately uses --cacert + --resolve!
            self.assertEqual(len(local_posts), 1, local_calls)
            self.assertTrue(local_posts[0]["has_resolve"])
            self.assertTrue(local_posts[0]["has_cacert"])


if __name__ == "__main__":
    unittest.main()
