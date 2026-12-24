#include "compat.h"
#include "wr_be.h"
/* SPDX-License-Identifier: AGPL-3.0-or-later */
/*
 * This file is part of Collective Toolbox, a database and document workspace and utilities.
 * Copyright (C) 2026 Collective Toolbox Developers
 * Contact: info@collectivetoolbox.com
 *
 * This program is free software: you can redistribute it and/or modify it under
 * the terms of the GNU Affero General Public License as published by the Free
 * Software Foundation, either version 3 of the License, or (at your option) any
 * later version.
 *
 * This program is distributed in the hope that it will be useful, but WITHOUT ANY
 * WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR
 * A PARTICULAR PURPOSE.  See the GNU Affero General Public License for more details.
 *
 * You should have received a copy of the GNU Affero General Public License along
 * with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

/* Minimal standalone Wasm execution smoke test (pure K&R C, no .ctbnbdl).
 * Builds a Wasm binary in memory:
 *   type 0: () -> ()
 *   type 1: () -> i32
 *   import 0: "env" "__ctb_capability_yield" (func type 0)
 *   func 1: type 1, export "step"
 *   memory 0: min 1 page
 *   code for step():
 *     i32.const 0; i32.const 1234; i32.store align=2 offset=0
 *     call 0   (yield -> reads 1234 from linear memory[0..1], writes 100 to mem[4..5])
 *     i32.const 4; i32.load align=2 offset=0
 *     i32.const 42; i32.add              (-> 142)
 *     end
 */

/*
 * Shared test state inspected after wr_call() returns:
 *   yld_seen - number of times the host yield callback was invoked
 *   yld_val  - 16-bit little-endian value read from guest linear memory[0..1]
 */
int yld_seen;
int yld_val;

/*
 * test_yld (test_yield_callback):
 * Invoked when the guest Wasm module executes `call 0`
 * (`env.__ctb_capability_yield`). Verifies the guest's store of 1234 at
 * linear memory offset 0, and writes 100 (little-endian i32) to offset 4
 * for the guest to read back.
 */
int test_yld(in)
wr_inst_t *in;
{
  char *mem; /* pointer to guest linear memory base */
  int lo;    /* low byte of 16-bit value at mem[0] */
  int hi;    /* high byte of 16-bit value at mem[1] */
  char *wr_mptr();

  yld_seen = yld_seen + 1;
  mem = wr_mptr(in);
  if (mem) {
    lo = mem[0] & 0377;
    hi = mem[1] & 0377;
    yld_val = lo | (hi << 8);
    mem[4] = 100;
    mem[5] = 0;
    mem[6] = 0;
    mem[7] = 0;
  }
  return 0;
}

int main()
{
  char mod[128];
  int n;
  wr_mod_t *wm;
  wr_inst_t *wi;
  int fidx;
  int ret;
  wr_mod_t *wr_mnew();
  wr_inst_t *wr_inew();

  n = 0;
  /* magic + version */
  mod[n++] = 0; mod[n++] = 0141; mod[n++] = 0163; mod[n++] = 0155;
  mod[n++] = 1; mod[n++] = 0; mod[n++] = 0; mod[n++] = 0;
  /* type section (id=1, size=8): 2 types */
  mod[n++] = 1; mod[n++] = 8; mod[n++] = 2;
  /* type 0: () -> () */
  mod[n++] = 0140; mod[n++] = 0; mod[n++] = 0;
  /* type 1: () -> i32 */
  mod[n++] = 0140; mod[n++] = 0; mod[n++] = 1; mod[n++] = 0177;
  /* import section (id=2, size=30): 1 import "env" "__ctb_capability_yield" func 0 */
  mod[n++] = 2; mod[n++] = 30; mod[n++] = 1;
  mod[n++] = 3; mod[n++] = 'e'; mod[n++] = 'n'; mod[n++] = 'v';
  mod[n++] = 22;
  mod[n++] = '_'; mod[n++] = '_'; mod[n++] = 'c'; mod[n++] = 't';
  mod[n++] = 'b'; mod[n++] = '_'; mod[n++] = 'c'; mod[n++] = 'a';
  mod[n++] = 'p'; mod[n++] = 'a'; mod[n++] = 'b'; mod[n++] = 'i';
  mod[n++] = 'l'; mod[n++] = 'i'; mod[n++] = 't'; mod[n++] = 'y';
  mod[n++] = '_'; mod[n++] = 'y'; mod[n++] = 'i'; mod[n++] = 'e';
  mod[n++] = 'l'; mod[n++] = 'd';
  mod[n++] = 0; mod[n++] = 0;
  /* function section (id=3, size=2): 1 func of type 1 */
  mod[n++] = 3; mod[n++] = 2; mod[n++] = 1; mod[n++] = 1;
  /* memory section (id=5, size=3): 1 mem min=1 */
  mod[n++] = 5; mod[n++] = 3; mod[n++] = 1; mod[n++] = 0; mod[n++] = 1;
  /* export section (id=7, size=8): 1 export "step" func 1 */
  mod[n++] = 7; mod[n++] = 8; mod[n++] = 1;
  mod[n++] = 4; mod[n++] = 's'; mod[n++] = 't'; mod[n++] = 'e'; mod[n++] = 'p';
  mod[n++] = 0; mod[n++] = 1;
  /* code section (id=10, size=22): 1 body (20 bytes) */
  mod[n++] = 10; mod[n++] = 22; mod[n++] = 1;
  mod[n++] = 20; mod[n++] = 0; /* 0 locals */
  /* i32.const 0 */
  mod[n++] = 0101; mod[n++] = 0;
  /* i32.const 1234 (SLEB128: 0xD2 0x09 = 0322 011) */
  mod[n++] = 0101; mod[n++] = 0322; mod[n++] = 011;
  /* i32.store align=2 offset=0 */
  mod[n++] = 066; mod[n++] = 2; mod[n++] = 0;
  /* call 0 */
  mod[n++] = 020; mod[n++] = 0;
  /* i32.const 4; i32.load align=2 offset=0 */
  mod[n++] = 0101; mod[n++] = 4;
  mod[n++] = 050; mod[n++] = 2; mod[n++] = 0;
  /* i32.const 42; i32.add; end */
  mod[n++] = 0101; mod[n++] = 42;
  mod[n++] = 0152;
  mod[n++] = 013;

  wm = wr_mnew();
  if (!wm || wr_load(wm, mod, n) != 0) {
    c_eputs("FAIL: wr_load\n");
    return 1;
  }
  wi = wr_inew();
  if (!wi) {
    c_eputs("FAIL: wr_inew\n");
    wr_mdel(wm);
    return 1;
  }
  wr_ayld(wi, test_yld);
  if (wr_init(wi, wm) != 0) {
    c_eputs("FAIL: wr_init\n");
    wr_idel(wi);
    wr_mdel(wm);
    return 1;
  }
  fidx = wr_fexp(wm, "step", WR_KFUNC);
  if (fidx < 0) {
    c_eputs("FAIL: wr_fexp\n");
    wr_ifree(wi);
    wr_idel(wi);
    wr_mdel(wm);
    return 1;
  }
  yld_seen = 0;
  yld_val = 0;
  ret = 0;
  if (wr_call(wi, fidx, &ret) != 0) {
    c_eputs("FAIL: wr_call\n");
    wr_ifree(wi);
    wr_idel(wi);
    wr_mdel(wm);
    return 1;
  }
  wr_ifree(wi);
  wr_idel(wi);
  wr_mdel(wm);

  if (yld_seen != 1 || yld_val != 1234 || ret != 142) {
    c_eputs("FAIL: mismatch\n");
    return 1;
  }
  c_puts("wasm smoke ok (yld=1 val=1234 ret=142)\n");
  return 0;
}
