# `hosts/mini/` — Minimal Collective Toolbox alternative host

`hosts/mini/` is a minimal, self-contained, educational C implementation of the Collective Toolbox document execution environment. It is meant to be portable with minimal changes to many systems, favoring simplicity of understanding over performance or capabilities. It's probably mostly interesting for 'retrocomputing' or as a starting point for other ports. It's not fast. It has no dependencies on external libraries.

---

## 1. Execution Model & Cold-Boot Chain

In Collective Toolbox, display and execution are a single deterministic operation governed by `Dc 1936` (`"Dc document execution kernel"`):

1. **System-Graph Loading (`grp_rd.c`, `graph.c`, `grp_idx.c`, `grp_rsr.c`, `grp_xwm.c`, `grp_qry.c`)**:
   Streams `.ctbnbdl` (v3 and v4) node bundles (either whole `--bundle` files or byte-sliced `--bundle-part` / `--part-list` shards) into sorted `vmem_t` tables, building `O(log N)` indexes for `Dc 591` (`"Supersedes"`), `Dc 592` (`"Retracts"`), `Dc 646` (`"In context of"`), and 64-bit per-node token Bloom filters (plus a fast RAM inverted index when `sizeof(int) >= 4` and unpaged).
2. **Kernel & Compiler Source Bootstrap (`host.c`, `host_aq.c`, `wasm_asm.c`, `wasm_as2.c`)**:
   Resolves `Dc 1936` from the System graph, expands its Dc-WASM token graph, assembles it to WebAssembly v1 bytecode (enforcing the frozen `BootstrapKernelVersion::V1` deterministic allowlist), and runs `step()` over the **32-byte linear-memory mailbox ABI** (`mem[0..31]`):
   - `0..3`   : `in_ptr` (`u32` LE guest input slice offset)
   - `4..7`   : `in_len` (`u32` LE guest input slice byte length)
   - `8..11`  : `out_ptr` (`u32` LE guest output / capability-request offset)
   - `12..15` : `out_len` (`u32` LE guest output / capability-request length)
   - `16..31` : `Dc 641` (`u128` LE active System-graph watermark / pin)
   From unlowered graph source alone, `Dc 1936` bootstraps Stage 0 `f1683` (StageL bundler) and `f1680` (StageL->Wasm compiler), compiles Stage 1 `f1684` (StageR bundler) and `f1681` (StageR->StageL compiler), compiles the StageR supervisor kernel (`kernelEntryDcmm`), and compiles the target document into a Dc-WASM program (or returns a direct `Dc 552` error / `Dc 1968` resource-limits / `Dc 1943` replay envelope).
3. **Deterministic Capability Dispatch (`host_rq.c`, `p_sup.c`, `p_sup2.c`)**:
   When a guest module calls `env.__ctb_capability_yield` (or returns `2` from `step()`), the supervisor services:
   - `Dc 1938` (`"Resolve to pin"`): validates `Dc 1965..1966` and legacy `Dc 641` pin bounds monotonically (`new_pin <= outer_pin <= watermark`) and propagates the narrowed pin to all nested queries and child modules.
   - `Dc 1961` (`"Direct raw query of System block of global graph"`): exact watermark (`641 600`), verbatim/reverse node (`617 .. 618`), and paginated multi-token intersection (`310 640 .. 311`) queries.
   - `Dc 1940` (`"Execute pure WASM program"`): assembles and runs nested pure Dc-WASM modules while preserving embedded `DcMixed3` (`0x80..0x84`) binary frames at `1.0x` size (`dm_uwst` / `dm_wrst`).
   - `Dc 1939` (`"Minimal query of system graph"`): lazily cold-boots and memoizes the in-graph `minimal_query.sr3` active-query Wasm module.
   - `--interactive` / `--answer-hex`: hex prompt on `stdin` or static reply fallback for debugging and future capability extensions (`Dc 2616`).

---

## 2. Addressing Platform Variation Without `#ifdef`s

Every source file in `hosts/mini/` (except the 240-line ISO C OS shim `cmp_std.c`) is written in subset of pre-ANSI Research UNIX V4/V5 K&R C selected to be accepted by various compilers:

| Axis of Variation | How `hosts/mini/` Handles It Without `#ifdef`s |
| :--- | :--- |
| **OS & C Library** | All I/O, memory, string, and process primitives go through `compat.h`. Build scripts link **either** `cmp_std.c` (ISO C89 `<stdio.h>`, `<stdlib.h>`, `<string.h>`) **or** `cmp_v5.c` (UNIX V4/V5 `open`, `creat`, `read`, `write`, `seek`, `unlink`, a self-contained coalescing `sbrk()` free-list allocator replacing V4/V5 `/lib/libc.a`'s aborting `alloc.o`, `fork`/`execv`/`wait`, and `c_exit` for V4/V5 `/lib/crt0.o` which executes `clr r0; sys exit` after `main()`). |
| **Endianness & Word Width (`16` / `32` / `64`-bit)** | Guest `i32` (`char[4]`), `i64` (`char[8]`), `v128` (`char[16]`), `Dc` codepoints (`cp_t.b[16]`), linear-memory offsets, and graph node counts (`gp_cnt4[4]`) are little-endian byte arrays manipulated by `wr_num.c` (`wn_*`) and `dctf.c` (`cp_*`). Native `int` width is only queried at runtime (`sz = sizeof sz; if (sz >= 4) ...`) for progressive fast paths such as `gp_obks` and direct RAM LEB128/branch decoding. |
| **Float-Free Determinism** | Hardware floats vary incompatibly across targets (PDP-11 DEC D-float vs IEEE-754 NaN payloads). Per `BootstrapKernelVersion::V1` and EM3 software `std/float`, all Wasm floating-point types and opcodes are rejected at parse/assembly time; `libm` (`-lm`) is never needed. |
| **RAM vs Disk (`56 KiB` to multi-GiB)** | `vmem.h` / `vmem.c` provides a 32-bit virtual byte arena (`vmem_t`). On 32/64-bit hosts it uses contiguous heap RAM (`vm_ram`). On 16-bit hosts—or whenever `c_alloc` returns `C_NULL` or `--ram-kb <N>` is reached—it transparently spills to a 4-page (`2 KiB`) LRU cache backed by `512 KiB` sparse shard files (`<wdir>/v<id>_<shd>`) through a 3-descriptor pool (`VM_NFDS = 3` < V4/V5's 15-fd limit). |
| **Filesystem & `seek` Limits** | UNIX V4/V5 regular files cap at `1 MiB` (`8 * 256 * 512` bytes), directory entries cap at 14 bytes (`DIRSIZ = 14`), `exec` args cap at `512` bytes (`NCARGS`), and `seek()` takes a 16-bit signed `int`. `vmem` shards cap at `512 KiB` with `<= 11`-char names; `c_sk32`/`c_tl32` in `cmp_v5.c` combine V4/V5 512-byte block `seek(fd, blk, 4)` with byte `seek(fd, rem, 1)`; and `--part-list` streams arbitrary numbers of `<= 512 KiB` bundle slices across multiple disks with a `< 80`-byte `argv`. |
| **16-Bit Code-Size Ceiling** | On 32/64-bit hosts, `./build.sh` links one binary (`dc-exec`). On 16-bit UNIX V4/V5 (`56 KiB` non-split address space, `64 KiB` physical RAM and no `/lib/c2` on V4), `build_v5.sh` links the **same sources** into eight `39..50 KiB` cooperating passes (`dc-exec` linked `-n` shared text, `dc-idx`, `dc-qry`, `dc-xwm`, `dc-asm`, `dc-wini`, `dc-wrun`, `dc-wxop`) coordinated via `c_run` and `we_msav`/`we_mres` + `we_isav`/`we_ires` Wasm module/instance checkpointing—just like UNIX `/bin/cc` -> `/lib/c0`, `/lib/c1`, `/bin/as`. |
| **Pre-ANSI K&R Dialect** | Byte `0` of every file with `#include`/`#define` is `#`; `#define` precedes multiline comments; zero `#ifdef`s and zero nested `#include`s (header stacks stay well under `/lib/c0`'s 200-entry `hshtab`); 8-char local identifiers and 7-char unique external symbols; unique struct member prefixes; pointer-returning `extern` functions declared inside calling function bodies (avoiding V4 `/lib/c0` file-scope BSS definitions and V5 unused `.globl` references). |

---

## 3. Source File Map

- **Portability & Virtual Memory**:
  - `compat.h`, `cmp_std.c`, `cmp_v5.c` — OS shim header, ISO C89 backend, and 1973/1974 Research UNIX V4/V5 PDP-11 syscall + `sbrk()` free-list backend.
  - `vmem.h`, `vmem.c` — Progressive in-RAM / `512 KiB`-sharded LRU disk-paged 32-bit virtual byte arena (`vmem_t`).
- **Codecs & System Graph**:
  - `dctf.h`, `dctf.c`, `dctf_m.c` — 128-bit `cp_t`, strict `DcTF` UTF-8-like codec, `O(1)`-RAM 2-sector token pager (`cp_sfil`/`cp_at`), `DcMixed3`/`DcMixed2` binary-frame codec (`dm_*`), and `[number]`/`[string]`/`[pin_description]` helpers.
  - `graph.h`, `grp_rd.c`, `graph.c`, `grp_idx.c`, `grp_rsr.c`, `grp_xwm.c`, `grp_qry.c` — Streaming `.ctbnbdl` v3/v4 loader, `u32`-indexed `vmem_t` node/body/supersession/context/Bloom tables, `O(1)` `grp_save`/`grp_open` disk attach, pin-exact `grp_rsrc`/`grp_xwm`, and `Dc 1961` query engine.
- **Dc-WASM Assembler & Float-Free WebAssembly Engine**:
  - `wasm_asm.h`, `wasm_asm.c`, `wasm_as2.c` — Two-pass `BootstrapKernelVersion::V1` deterministic Dc-WASM -> `.wasm` binary assembler.
  - `wr_val.h`, `wasmrt.h`, `wr_be.h`, `wr_num.c`, `wr_parse.c`, `wr_prs2.c`, `wr_prs3.c`, `wr_stk.c`, `wr_init.c`, `wr_ini2.c`, `wr_exec.c`, `wr_disp.c`, `wr_cal.c`, `wr_ops.c`, `wr_ext.c`, `wr_xfc.c`, `wr_simd.c`, `wr_sim2.c`, `wr_ckpt.c`, `wr_mckp.c`, `wr_msav.c`, `wr_std.c`, `wr_std2.c` — Float-free, endian-neutral, explicit-frame-stack WebAssembly interpreter with `vmem_t` bytecode/linear-memory paging, branch-target cache, `O(1)` tail calls, 33-bit `u64` bounds checks, integer `0xFC`/`0xFD` bulk-memory & SIMD ops, and module/instance checkpointing.
- **Supervisors, 16-Bit Multi-Pass Entry Points, & Self-Tests**:
  - `host.h`, `host.c`, `host_rq.c`, `host_aq.c`, `main.c` — Single-binary `dc-exec` supervisor and CLI (`build.sh`).
  - `p_sup.h`, `p_sup.c`, `p_sup2.c`, `p_idx.c`, `p_qry.c`, `p_xwm.c`, `p_asm.c`, `p_wini.c`, `p_wrun.c`, `p_wxop.c` — Eight-binary 16-bit Research UNIX V4/V5 passes (`dc-exec`, `dc-idx`, `dc-qry`, `dc-xwm`, `dc-asm`, `dc-wini`, `dc-wrun`, `dc-wxop`; `build_v5.sh`).
  - `_cmptst.c`, `_wrtst.c` — Standalone unit/smoke test suites for `compat`+`vmem`+`dctf`+`graph`+`wasm_asm` and `wasmrt`.

---

## 4. Building & Running

### A. Modern Linux / FreeBSD (64-bit & 32-bit)

```bash
cd hosts/mini
./build.sh
```

Override `CC`, `CFLAGS`, or `OUT` as needed (no `-lm` or external headers beyond C89 `<stdio.h>`, `<stdlib.h>`, `<string.h>`):

```bash
CC=clang CFLAGS="-O2" OUT=dc-exec-clang ./build.sh
```

Run a System-graph document (including cold-boot `Dc 1936` compilation):

```bash
# Unpinned graph document ("Hello, World!")
./dc-exec \
  --bundle ../../assets/data/graph-bundles/85899_34592.ctbnbdl \
  --bundle ../../assets/data/graph-bundles/85900_65143.ctbnbdl \
  --doc-node 8590053885

# Historically Dc 641-pinned document ("Hi!\nOK\n")
./dc-exec \
  --bundle ../../assets/data/graph-bundles/85899_34592.ctbnbdl \
  --bundle ../../assets/data/graph-bundles/85900_65143.ctbnbdl \
  --doc-node 8589958834

# Exercise the exact 16-bit sharded disk-paging tier & sliced bundles on Linux
mkdir -p /tmp/mini-work
./dc-exec \
  --bundle ../../assets/data/graph-bundles/85899_34592.ctbnbdl \
  --bundle ../../assets/data/graph-bundles/85900_65143.ctbnbdl \
  --work-dir /tmp/mini-work \
  --ram-kb 64 \
  --doc-node 8590053885
```

### PowerPC Mac OS X

- **Native build** (when Xcode / Developer Tools `/usr/bin/cc` is installed):
  ```sh
  CFLAGS="-O2" sh ./build.sh
  ```
- If you have the full ctoolbox repository you can also cross-compile from Linux:
  ```bash
  CC=../../scripts/powerpc-darwin-clang CFLAGS="-O2 -fno-strict-aliasing" OUT=dc-exec-ppc ./build.sh
  ```
  `scripts/powerpc-darwin-clang` compiles and links it. Copy `dc-exec-ppc` and run identically to Linux.

### C. Research UNIX V4/UNIX V5, PDP-11

1. **Storage preparation**:
   Because the full System graph (~65 MiB) + paged scratch shards exceed a single `2.4 MiB` RK05 pack and UNIX V4/V5's `1 MiB` single-file limit:
   - Slice `.ctbnbdl` bundle(s) into `<= 512 KiB` parts (`split -b 524288 ...`) across mounted SIMH disks (e.g. RP03 `/dev/rp0` 40 MiB packs or multiple RK05 `/dev/rk1..rk7` packs) and list their paths in order in a `parts.lst` manifest file (keeping `argv` well below V4/V5's 512-byte `NCARGS` ceiling).
   - Point `--work-dir` at a scratch mount with sufficient free blocks and inodes.
2. **Build natively with `/bin/cc` (`sh build_v5.sh`)**:
   ```sh
   sh build_v5.sh
   ```
   `build_v5.sh` deliberately omits `-O` by default so it works out of the box on **both** 1973 Research UNIX V4 (which lacks `/lib/c2`) and 1974 Research UNIX V5 (`cc -O` may be added on V5 for smaller text), and links `dc-exec` with `-n` (`0410` shared read-only text) so `fork()` on V4's 64 KiB physical memory duplicates only ~3 KiB of data/stack. `size dc-idx dc-qry dc-xwm dc-asm dc-wini dc-wrun dc-wxop dc-exec` verifies every pass binary fits below the 56 KiB PDP-11 address-space ceiling.
3. **Run**:
   ```sh
   ./dc-exec --part-list /rp0/parts.lst --work-dir /rp1 --doc-node 8590053885
   ```

---

## 5. Porting to a New Target

To bring up `dc-exec` on a bare-metal microcontroller, retro workstation, or custom OS without an ANSI C library:

1. Write a ~200-line `cmp_<target>.c` implementing the 23 functions in `compat.h`:
   - Binary file/flash/block-device handles: `c_open`, `c_close`, `c_read`, `c_write`, `c_seek`, `c_tell`, `c_sk32`, `c_tl32`, `c_unl`
   - Console I/O: `c_getc`, `c_putch`, `c_eputch`, `c_puts`, `c_eputs`
   - Heap & byte/string helpers: `c_alloc`, `c_calloc`, `c_reallc`, `c_free`, `c_mcpy`, `c_mmov`, `c_mset`, `c_mcmp`, `c_slen`, `c_scmp`, `c_sncmp`
   - Process exit & spawn (`c_run` is only needed for 16-bit multi-pass topology; stub `return -1;` for single-binary builds): `c_exit`, `c_run`
2. Compile and run `_cmptst.c` and `_wrtst.c` against `cmp_<target>.c` to validate 32-bit seeks, `vmem_t` RAM/paged arenas, endian-neutral `DcTF`/`DcMixed3`, graph queries, Dc-WASM assembly, and WebAssembly execution before running `dc-exec`.
