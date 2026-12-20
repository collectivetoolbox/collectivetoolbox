# dc-exec

A minimal, portable, debugging-oriented C implementation of the Collective Toolbox (`Dc`) document execution environment, built around a vendored copy of [`abdimoallim/wasmrt`](https://github.com/abdimoallim/wasmrt).

Designed for simplicity, readability, and inspecting replay/determinism behavior. The project's own code (`dctf`, `graph`, `wasm_asm`, `host`, `main`) is written in portable C89/K&R-friendly style with no compiler extensions (`cp_t` represents 128-bit unsigned integers as `unsigned char b[16]`).

## Files

- `dctf.h` / `dctf.c` -- DcTF byte/codepoint codec, 128-bit `cp_t` helpers, dynamic buffers, and Dc `number` / `string` codecs.
- `graph.h` / `graph.c` -- `.ctbnbdl` v3 bundle reader, binary-frame-to-character conversion, sorted node store, `591`/`592` inactive marking, property source resolution (`611`/`571`/`614`), recursive System ID expansion for Wasm source, and raw `1961` query engine (with `1938 641 P` pinning and a 64-bit per-node occurrence Bloom filter).
- `wasm_asm.h` / `wasm_asm.c` -- Dc Wasm source (`1927 559 275 275 ... 560 1928`) to WebAssembly binary assembler. Intercepts `__ctb_capability_yield()` by importing `env::__ctb_capability_yield` at function index `0` and replacing its stub body with `call 0; end`.
- `host.h` / `host.c` -- `wasmrt` execution host implementing the `0..31` memory header, `step() -> i32` loop (`0` done, `1` frame, `2` service request), `__ctb_capability_yield()` callback, `1940` nested execution, `1939` active query bootstrapping (`f1683`, `f1680`, `f1684`, `f1681`), and interactive/CLI request answering.
- `main.c` -- Minimal debugging CLI.
- `wasmrt.h` / `LICENSE.wasmrt` -- Vendored in-tree copy of `abdimoallim/wasmrt` (Apache-2.0) with fixes noted below.
- `build.sh` -- Builds `dc-exec` with `gcc` on Linux.

## Building

```bash
./build.sh
```

By default this runs `gcc -O2 ... -lm -o dc-exec`. You can override `CC` or `OUT`:

```bash
CC=clang OUT=dc-exec-clang ./build.sh
```

## Examples

### 1. Run a simple document from the CLI (`235 "Hi" l10 236`)

```bash
./dc-exec \
  --bundle /path/to/85899_34592.ctbnbdl \
  --doc-hex f49083ab48690af49083ac \
  -v
```

Or more simply:

```bash
./dc-exec \
  --bundle /path/to/85899_34592.ctbnbdl \
  --doc-hex 48690a \
  -v
```

### 2. Run the `"Hello, World!"` document stored in the graph

In `85899_34592.ctbnbdl`, node `8590053885` prints `"Hello, World!"`, using some programming syntax for demonstration:

```bash
./dc-exec \
  --bundle /path/to/85899_34592.ctbnbdl \
  --doc-node 8590053885 \
  -v
```

### 3. Pass a document file and input, dump assembled Wasm

```bash
./dc-exec \
  --bundle /path/to/85899_34592.ctbnbdl \
  --doc-file mydoc.dctf \
  --input "hello" \
  --dump-kernel kernel.wasm \
  --dump-doc doc.wasm \
  --hex \
  --trace
```

### 4. Interactive / CLI-answered host requests (for replay & determinism debugging)

Prompt on stdin for every host request (enter reply hex bytes, press Enter to fall back to the built-in handler, or type `q` to abort):

```bash
./dc-exec \
  --bundle /path/to/85899_34592.ctbnbdl \
  --doc-hex f49083ab48690af49083ac \
  --interactive \
  --trace
```

Or supply a default reply for unhandled custom host requests:

```bash
./dc-exec \
  --bundle /path/to/85899_34592.ctbnbdl \
  --doc-hex f49083ab48690af49083ac \
  --answer-hex f49084bc
```

To skip bootstrapping the `1939` active query program (useful when answering `1939` requests manually or testing `1936` isolation):

```bash
./dc-exec \
  --bundle /path/to/85899_34592.ctbnbdl \
  --doc-hex f49083ab48690af49083ac \
  --no-active-query \
  --trace
```

## Notes on `abdimoallim/wasmrt`

Testing against the real `85899_34592.ctbnbdl` graph uncovered several issues in upstream `wasmrt.h`, which are patched in-tree here:

1. **Load/store bounds check bug**: Both load and store handlers checked `addr + 8 > inst->mem.size` regardless of access width (`1`, `2`, `4`, or `8` bytes) and performed 32-bit `addr + offset` addition without overflow protection. Patched to compute `uint64_t eff_addr` and check `eff_addr + width > inst->mem.size`.
2. **Static table & memory limits**: The compiled Dc bootstrap modules (`f1684`: 330 funcs, 1,092 globals, 1,423 exports; `f1681`: 517 funcs, 1,100 globals, 1,618 exports; `boot-bundler`: ~109 MiB linear memory; `q-1684`: >1,024 locals) exceeded `wasmrt`'s default limits. Raised `WASM_MAX_LOCALS=4096`, `WASM_MAX_STACK=4096`, `WASM_MAX_FUNCS=2048`, `WASM_MAX_TYPES=1024`, `WASM_MAX_EXPORTS=4096`, `WASM_MAX_GLOBALS=2048`, and `WASM_MAX_MEMORY=512 MiB`.
3. **Call-frame overhead & stack overflow**: `exec_code` originally allocated `exec_frame` and `call_args[WASM_MAX_LOCALS]` on the C stack and zeroed the entire `locals` array on every call. Patched to zero only `fn->local_count` slots, shrink `call_args` to `256`, and reuse `exec_frame` structs via a simple pool (`g_frame_pool`) to avoid both C stack overflow and glibc `mmap`/`munmap` churn.
4. **Performance recommendation**: Because `wasmrt` re-decodes LEB128 on every instruction, bootstrapping `1939` (`f1683`/`f1680`/`f1684`/`f1681` -> `q-1684` -> `q-1681` -> `q-1683` -> `q-1680`) is quite slow. For heavy interactive/CI replay runs, consider replacing `wasmrt.h` with a faster embeddable C Wasm runtime such as **wasm3** or **WAMR** (in fast-interpreter mode).
