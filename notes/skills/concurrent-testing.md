# Isolated & Concurrent Testing and Benchmarking Guide

Cargo serializes `cargo test` invocations that share a `target/` directory (`Blocking waiting for file lock on build directory`) and executes compiled test binaries **sequentially** one crate/target at a time even after compiling them in parallel. Meanwhile, running standalone test or benchmark binaries outside Cargo hits strict `.rsrc` asset-bundle security and integrity checks in `ctb-storage-asset-bundle`.

Use the recipes below to run cross-crate test suites with full process-level parallelism and to run isolated `-C opt-level=3` microbenchmarks without `.rsrc`, lock-contention, or `40+ GB` disk-exhaustion pitfalls.

---

## Why Naive Isolated Runs Fail (Root Causes in `ctb-storage-asset-bundle`)

1. **Cross-directory symlinks (`ln -s`) to `.rsrc` bundles are rejected**:
   `resolve_allowed_candidate` in `src/storage/asset_bundle/asset_bundle.rs` accepts regular files (`is_file() && !is_symlink()`), and accepts a symlink **only** when its resolved target lives in the exact same parent directory as the executable (`resolved_parent == exe_dir`). Symlinking `built/ctoolbox.rsrc` into `/tmp/.../ctoolbox.rsrc` always fails with `Could not find ctoolbox.rsrc`.
2. **`/workspaces/ctoolbox` and `/tmp` are on different filesystem mounts**:
   Hardlinks (`ln`, zero disk cost and accepted as regular files) work instantaneously within `/workspaces` (e.g., into `/workspaces/ctoolbox/target/...`), whereas `ln` from `/workspaces/ctoolbox/built/*.rsrc` into `/tmp/...` fails with `EXDEV`. (Never place temporary builds inside Antigravity chat folders either, as the IDE indexes them as Artifacts and locks up.)
3. **`Resource bundle SHA256 mismatch` between `debug` and `release` builds**:
   `src/storage/asset_bundle/build.rs` embeds `CTB_ASSET_PACK_SHA256` (and `UUID`, plus `system_graph_history.rsrc` and `v86_images.rsrc` hashes) at compile time:
   - `debug` builds pass `include_rust_docs: false, write_debug_stubs: true`.
   - `release` builds pass `include_rust_docs: !CTB_SKIP_DOCS, write_debug_stubs: CTB_SKIP_DOCS`.
   At runtime, `verify_bundle_integrity` sets `is_dev = is_cargo_target_binary() || is_in_test() || is_debug_build()`. A standalone `-C opt-level=3` binary placed in `/tmp/bench` has `is_dev == false` and aborts if a subsequent `debug` build rewrote `built/ctoolbox.rsrc`!
4. **How `is_cargo_target_binary()` resolves `built/*.rsrc` automatically**:
   `workspace_root_for_cargo_target_exe` (`src/utilities/workspace_path_resolution.rs`) recognizes any executable at `<workspace>/target/[<triple>/]{debug,release}/[deps|examples]/<bin>` (where `<workspace>/Cargo.toml` exists). Placing standalone binaries in `<workspace>/target/.../deps/` automatically locates `<workspace>/built/ctoolbox.rsrc` (and sibling `built/system_graph_history.rsrc` / `built/v86_images.rsrc`) **and** sets `is_dev = true` with zero file copying.

---

## Recipe 1: True Cross-Crate Parallel Test Execution (Recommended Default)

Instead of spawning multiple `cargo test` processes against separate `CARGO_TARGET_DIR` trees (which duplicates `40+ GB` of artifacts and races on `built/ctoolbox.rsrc`), split **parallel compilation** from **parallel execution**:

1. Compile all target crates' unit and integration test binaries in **one** shared parallel Cargo pass (`--no-run --message-format=json`).
2. Execute the emitted test binaries concurrently across a process pool (holding **zero** Cargo directory locks while keeping every binary inside `<workspace>/target/x86_64-unknown-linux-musl/debug/deps/` so `.rsrc` resolution works automatically).

```bash
python3 - <<'PY'
import concurrent.futures, json, os, subprocess, sys, time

CRATES = [
    "ctb-formats-dcdata",
    "ctb-formats-stagel",
    "ctb-formats-dcstring",
    "ctb-formats-conversion",
    "ctb-wasm-substitute-rt",
    "ctb-wasm-substitutes-gen",
    "ctb-runtime",
    "ctb-renderer",
]
# Optional substring skip list for multi-hour ignored/soak targets if needed:
SKIP_BIN_PREFIXES = ()
MAX_PARALLEL_BINS = min(8, os.cpu_count() or 4)

cmd = [
    "cargo", "test", "--offline",
    "--target=x86_64-unknown-linux-musl",
    "--no-run", "--message-format=json",
]
for c in CRATES:
    cmd.extend(["-p", c])

print(f"[1/2] Compiling test binaries for {len(CRATES)} crates...")
t0 = time.perf_counter()
proc = subprocess.Popen(cmd, stdout=subprocess.PIPE, text=True)
test_bins = []
assert proc.stdout is not None
for line in proc.stdout:
    line = line.strip()
    if not line.startswith("{"):
        continue
    msg = json.loads(line)
    if msg.get("reason") == "compiler-artifact" and msg.get("profile", {}).get("test"):
        exe = msg.get("executable")
        if exe and not os.path.basename(exe).startswith(SKIP_BIN_PREFIXES):
            test_bins.append((msg["target"]["name"], exe))
rc = proc.wait()
if rc != 0:
    sys.exit(rc)
print(f"Compiled {len(test_bins)} test binaries in {time.perf_counter() - t0:.1f}s.")

def run_one(item):
    name, exe = item
    b0 = time.perf_counter()
    res = subprocess.run(
        [exe, "--test-threads=4"],
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
    )
    return name, exe, res.returncode, time.perf_counter() - b0, res.stdout

print(f"[2/2] Running {len(test_bins)} test binaries across {MAX_PARALLEL_BINS} workers...")
t1 = time.perf_counter()
failures = []
with concurrent.futures.ThreadPoolExecutor(max_workers=MAX_PARALLEL_BINS) as pool:
    for name, exe, code, dt, out in pool.map(run_one, test_bins):
        status = "OK" if code == 0 else f"FAIL({code})"
        print(f"  [{status}] {name} ({dt:.1f}s)")
        if code != 0:
            failures.append((name, exe, out))

print(f"Finished batch in {time.perf_counter() - t1:.1f}s ({len(failures)} failed).")
for name, exe, out in failures:
    print(f"\n================ FAILURE: {name} ({exe}) ================")
    print(out[-8000:])
sys.exit(1 if failures else 0)
PY
```

---

## Recipe 2: Standalone `-C opt-level=3` Microbenchmarks Linked Against Workspace `.rlib`s

When benchmarking generated substitutes or internal crates directly with `rustc -C opt-level=3`:

1. Always pass `CTB_SKIP_DOCS=1` to `cargo build --release` so `ctb-storage-asset-bundle/build.rs` uses lightweight debug doc stubs without requiring a full `rustdoc` tree.
2. Keep `--target=x86_64-unknown-linux-musl` consistent between `cargo build` and `rustc` (`target/x86_64-unknown-linux-musl/release/deps`).
3. Write the compiled benchmark executable directly into `target/x86_64-unknown-linux-musl/release/deps/<bench_name>` (and scratch `.rs` source into `target/bench_scratch/`). Because the binary lives inside `<workspace>/target/<triple>/release/deps/`, `is_cargo_target_binary()` returns `true`, automatically resolving `built/ctoolbox.rsrc` and `built/system_graph_history.rsrc` and avoiding `SHA256 mismatch` panics.

```bash
CTB_SKIP_DOCS=1 cargo build --release --offline \
  --target=x86_64-unknown-linux-musl \
  -p ctb-wasm-substitute-rt \
  -p ctb-sub-std-core \
  -p ctb-sub-std-formats \
  -p ctb-formats-dctf \
  -p ctb-formats-dcdata

python3 - <<'PY'
import glob, os, subprocess

DEPS_DIR = "target/x86_64-unknown-linux-musl/release/deps"

def find_rlib(crate_ident: str) -> str:
    cands = sorted(
        glob.glob(f"{DEPS_DIR}/lib{crate_ident}-*.rlib"),
        key=os.path.getmtime,
    )
    if not cands:
        raise RuntimeError(f"Missing .rlib for {crate_ident} in {DEPS_DIR}")
    return cands[-1]

os.makedirs("target/bench_scratch", exist_ok=True)
bench_rs = "target/bench_scratch/bench_main.rs"
# Output directly into DEPS_DIR so `is_cargo_target_binary()` is true!
bench_bin = f"{DEPS_DIR}/ctb_adhoc_bench_main"

with open(bench_rs, "w", encoding="utf-8") as f:
    f.write("""
fn main() {
    let sg = ctb_formats_dcdata::SeedGraphIndex::shared().expect("rsrc loaded");
    println!("Loaded SeedGraphIndex with {} nodes", sg.nodes().len());
}
""")

subprocess.run([
    "rustc", "--edition", "2024", "-C", "opt-level=3",
    "--target", "x86_64-unknown-linux-musl",
    "-L", f"dependency={DEPS_DIR}",
    "--extern", f"ctb_wasm_substitute_rt={find_rlib('ctb_wasm_substitute_rt')}",
    "--extern", f"ctb_sub_std_core={find_rlib('ctb_sub_std_core')}",
    "--extern", f"ctb_sub_std_formats={find_rlib('ctb_sub_std_formats')}",
    "--extern", f"ctb_formats_dctf={find_rlib('ctb_formats_dctf')}",
    "--extern", f"ctb_formats_dcdata={find_rlib('ctb_formats_dcdata')}",
    bench_rs, "-o", bench_bin,
], check=True)

subprocess.run([bench_bin], check=True)
PY
```

*(If a standalone binary ever must execute outside `<workspace>/target/.../deps/`, place its directory on `/workspaces`—never `/tmp`—and **hardlink** both bundles alongside the executable with `ln /workspaces/ctoolbox/built/ctoolbox.rsrc <dir>/ctoolbox.rsrc` and `ln /workspaces/ctoolbox/built/system_graph_history.rsrc <dir>/system_graph_history.rsrc`, never `ln -s`.)*

---

## Recipe 3: Concurrent Compilations Across Git Worktrees (Baseline vs. Candidate)

Never run two concurrent `cargo` builds inside the **same** checkout when `ctb-storage-asset-bundle/build.rs` may execute, as both processes write `<repo>/built/ctoolbox.rsrc`. When you genuinely need two builds compiling simultaneously (e.g., A/B benchmarking baseline vs. candidate):

1. Verify free disk space first (`df -h /workspaces/ctoolbox` must remain `>= 25 GB`; a full target directory can use `40+ GB`).
2. Create the worktree on `/workspaces` (same mount for zero-cost hardlinks, outside `/workspaces/ctoolbox` and outside Antigravity chat folders):
   ```bash
   git worktree add --detach /workspaces/ctb-wt-bench HEAD
   mkdir -p /workspaces/ctb-wt-bench/built
   ln /workspaces/ctoolbox/built/ctoolbox.rsrc /workspaces/ctb-wt-bench/built/ctoolbox.rsrc
   ln /workspaces/ctoolbox/built/system_graph_history.rsrc /workspaces/ctb-wt-bench/built/system_graph_history.rsrc
   ```
3. Run builds in the worktree with `CTB_SKIP_DOCS=1`, and remove the worktree (`git worktree remove /workspaces/ctb-wt-bench`) as soon as A/B comparison finishes so disk space is reclaimed immediately. Never run `git reset`, `git checkout`, or `rm` on append-only graph/ledger files in the primary workspace.
