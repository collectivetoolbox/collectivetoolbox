/* SPDX-License-Identifier: AGPL-3.0-or-later AND Apache-2.0 */
/* SPDX-License-Identifier for parts from wasm-rt: Apache-2.0 */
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

/*
//  Copyright 2026 Abdi Moalim
//
//  Licensed under the Apache License, Version 2.0 (the "License");
//  you may not use this file except in compliance with the License.
//  You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
//  Unless required by applicable law or agreed to in writing, software
//  distributed under the License is distributed on an "AS IS" BASIS,
//  WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//  See the License for the specific language governing permissions and
//  limitations under the License.
*/

#include "wasmrt.h"
#include <stdlib.h>
#include <string.h>
#include <math.h>

/*
 * wr_ext.c -- Extended Wasm bytecode scanners and 0xFC (bulk memory/table,
 * saturating float-to-int conversions) / 0xFE (atomics) opcode handlers.
 * Split out of wr_exec.c so each translation unit stays concise (<2,000 lines).
 */

/* push: push value `v` onto operand stack of execution frame `f`. */
static void push(f, v)
exec_frame* f;
wasm_val v;
{
  f->stack[f->sp++] = v;
}

/* pop: pop and return the top value from operand stack of frame `f`. */
static wasm_val pop(f)
exec_frame* f;
{
  return f->stack[--f->sp];
}

/*
 * wr_skip_imm: advance bytecode reader `r` past the immediate operand(s) of
 * opcode `op`. Returns 0 on success, -1 on truncated or malformed immediate.
 */
int wr_skip_imm(r, op)
reader* r;
uint8_t op;
{
  uint32_t u;
  int32_t i;
  int64_t l;
  float f;
  double d;
  switch (op) {
  case 0x02:
  case 0x03:
  case 0x04:
  case 0x06: {
    int32_t bt;
    return wr_rd_i32_leb(r, &bt) ? -1 : 0;
  }
  case 0x07:
  case 0x08:
  case 0x09:
  case 0x12:
  case 0x18:
    return wr_rd_u32_leb(r, &u) ? -1 : 0;
  case 0x0C:
  case 0x0D:
  case 0x10:
  case 0x20:
  case 0x21:
  case 0x22:
  case 0x23:
  case 0x24:
  case 0x25:
  case 0x26:
    return wr_rd_u32_leb(r, &u) ? -1 : 0;
  case 0x0E: {
    if (wr_rd_u32_leb(r, &u))
      return -1;
    for (uint32_t k = 0; k <= u; k++) {
      uint32_t t;
      if (wr_rd_u32_leb(r, &t))
        return -1;
    }
    return 0;
  }
  case 0x11:
    return (wr_rd_u32_leb(r, &u) || wr_rd_u32_leb(r, &u)) ? -1 : 0;
  case 0x28:
  case 0x29:
  case 0x2A:
  case 0x2B:
  case 0x2C:
  case 0x2D:
  case 0x2E:
  case 0x2F:
  case 0x30:
  case 0x31:
  case 0x32:
  case 0x33:
  case 0x34:
  case 0x35:
  case 0x36:
  case 0x37:
  case 0x38:
  case 0x39:
  case 0x3A:
  case 0x3B:
  case 0x3C:
  case 0x3D:
  case 0x3E:
    return (wr_rd_u32_leb(r, &u) || wr_rd_u32_leb(r, &u)) ? -1 : 0;
  case 0x1C: {
    uint32_t tc;
    if (wr_rd_u32_leb(r, &tc))
      return -1;
    if (r->p + tc > r->end)
      return -1;
    r->p += tc;
    return 0;
  }
  case 0x3F:
  case 0x40: {
    uint8_t b;
    return wr_rd_u8(r, &b);
  }
  case 0xD0: {
    uint8_t ht;
    return wr_rd_u8(r, &ht);
  }
  case 0xD2:
    return wr_rd_u32_leb(r, &u) ? -1 : 0;
  case 0xFD: {
    if (wr_rd_u32_leb(r, &u))
      return -1;
    if (u == 0x0C || u == 0x0D) { /* v128.const, i8x16.shuffle: 16 bytes */
      if (r->p + 16 > r->end)
        return -1;
      r->p += 16;
      return 0;
    }
    if (u <= 0x0B) /* load/store: memarg */
      return (wr_rd_u32_leb(r, &u) || wr_rd_u32_leb(r, &u)) ? -1 : 0;
    if (u >= 0x5A && u <= 0x61) { /* load/store lane: memarg + lane byte */
      uint8_t ln;
      return (wr_rd_u32_leb(r, &u) || wr_rd_u32_leb(r, &u) || wr_rd_u8(r, &ln)) ? -1 : 0;
    }
    if (u == 0x62 || u == 0x63) /* load_zero: memarg */
      return (wr_rd_u32_leb(r, &u) || wr_rd_u32_leb(r, &u)) ? -1 : 0;
    if (u >= 0x15 && u <= 0x22) {
      uint8_t ln;
      return wr_rd_u8(r, &ln);
    }
    return 0; /* no immediates */
  }
  case 0xFE: { /* atomics */
    if (wr_rd_u32_leb(r, &u))
      return -1;
    if (u == 0x03) {
      uint8_t b;
      return wr_rd_u8(r, &b);
    } /* atomic.fence: reserved byte */
    return (wr_rd_u32_leb(r, &u) || wr_rd_u32_leb(r, &u))
               ? -1
               : 0; /* all others: memarg */
  }
  case 0x41:
    return wr_rd_i32_leb(r, &i) ? -1 : 0;
  case 0x42:
    return wr_rd_i64_leb(r, &l) ? -1 : 0;
  case 0x43:
    return wr_rd_f32(r, &f) ? -1 : 0;
  case 0x44:
    return wr_rd_f64(r, &d) ? -1 : 0;
  case 0xFC: {
    if (wr_rd_u32_leb(r, &u))
      return -1;
    if (u == 0x08 || u == 0x0A || u == 0x0C || u == 0x0E)
      return (wr_rd_u32_leb(r, &u) || wr_rd_u32_leb(r, &u)) ? -1 : 0;
    if (u >= 0x09)
      return wr_rd_u32_leb(r, &u) ? -1 : 0;
    return 0;
  }
  default:
    return 0;
  }
}

/*
 * wr_scan_to_end_or_else: scan forward from the inside of a structured block
 * to its matching `else` (0x05) or `end` (0x0B). Sets `*found_else` to 1 if
 * `else` was found, 0 if `end`. Returns 0 on success, -1 on EOF.
 */
int wr_scan_to_end_or_else(r, found_else)
reader* r;
int* found_else;
{
  int depth = 1;
  while (r->p < r->end) {
    uint8_t op;
    if (wr_rd_u8(r, &op))
      return -1;
    if (op == 0x02 || op == 0x03 || op == 0x04 || op == 0x06) {
      depth++;
      int32_t bt;
      if (wr_rd_i32_leb(r, &bt))
        return -1;
    } else if (op == 0x0B) {
      if (--depth == 0) {
        if (found_else)
          *found_else = 0;
        return 0;
      }
    } else if (op == 0x05 && depth == 1) {
      if (found_else)
        *found_else = 1;
      return 0;
    } else {
      if (wr_skip_imm(r, op))
        return -1;
    }
  }
  return -1;
}

/*
 * wr_scan_n_ends: scan forward past `n` unmatched `end` (0x0B) opcodes,
 * respecting nested block/loop/if/try constructs. Returns 0 on success.
 */
int wr_scan_n_ends(r, n)
reader* r;
int n;
{
  int depth = n;
  while (r->p < r->end && depth > 0) {
    uint8_t op;
    if (wr_rd_u8(r, &op))
      return -1;
    if (op == 0x02 || op == 0x03 || op == 0x04 || op == 0x06) {
      depth++;
      int32_t bt;
      if (wr_rd_i32_leb(r, &bt))
        return -1;
    } else if (op == 0x0B) {
      depth--;
    } else {
      if (wr_skip_imm(r, op))
        return -1;
    }
  }
  return depth == 0 ? 0 : -1;
}

/* Scan forward through a try body to find catch/catch_all/delegate/end at depth 1.
   Returns: 0=end, 1=catch (tag in *tag_out), 2=catch_all, 3=delegate, -1=error.
   On return, r->p points to the start of the catch/delegate body or past the end opcode. */
/*
 * wr_scan_to_catch: scan forward through a `try` body for a matching `catch`
 * (0x07), `catch_all` (0x19), `delegate` (0x18), or `end` (0x0B) at depth 1.
 */
int wr_scan_to_catch(r, tag_out)
reader* r;
uint32_t* tag_out;
{
  int depth = 1;
  while (r->p < r->end) {
    uint8_t op;
    if (wr_rd_u8(r, &op))
      return -1;
    if (op == 0x02 || op == 0x03 || op == 0x04 || op == 0x06) {
      depth++;
      int32_t bt;
      if (wr_rd_i32_leb(r, &bt))
        return -1;
    } else if (op == 0x0B) {
      if (--depth == 0)
        return 0;
    } else if (depth == 1 && op == 0x07) {
      uint32_t ti;
      if (wr_rd_u32_leb(r, &ti))
        return -1;
      if (tag_out)
        *tag_out = ti;
      return 1;
    } else if (depth == 1 && op == 0x19) {
      return 2;
    } else if (depth == 1 && op == 0x18) {
      uint32_t d;
      if (wr_rd_u32_leb(r, &d))
        return -1;
      if (tag_out)
        *tag_out = d;
      return 3;
    } else {
      if (wr_skip_imm(r, op))
        return -1;
    }
  }
  return -1;
}

/*
 * wr_block_type_info: decode Wasm block-type immediate `bt` into parameter
 * count `*pc` and result count `*rc` (-64 = empty block, negative = single
 * value type, non-negative = type section index).
 */
void wr_block_type_info(mod, bt, pc, rc)
wasm_module* mod;
int32_t bt;
int* pc;
int* rc;
{
  if (bt < 0) {
    *pc = 0;
    *rc = (bt == -64) ? 0 : 1;
  } else if (bt < mod->type_count) {
    *pc = mod->types[bt].param_count;
    *rc = mod->types[bt].result_count;
  } else {
    *pc = 0;
    *rc = 0;
  }
}


/*
 * wr_exec_fc: execute a 0xFC-prefixed instruction (saturating float-to-int
 * truncation, bulk memory copy/fill/init/drop, and table ops).
 */
wasm_err wr_exec_fc(inst, r, frame_ptr)
wasm_instance* inst;
reader* r;
exec_frame* frame_ptr;
{
  exec_frame* _fp = frame_ptr;
  #define frame (*_fp)
      uint32_t sub;
      if (wr_rd_u32_leb(r, &sub))
        return wasm_err_trap;
      switch (sub) {
      case 0x00: {
        wasm_val a = pop(&frame);
        wasm_val v = {val_i32};
        float f = a.val.f32;
        v.val.i32 = (f != f)               ? 0
                    : (f >= 2147483648.0f) ? INT32_MAX
                    : (f < -2147483648.0f) ? INT32_MIN
                                           : (int32_t)f;
        push(&frame, v);
        break;
      }
      case 0x01: {
        wasm_val a = pop(&frame);
        wasm_val v = {val_i32};
        float f = a.val.f32;
        v.val.i32 = (int32_t)((f != f || f < 0.0f)   ? 0u
                              : (f >= 4294967296.0f) ? UINT32_MAX
                                                     : (uint32_t)f);
        push(&frame, v);
        break;
      }
      case 0x02: {
        wasm_val a = pop(&frame);
        wasm_val v = {val_i32};
        double d = a.val.f64;
        v.val.i32 = (d != d)              ? 0
                    : (d >= 2147483648.0) ? INT32_MAX
                    : (d < -2147483648.0) ? INT32_MIN
                                          : (int32_t)d;
        push(&frame, v);
        break;
      }
      case 0x03: {
        wasm_val a = pop(&frame);
        wasm_val v = {val_i32};
        double d = a.val.f64;
        v.val.i32 = (int32_t)((d != d || d < 0.0)   ? 0u
                              : (d >= 4294967296.0) ? UINT32_MAX
                                                    : (uint32_t)d);
        push(&frame, v);
        break;
      }
      case 0x04: {
        wasm_val a = pop(&frame);
        wasm_val v = {val_i64};
        float f = a.val.f32;
        v.val.i64 = (f != f)                        ? 0
                    : (f >= 9223372036854775808.0f) ? INT64_MAX
                    : (f < -9223372036854775808.0f) ? INT64_MIN
                                                    : (int64_t)f;
        push(&frame, v);
        break;
      }
      case 0x05: {
        wasm_val a = pop(&frame);
        wasm_val v = {val_i64};
        float f = a.val.f32;
        v.val.i64 = (int64_t)((f != f || f < 0.0f)             ? 0u
                              : (f >= 18446744073709551616.0f) ? UINT64_MAX
                                                               : (uint64_t)f);
        push(&frame, v);
        break;
      }
      case 0x06: {
        wasm_val a = pop(&frame);
        wasm_val v = {val_i64};
        double d = a.val.f64;
        v.val.i64 = (d != d)                       ? 0
                    : (d >= 9223372036854775808.0) ? INT64_MAX
                    : (d < -9223372036854775808.0) ? INT64_MIN
                                                   : (int64_t)d;
        push(&frame, v);
        break;
      }
      case 0x07: {
        wasm_val a = pop(&frame);
        wasm_val v = {val_i64};
        double d = a.val.f64;
        v.val.i64 = (int64_t)((d != d || d < 0.0)             ? 0u
                              : (d >= 18446744073709551616.0) ? UINT64_MAX
                                                              : (uint64_t)d);
        push(&frame, v);
        break;
      }
      case 0x08: {
        uint32_t seg_idx, mem_idx;
        if (wr_rd_u32_leb(r, &seg_idx) || wr_rd_u32_leb(r, &mem_idx))
          return wasm_err_trap;
        wasm_val nv = pop(&frame), sv = pop(&frame), dv = pop(&frame);
        uint32_t n = (uint32_t)nv.val.i32, s = (uint32_t)sv.val.i32,
                 d = (uint32_t)dv.val.i32;
        if (seg_idx >= (uint32_t)inst->mod->data_seg_count)
          return wasm_err_trap;
        if (inst->data_seg_dropped[seg_idx])
          return wasm_err_trap;
        data_seg* ds = &inst->mod->data_segs[seg_idx];
        if ((size_t)s + n > ds->size || (size_t)d + n > inst->mem.size)
          return wasm_err_trap;
        memmove(inst->mem.data + d, ds->data + s, n);
        break;
      }
      case 0x09: {
        uint32_t seg_idx;
        if (wr_rd_u32_leb(r, &seg_idx))
          return wasm_err_trap;
        if (seg_idx < (uint32_t)inst->mod->data_seg_count)
          inst->data_seg_dropped[seg_idx] = 1;
        break;
      }
      case 0x0A: {
        uint32_t dst_mem, src_mem;
        if (wr_rd_u32_leb(r, &dst_mem) || wr_rd_u32_leb(r, &src_mem))
          return wasm_err_trap;
        wasm_val nv = pop(&frame), sv = pop(&frame), dv = pop(&frame);
        uint32_t n = (uint32_t)nv.val.i32, s = (uint32_t)sv.val.i32,
                 d = (uint32_t)dv.val.i32;
        if ((size_t)s + n > inst->mem.size || (size_t)d + n > inst->mem.size)
          return wasm_err_trap;
        memmove(inst->mem.data + d, inst->mem.data + s, n);
        break;
      }
      case 0x0B: {
        uint32_t mem_idx;
        if (wr_rd_u32_leb(r, &mem_idx))
          return wasm_err_trap;
        wasm_val nv = pop(&frame), valv = pop(&frame), dv = pop(&frame);
        uint32_t n = (uint32_t)nv.val.i32, d = (uint32_t)dv.val.i32;
        uint8_t val = (uint8_t)valv.val.i32;
        if ((size_t)d + n > inst->mem.size)
          return wasm_err_trap;
        memset(inst->mem.data + d, val, n);
        break;
      }
      case 0x0C: {
        uint32_t ei, ti;
        if (wr_rd_u32_leb(r, &ei) || wr_rd_u32_leb(r, &ti))
          return wasm_err_trap;
        wasm_val nv = pop(&frame), sv = pop(&frame), dv = pop(&frame);
        uint32_t n = (uint32_t)nv.val.i32, s = (uint32_t)sv.val.i32,
                 d = (uint32_t)dv.val.i32;
        if (ei >= (uint32_t)inst->mod->elem_seg_count)
          return wasm_err_trap;
        if (inst->elem_seg_dropped[ei])
          return wasm_err_trap;
        elem_seg* es = &inst->mod->elem_segs[ei];
        if (s + n > es->count || d + n > (uint32_t)inst->table_size)
          return wasm_err_trap;
        reader er = {es->payload, inst->mod->bytes + inst->mod->bytes_len};
        uint32_t cnt;
        if (wr_rd_u32_leb(&er, &cnt))
          return wasm_err_trap;
        for (uint32_t k = 0; k < s + n; k++) {
          int32_t fidx = -1;
          if (es->use_exprs) {
            uint8_t op;
            if (wr_rd_u8(&er, &op))
              return wasm_err_trap;
            if (op == 0xD2) {
              uint32_t fi;
              if (wr_rd_u32_leb(&er, &fi))
                return wasm_err_trap;
              fidx = (int32_t)fi;
            } else if (op == 0xD0) {
              uint8_t ht;
              if (wr_rd_u8(&er, &ht))
                return wasm_err_trap;
            }
            uint8_t end;
            if (wr_rd_u8(&er, &end))
              return wasm_err_trap;
          } else {
            uint32_t fi;
            if (wr_rd_u32_leb(&er, &fi))
              return wasm_err_trap;
            fidx = (int32_t)fi;
          }
          if (k >= s)
            inst->table[d + k - s] = fidx;
        }
        break;
      }
      case 0x0D: {
        uint32_t ei;
        if (wr_rd_u32_leb(r, &ei))
          return wasm_err_trap;
        if (ei < (uint32_t)inst->mod->elem_seg_count)
          inst->elem_seg_dropped[ei] = 1;
        break;
      }
      case 0x0E: {
        uint32_t dt, st;
        if (wr_rd_u32_leb(r, &dt) || wr_rd_u32_leb(r, &st))
          return wasm_err_trap;
        wasm_val nv = pop(&frame), sv = pop(&frame), dv = pop(&frame);
        uint32_t n = (uint32_t)nv.val.i32, s = (uint32_t)sv.val.i32,
                 d = (uint32_t)dv.val.i32;
        if (s + n > (uint32_t)inst->table_size ||
            d + n > (uint32_t)inst->table_size)
          return wasm_err_trap;
        memmove(inst->table + d, inst->table + s, n * sizeof(int32_t));
        break;
      }
      case 0x0F: {
        uint32_t ti;
        if (wr_rd_u32_leb(r, &ti))
          return wasm_err_trap;
        wasm_val nv = pop(&frame), initv = pop(&frame);
        int32_t delta = nv.val.i32;
        int32_t old_sz = inst->table_size, new_sz = old_sz + delta;
        wasm_val v = {val_i32};
        if (delta >= 0 && new_sz <= WASM_MAX_TABLE) {
          for (int j = old_sz; j < new_sz; j++)
            inst->table[j] = initv.val.i32;
          inst->table_size = new_sz;
          v.val.i32 = old_sz;
        } else {
          v.val.i32 = -1;
        }
        push(&frame, v);
        break;
      }
      case 0x10: {
        uint32_t ti;
        if (wr_rd_u32_leb(r, &ti))
          return wasm_err_trap;
        wasm_val v = {val_i32};
        v.val.i32 = inst->table_size;
        push(&frame, v);
        break;
      }
      case 0x11: {
        uint32_t ti;
        if (wr_rd_u32_leb(r, &ti))
          return wasm_err_trap;
        wasm_val nv = pop(&frame), fv = pop(&frame), dv = pop(&frame);
        uint32_t n = (uint32_t)nv.val.i32, d = (uint32_t)dv.val.i32;
        if (d + n > (uint32_t)inst->table_size)
          return wasm_err_trap;
        for (uint32_t k = 0; k < n; k++)
          inst->table[d + k] = fv.val.i32;
        break;
      }
      default:
        return wasm_err_invalid;
      }

  #undef frame
  return wasm_ok;
}

/*
 * wr_exec_fe: execute a 0xFE-prefixed atomic instruction (implemented as
 * single-threaded non-atomic equivalents).
 */
wasm_err wr_exec_fe(inst, r, frame_ptr)
wasm_instance* inst;
reader* r;
exec_frame* frame_ptr;
{
  exec_frame* _fp = frame_ptr;
  #define frame (*_fp)
  do {
      uint32_t sub;
      if (wr_rd_u32_leb(r, &sub))
        return wasm_err_trap;
      /* atomic.fence: no-op, reserved byte */
      if (sub == 3) {
        uint8_t _b;
        if (wr_rd_u8(r, &_b))
          return wasm_err_trap;
        break;
      }
      /* all other atomics have memarg */
      uint32_t align, offs;
      if (wr_rd_u32_leb(r, &align) || wr_rd_u32_leb(r, &offs))
        return wasm_err_trap;
      /* memory.atomic.notify [addr i32, count i32] -> [notified i32] */
      if (sub == 0) {
        pop(&frame);
        pop(&frame);
        wasm_val v = {val_i32};
        v.val.i32 = 0;
        push(&frame, v);
        break;
      }
      /* memory.atomic.wait32 [addr i32, expected i32, timeout i64] -> [i32] */
      if (sub == 1) {
        wasm_val to = pop(&frame), ex = pop(&frame), av = pop(&frame);
        uint32_t addr = (uint32_t)av.val.i32 + offs;
        if ((size_t)addr + 4 > inst->mem.size)
          return wasm_err_trap;
        int32_t cur;
        memcpy(&cur, inst->mem.data + addr, 4);
        (void)to;
        wasm_val v = {val_i32};
        v.val.i32 = (cur != ex.val.i32) ? 1 : 2;
        push(&frame, v);
        break;
      }
      /* memory.atomic.wait64 [addr i32, expected i64, timeout i64] -> [i32] */
      if (sub == 2) {
        wasm_val to = pop(&frame), ex = pop(&frame), av = pop(&frame);
        uint32_t addr = (uint32_t)av.val.i32 + offs;
        if ((size_t)addr + 8 > inst->mem.size)
          return wasm_err_trap;
        int64_t cur;
        memcpy(&cur, inst->mem.data + addr, 8);
        (void)to;
        wasm_val v = {val_i32};
        v.val.i32 = (cur != ex.val.i64) ? 1 : 2;
        push(&frame, v);
        break;
      }
      /* atomic loads 0x10-0x16 */
      if (sub >= 0x10 && sub <= 0x16) {
        uint32_t addr = (uint32_t)pop(&frame).val.i32 + offs;
        wasm_val v = {0};
        switch (sub) {
        case 0x10:
          if ((size_t)addr + 4 > inst->mem.size)
            return wasm_err_trap;
          v.type = val_i32;
          memcpy(&v.val.i32, inst->mem.data + addr, 4);
          break;
        case 0x11:
          if ((size_t)addr + 8 > inst->mem.size)
            return wasm_err_trap;
          v.type = val_i64;
          memcpy(&v.val.i64, inst->mem.data + addr, 8);
          break;
        case 0x12:
          if ((size_t)addr + 1 > inst->mem.size)
            return wasm_err_trap;
          v.type = val_i32;
          v.val.i32 = (uint32_t)inst->mem.data[addr];
          break;
        case 0x13:
          if ((size_t)addr + 2 > inst->mem.size)
            return wasm_err_trap;
          {
            uint16_t x;
            memcpy(&x, inst->mem.data + addr, 2);
            v.type = val_i32;
            v.val.i32 = (uint32_t)x;
          }
          break;
        case 0x14:
          if ((size_t)addr + 1 > inst->mem.size)
            return wasm_err_trap;
          v.type = val_i64;
          v.val.i64 = (uint64_t)inst->mem.data[addr];
          break;
        case 0x15:
          if ((size_t)addr + 2 > inst->mem.size)
            return wasm_err_trap;
          {
            uint16_t x;
            memcpy(&x, inst->mem.data + addr, 2);
            v.type = val_i64;
            v.val.i64 = (uint64_t)x;
          }
          break;
        case 0x16:
          if ((size_t)addr + 4 > inst->mem.size)
            return wasm_err_trap;
          {
            uint32_t x;
            memcpy(&x, inst->mem.data + addr, 4);
            v.type = val_i64;
            v.val.i64 = (uint64_t)x;
          }
          break;
        }
        push(&frame, v);
        break;
      }
      /* atomic stores 0x17-0x1D */
      if (sub >= 0x17 && sub <= 0x1D) {
        wasm_val vv = pop(&frame), av = pop(&frame);
        uint32_t addr = (uint32_t)av.val.i32 + offs;
        switch (sub) {
        case 0x17:
          if ((size_t)addr + 4 > inst->mem.size)
            return wasm_err_trap;
          memcpy(inst->mem.data + addr, &vv.val.i32, 4);
          break;
        case 0x18:
          if ((size_t)addr + 8 > inst->mem.size)
            return wasm_err_trap;
          memcpy(inst->mem.data + addr, &vv.val.i64, 8);
          break;
        case 0x19:
          if ((size_t)addr + 1 > inst->mem.size)
            return wasm_err_trap;
          {
            uint8_t x = (uint8_t)vv.val.i32;
            inst->mem.data[addr] = x;
          }
          break;
        case 0x1A:
          if ((size_t)addr + 2 > inst->mem.size)
            return wasm_err_trap;
          {
            uint16_t x = (uint16_t)vv.val.i32;
            memcpy(inst->mem.data + addr, &x, 2);
          }
          break;
        case 0x1B:
          if ((size_t)addr + 1 > inst->mem.size)
            return wasm_err_trap;
          {
            uint8_t x = (uint8_t)vv.val.i64;
            inst->mem.data[addr] = x;
          }
          break;
        case 0x1C:
          if ((size_t)addr + 2 > inst->mem.size)
            return wasm_err_trap;
          {
            uint16_t x = (uint16_t)vv.val.i64;
            memcpy(inst->mem.data + addr, &x, 2);
          }
          break;
        case 0x1D:
          if ((size_t)addr + 4 > inst->mem.size)
            return wasm_err_trap;
          {
            uint32_t x = (uint32_t)vv.val.i64;
            memcpy(inst->mem.data + addr, &x, 4);
          }
          break;
        }
        break;
      }
      /* RMW ops 0x1E-0x4E
           Sub-opcodes cycle through 7 widths per operation:
           [i32/4, i64/8, i32<-u8/1, i32<-u16/2, i64<-u8/1, i64<-u16/2, i64<-u32/4]
           Operations: add(0) sub(1) and(2) or(3) xor(4) xchg(5) cmpxchg(6) */
      if (sub >= 0x1E && sub <= 0x4E) {
        int w = (int)(sub - 0x1E) % 7;  /* width index */
        int op = (int)(sub - 0x1E) / 7; /* operation */
        int i64result = (w == 1 || w == 4 || w == 5 || w == 6);
        /* cmpxchg pops replacement first (top of stack), then expected, then addr */
        wasm_val rv = {0};
        if (op == 6)
          rv = pop(&frame);
        wasm_val vv = pop(&frame), av = pop(&frame);
        uint32_t addr = (uint32_t)av.val.i32 + offs;
        /* byte width and bounds check */
        static const int nbytes_tbl[7] = {4, 8, 1, 2, 1, 2, 4};
        int nb = nbytes_tbl[w];
        if ((size_t)addr + nb > inst->mem.size)
          return wasm_err_trap;
        /* read old */
        uint64_t old = 0;
        switch (nb) {
        case 1:
          old = (uint64_t)inst->mem.data[addr];
          break;
        case 2: {
          uint16_t x;
          memcpy(&x, inst->mem.data + addr, 2);
          old = (uint64_t)x;
        } break;
        case 4: {
          uint32_t x;
          memcpy(&x, inst->mem.data + addr, 4);
          old = (uint64_t)x;
        } break;
        case 8: {
          uint64_t x;
          memcpy(&x, inst->mem.data + addr, 8);
          old = x;
        } break;
        }
        uint64_t mask =
            (nb == 8) ? ~(uint64_t)0 : (((uint64_t)1 << (nb * 8)) - 1);
        uint64_t val = i64result ? ((uint64_t)vv.val.i64 & mask)
                                 : ((uint64_t)(uint32_t)vv.val.i32 & mask);
        uint64_t newval;
        switch (op) {
        case 0:
          newval = (old + val) & mask;
          break;
        case 1:
          newval = (old - val) & mask;
          break;
        case 2:
          newval = (old & val) & mask;
          break;
        case 3:
          newval = (old | val) & mask;
          break;
        case 4:
          newval = (old ^ val) & mask;
          break;
        case 5:
          newval = val;
          break;
        default: { /* cmpxchg */
          uint64_t repl = i64result ? ((uint64_t)rv.val.i64 & mask)
                                    : ((uint64_t)(uint32_t)rv.val.i32 & mask);
          newval = (old == val) ? repl : old;
        } break;
        }
        /* write new */
        switch (nb) {
        case 1:
          inst->mem.data[addr] = (uint8_t)newval;
          break;
        case 2: {
          uint16_t x = (uint16_t)newval;
          memcpy(inst->mem.data + addr, &x, 2);
        } break;
        case 4: {
          uint32_t x = (uint32_t)newval;
          memcpy(inst->mem.data + addr, &x, 4);
        } break;
        case 8: {
          uint64_t x = newval;
          memcpy(inst->mem.data + addr, &x, 8);
        } break;
        }
        wasm_val res = {0};
        if (i64result) {
          res.type = val_i64;
          res.val.i64 = (int64_t)old;
        } else {
          res.type = val_i32;
          res.val.i32 = (int32_t)(uint32_t)old;
        }
        push(&frame, res);
        break;
      }
      return wasm_err_invalid;

  } while (0);
  #undef frame
  return wasm_ok;
}
