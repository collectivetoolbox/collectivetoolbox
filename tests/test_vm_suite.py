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
import socket
import struct
import subprocess
import tempfile
import threading
import unittest


REPO_ROOT = pathlib.Path(__file__).resolve().parents[1]
VM_COMMON = REPO_ROOT / "scripts" / "vm-common"
VM_CLI = REPO_ROOT / "scripts" / "vm"


class VmSuiteProtocolTests(unittest.TestCase):
    def run_stream(self, serial, expected_total=1, command=None):
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            serial_path = root / "serial.log"
            serial_path.write_text(serial)
            return subprocess.run(
                ["bash", "-s", "--", str(VM_COMMON), str(serial_path),
                 str(root / "suite.log"), str(expected_total)],
                input='source "$1"\n' + (command or 'vm_stream_suite_output "$2" 0 0 "$3" test "$4"') + '\n',
                capture_output=True,
                text=True,
                check=False,
            )

    def test_valid_suite(self):
        result = self.run_stream(
            "---SUITE_START---\n=== PASS example ===\n"
            "---SUITE_END:TOTAL=1,PASSED=1,FAILED=0---\n"
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_failed_executable(self):
        result = self.run_stream(
            "---SUITE_START---\n=== FAIL example [EXIT:7] ===\n"
            "---SUITE_END:TOTAL=1,PASSED=0,FAILED=1---\n"
        )
        self.assertEqual(result.returncode, 1)
        self.assertIn("example (exit code: 7)", result.stdout)

    def test_missing_startup(self):
        result = self.run_stream("")
        self.assertEqual(result.returncode, 124)
        self.assertIn("launcher did not produce", result.stdout)

    def test_completion_without_startup(self):
        result = self.run_stream("---SUITE_END:TOTAL=1,PASSED=1,FAILED=0---\n")
        self.assertEqual(result.returncode, 1)

    def test_incomplete_completion_is_not_success(self):
        result = self.run_stream(
            "---SUITE_START---\n=== PASS example ===\n"
            "---SUITE_END:TOTAL=1,PASSED=1,FAILED=0---"
        )
        self.assertEqual(result.returncode, 124)

    def test_invalid_completion_counts(self):
        for completion in (
            "---SUITE_END:TOTAL=0,PASSED=0,FAILED=0---",
            "---SUITE_END:TOTAL=1,PASSED=1,FAILED=0---",
            "---SUITE_END:TOTAL=1,PASSED=0,FAILED=0---",
            "---SUITE_END:invalid---",
        ):
            with self.subTest(completion=completion):
                result = self.run_stream("---SUITE_START---\n" + completion + "\n")
                self.assertEqual(result.returncode, 1)

    def test_packaged_binary_count_mismatch(self):
        result = self.run_stream(
            "---SUITE_START---\n=== PASS example ===\n"
            "---SUITE_END:TOTAL=1,PASSED=1,FAILED=0---\n",
            expected_total=2,
        )
        self.assertEqual(result.returncode, 1)

    def test_startup_marker_wait(self):
        result = self.run_stream(
            "unrelated output\n---SUITE_START---\n",
            command='vm_wait_for_marker "$2" 0 ---SUITE_START--- 0',
        )
        self.assertEqual(result.returncode, 0)

    def test_startup_marker_wait_rejects_unrelated_output(self):
        result = self.run_stream(
            "unrelated output\n",
            command='vm_wait_for_marker "$2" 0 ---SUITE_START--- 0',
        )
        self.assertEqual(result.returncode, 1)

    def test_startup_marker_wait_rejects_incomplete_line(self):
        result = self.run_stream(
            "---SUITE_START---",
            command='vm_wait_for_marker "$2" 0 ---SUITE_START--- 0',
        )
        self.assertEqual(result.returncode, 1)

    def test_command_output_streaming_with_exit_code(self):
        result = self.run_stream(
            "noise before start\n---CTB_START---\nhello guest\n---CTB_EXIT:42---\n",
            command='vm_stream_command_output "$2" 0 1 true',
        )
        self.assertEqual(result.returncode, 42)
        self.assertEqual(result.stdout, "hello guest\n")


class VmPlatformDelegationTests(unittest.TestCase):
    def test_dynamic_platform_discovery_and_delegation(self):
        with tempfile.TemporaryDirectory() as directory:
            scripts_dir = pathlib.Path(directory) / "vm-scripts"
            lib_dir = scripts_dir / "lib"
            lib_dir.mkdir(parents=True)
            (lib_dir / "helper.sh").write_text("# ignored helper dir\n")

            (scripts_dir / "customos").write_text(
                'OS_TITLE="Custom OS"\n'
                'PLATFORM_SUMMARY="Custom test platform"\n'
                'DEFAULT_IMAGE="/nonexistent/custom.qcow2"\n'
                'SOCKET_DIR="' + str(pathlib.Path(directory) / "sock") + '"\n'
                'platform_run() {\n'
                '    echo "DELEGATED:$*"\n'
                '}\n'
            )

            env = os.environ.copy()
            env["VM_SCRIPTS_DIR"] = str(scripts_dir)

            # 1. Dynamic list includes customos and ignores lib/ directory
            list_res = subprocess.run(
                [str(VM_CLI), "list"],
                cwd=REPO_ROOT,
                env=env,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(list_res.returncode, 0, list_res.stderr)
            self.assertIn("customos", list_res.stdout)
            self.assertIn("Custom OS", list_res.stdout)
            self.assertNotIn("\nlib ", list_res.stdout)

            # 2. Overridden function delegates to platform_run
            run_res = subprocess.run(
                [str(VM_CLI), "customos", "run", "uname", "-a"],
                cwd=REPO_ROOT,
                env=env,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(run_res.returncode, 0, run_res.stderr)
            self.assertEqual(run_res.stdout.strip(), "DELEGATED:uname -a")

            # 3. Non-overridden function falls back to platform-neutral vm_default_status
            status_res = subprocess.run(
                [str(VM_CLI), "customos", "status"],
                cwd=REPO_ROOT,
                env=env,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(status_res.returncode, 0, status_res.stderr)
            self.assertIn("Custom OS VM is not running.", status_res.stdout)

    def test_vnc_absolute_pointer_click_over_unix_socket(self):
        with tempfile.TemporaryDirectory() as directory:
            sock_path = os.path.join(directory, "vnc.sock")
            events = []
            encodings_seen = []

            srv = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            srv.bind(sock_path)
            srv.listen(1)

            def serve_once():
                conn, _ = srv.accept()
                with conn:
                    conn.sendall(b"RFB 003.008\n")
                    conn.recv(12)
                    conn.sendall(b"\x01\x01")  # 1 security type: None (1)
                    conn.recv(1)
                    conn.sendall(struct.pack(">I", 0))  # SecurityResult OK
                    conn.recv(1)  # ClientInit
                    # ServerInit: 800x600, 32bpp, name="MOCK"
                    pixel_fmt = struct.pack(">BBBBHHHBBB3x", 32, 24, 0, 1, 255, 255, 255, 16, 8, 0)
                    conn.sendall(struct.pack(">HH", 800, 600) + pixel_fmt + struct.pack(">I", 4) + b"MOCK")

                    while True:
                        hdr = conn.recv(1)
                        if not hdr:
                            break
                        mtype = hdr[0]
                        if mtype == 2:  # SetEncodings
                            _, count = struct.unpack(">BH", conn.recv(3))
                            for _ in range(count):
                                encodings_seen.append(struct.unpack(">i", conn.recv(4))[0])
                        elif mtype == 3:  # FramebufferUpdateRequest
                            conn.recv(9)
                            # Reply with PointerTypeChange(-257) + 1x1 Raw(0)
                            conn.sendall(
                                struct.pack(">BBH", 0, 0, 2)
                                + struct.pack(">HHHHi", 1, 0, 0, 0, -257)
                                + struct.pack(">HHHHi", 0, 0, 1, 1, 0)
                                + b"\x00\x00\x00\x00"
                            )
                        elif mtype == 5:  # PointerEvent
                            mask, px, py = struct.unpack(">BHH", conn.recv(5))
                            events.append((mask, px, py))

            thread = threading.Thread(target=serve_once, daemon=True)
            thread.start()
            try:
                res = subprocess.run(
                    ["bash", "-s", "--", str(VM_COMMON), sock_path],
                    input='source "$1"\nvm_cmd_mouse_click "$2" 413 299 1 1\n',
                    capture_output=True,
                    text=True,
                    check=False,
                )
                thread.join(timeout=5.0)
            finally:
                srv.close()

            self.assertEqual(res.returncode, 0, res.stderr)
            self.assertIn(-257, encodings_seen)
            self.assertEqual(
                events,
                [
                    (0, 409, 299),
                    (0, 413, 299),
                    (1, 413, 299),
                    (0, 413, 299),
                ],
            )

    def test_gui_vision_diff_and_drawn_checks(self):
        with tempfile.TemporaryDirectory() as directory:
            bg = os.path.join(directory, "bg.png")
            drawn = os.path.join(directory, "drawn.png")
            blank = os.path.join(directory, "blank.png")

            subprocess.run(["convert", "-size", "800x600", "xc:#1e5aa8", bg], check=True)
            subprocess.run([
                "convert", bg,
                "-fill", "#f4f4f4", "-draw", "rectangle 100,60 700,520",
                "-fill", "#222222", "-draw", "rectangle 140,110 480,140",
                "-fill", "#0066cc", "-draw", "rectangle 140,260 320,300",
                "-fill", "#333333", "-draw", "rectangle 140,420 560,450",
                "-fill", "#cc3300", "-draw", "rectangle 360,260 520,300",
                "-fill", "#228833", "-draw", "rectangle 520,110 650,140",
                drawn,
            ], check=True)
            subprocess.run([
                "convert", bg,
                "-fill", "#ffffff", "-draw", "rectangle 100,60 700,520",
                blank,
            ], check=True)

            res_diff = subprocess.run(
                ["bash", "-s", "--", str(VM_COMMON), bg, drawn],
                input='source "$1"\nvm_gui_vision diff-window "$2" "$3"\n',
                capture_output=True, text=True, check=True,
            )
            diff_data = json.loads(res_diff.stdout)
            self.assertEqual(diff_data["bbox"], [100, 60, 602, 462])

            # Verify sparse 1px focus-border changes do not merge with a disjoint new window
            ext = os.path.join(directory, "ext.png")
            subprocess.run([
                "convert", drawn,
                "-fill", "none", "-stroke", "#0088ff", "-draw", "rectangle 140,200 380,224",
                "-stroke", "none", "-fill", "#fffcd2", "-draw", "rectangle 520,180 760,360",
                ext,
            ], check=True)
            res_ext_diff = subprocess.run(
                ["bash", "-s", "--", str(VM_COMMON), drawn, ext],
                input='source "$1"\nvm_gui_vision diff-window "$2" "$3"\n',
                capture_output=True, text=True, check=True,
            )
            ext_bbox = json.loads(res_ext_diff.stdout)["bbox"]
            self.assertGreaterEqual(ext_bbox[0], 500)
            self.assertEqual(ext_bbox[2], 242)

            res_drawn = subprocess.run(
                ["bash", "-s", "--", str(VM_COMMON), drawn],
                input='source "$1"\nvm_gui_vision check-drawn "$2" 100 60 600 460\n',
                capture_output=True, text=True, check=True,
            )
            self.assertTrue(json.loads(res_drawn.stdout)["ok"])

            res_blank = subprocess.run(
                ["bash", "-s", "--", str(VM_COMMON), blank],
                input='source "$1"\nvm_gui_vision check-drawn "$2" 100 60 600 460\n',
                capture_output=True, text=True, check=True,
            )
            self.assertFalse(json.loads(res_blank.stdout)["ok"])

    def test_gui_ocr_screen_and_row_assertions(self):
        with tempfile.TemporaryDirectory() as directory:
            text_img = os.path.join(directory, "text.png")
            subprocess.run([
                "convert", "-size", "600x240", "xc:white",
                "-fill", "black", "-pointsize", "22",
                "-annotate", "+30+70", "AlphaRowOne TypedPath482",
                "-annotate", "+30+140", "BetaRowTwo TabTarget935",
                text_img,
            ], check=True)

            ok_screen = subprocess.run(
                ["bash", "-s", "--", str(VM_COMMON), text_img],
                input='source "$1"\n_vm_gui_assert_screen_contains "$2" "TypedPath482" "TabTarget935"\n',
                capture_output=True, text=True, check=False,
            )
            self.assertEqual(ok_screen.returncode, 0, ok_screen.stderr)

            ok_row = subprocess.run(
                ["bash", "-s", "--", str(VM_COMMON), text_img],
                input='source "$1"\n_vm_gui_assert_row_contains "$2" 62 "TypedPath482" 20\n_vm_gui_assert_row_contains "$2" 132 "TabTarget935" 20\n',
                capture_output=True, text=True, check=False,
            )
            self.assertEqual(ok_row.returncode, 0, ok_row.stderr)

            wrong_row = subprocess.run(
                ["bash", "-s", "--", str(VM_COMMON), text_img],
                input='source "$1"\n_vm_gui_assert_row_contains "$2" 62 "TabTarget935" 20\n',
                capture_output=True, text=True, check=False,
            )
            self.assertNotEqual(wrong_row.returncode, 0)


if __name__ == "__main__":
    unittest.main()
