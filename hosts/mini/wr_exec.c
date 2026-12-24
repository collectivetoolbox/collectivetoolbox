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
#ifdef _WIN32
#include <io.h>
#define WR_CLOSE(f) _close(f)
#else
#include <unistd.h>
#define WR_CLOSE(f) close(f)
#endif

typedef union {
  uint8_t u8[16];
  int8_t i8[16];
  uint16_t u16[8];
  int16_t i16[8];
  uint32_t u32[4];
  int32_t i32[4];
  uint64_t u64[2];
  int64_t i64[2];
  float f32[4];
  double f64[2];
} v128;

#define V128_POP(n)                                                            \
  v128 n;                                                                      \
  memcpy(&n, pop(&frame).val.v128, 16)
#define V128_PUSH(r)                                                           \
  do {                                                                         \
    wasm_val _v = {val_v128};                                                  \
    memcpy(_v.val.v128, &(r), 16);                                             \
    push(&frame, _v);                                                          \
  } while (0)
#define SATS8(x) ((x) > 127 ? 127 : ((x) < -128 ? -128 : (int8_t)(x)))
#define SATU8(x) ((x) > 255 ? 255 : ((x) < 0 ? 0 : (uint8_t)(x)))
#define SATS16(x) ((x) > 32767 ? 32767 : ((x) < -32768 ? -32768 : (int16_t)(x)))
#define SATU16(x) ((x) > 65535 ? 65535 : ((x) < 0 ? 0 : (uint16_t)(x)))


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

/* peek: return the top value on operand stack of frame `f` without popping. */
static wasm_val peek(f)
exec_frame* f;
{
  return f->stack[f->sp - 1];
}

typedef struct {
  uint8_t label_type;
  int sp;
  int arity; /* values to carry on br (param_count for loop, result_count for block/if) */
  int end_arity; /* values produced at end (result_count for all) */
  const uint8_t* cont;
} block_entry;

#define MAX_BLOCKS 256

static wasm_err exec_func();

/*
 * exec_code_inner: main bytecode interpreter loop for function `fn` (type `ft`)
 * executing on `inst` with pre-allocated stack/local frame `frame_ptr`.
 */
static wasm_err exec_code_inner(inst, fn, ft, args, argc, results, resultc, frame_ptr)
wasm_instance* inst;
func_def* fn;
func_type* ft;
wasm_val* args;
int argc;
wasm_val* results;
int resultc;
exec_frame* frame_ptr;
{
  exec_frame* _fp = frame_ptr;
  #define frame (*_fp)
  frame.sp = 0;
  frame.local_count = fn->local_count;
  memset(frame.locals, 0, (size_t)fn->local_count * sizeof(wasm_val));
  for (int i = 0; i < argc && i < fn->local_count; i++)
    frame.locals[i] = args[i];

  reader r = {fn->code, fn->code + fn->code_len};
  block_entry blocks[MAX_BLOCKS];
  int block_depth = 0;
  blocks[0] = (block_entry){0x02, 0, ft->result_count, ft->result_count, NULL};

  while (r.p < r.end) {
    uint8_t op;
    if (wr_rd_u8(&r, &op))
      return wasm_err_trap;

    switch (op) {
    case 0x00:
      return wasm_err_trap;
    case 0x01:
      break;

    case 0x02: {
      int32_t bt;
      if (wr_rd_i32_leb(&r, &bt))
        return wasm_err_trap;
      int pc = 0, rc = 0;
      wr_block_type_info(inst->mod, bt, &pc, &rc);
      if (block_depth + 1 >= MAX_BLOCKS)
        return wasm_err_trap;
      blocks[++block_depth] = (block_entry){0x02, frame.sp - pc, rc, rc, NULL};
      break;
    }
    case 0x03: {
      int32_t bt;
      if (wr_rd_i32_leb(&r, &bt))
        return wasm_err_trap;
      int pc = 0, rc = 0;
      wr_block_type_info(inst->mod, bt, &pc, &rc);
      if (block_depth + 1 >= MAX_BLOCKS)
        return wasm_err_trap;
      blocks[++block_depth] = (block_entry){0x03, frame.sp - pc, pc, rc, r.p};
      break;
    }
    case 0x04: {
      int32_t bt;
      if (wr_rd_i32_leb(&r, &bt))
        return wasm_err_trap;
      int pc = 0, rc = 0;
      wr_block_type_info(inst->mod, bt, &pc, &rc);
      wasm_val cond = pop(&frame);
      if (cond.val.i32) {
        if (block_depth + 1 >= MAX_BLOCKS)
          return wasm_err_trap;
        blocks[++block_depth] =
            (block_entry){0x04, frame.sp - pc, rc, rc, NULL};
      } else {
        int found_else = 0;
        if (wr_scan_to_end_or_else(&r, &found_else))
          return wasm_err_trap;
        if (found_else) {
          if (block_depth + 1 >= MAX_BLOCKS)
            return wasm_err_trap;
          blocks[++block_depth] =
              (block_entry){0x04, frame.sp - pc, rc, rc, NULL};
        }
      }
      break;
    }

    case 0x05: {
      int ea = block_depth > 0 ? blocks[block_depth].end_arity : 0;
      wasm_val mv[8];
      for (int i = ea - 1; i >= 0; i--)
        mv[i] = pop(&frame);
      if (wr_scan_to_end_or_else(&r, NULL))
        return wasm_err_trap;
      if (block_depth > 0) {
        frame.sp = blocks[block_depth].sp;
        block_depth--;
      }
      for (int i = 0; i < ea; i++)
        push(&frame, mv[i]);
      break;
    }

    case 0x0B: {
      if (block_depth == 0)
        goto done;
      int ea = blocks[block_depth].end_arity;
      wasm_val mv[8];
      for (int i = ea - 1; i >= 0; i--)
        mv[i] = pop(&frame);
      frame.sp = blocks[block_depth].sp;
      block_depth--;
      for (int i = 0; i < ea; i++)
        push(&frame, mv[i]);
      break;
    }

    case 0x0C:
    case 0x0D: {
      uint32_t depth;
      if (wr_rd_u32_leb(&r, &depth))
        return wasm_err_trap;
      if (op == 0x0D) {
        wasm_val cond = pop(&frame);
        if (!cond.val.i32)
          break;
      }
      int target_idx = block_depth - (int)depth;
      if (target_idx < 0)
        goto done;
      int ar = blocks[target_idx].arity;
      wasm_val mv[8];
      for (int i = ar - 1; i >= 0; i--)
        mv[i] = pop(&frame);
      if (blocks[target_idx].label_type == 0x03) {
        frame.sp = blocks[target_idx].sp;
        for (int i = 0; i < ar; i++)
          push(&frame, mv[i]);
        r.p = blocks[target_idx].cont;
        block_depth = target_idx;
      } else {
        if (target_idx == 0) {
          frame.sp = 0;
          for (int i = 0; i < ar; i++)
            push(&frame, mv[i]);
          goto done;
        }
        if (wr_scan_n_ends(&r, (int)depth + 1))
          return wasm_err_trap;
        frame.sp = blocks[target_idx].sp;
        block_depth = target_idx - 1;
        for (int i = 0; i < ar; i++)
          push(&frame, mv[i]);
      }
      break;
    }

    case 0x0E: {
      uint32_t n;
      if (wr_rd_u32_leb(&r, &n))
        return wasm_err_trap;
      wasm_val idx_v = pop(&frame);
      uint32_t idx = (uint32_t)idx_v.val.i32;
      uint32_t chosen;
      if (idx < n) {
        chosen = 0;
        for (uint32_t k = 0; k <= n; k++) {
          uint32_t t;
          if (wr_rd_u32_leb(&r, &t))
            return wasm_err_trap;
          if (k == idx)
            chosen = t;
        }
      } else {
        for (uint32_t k = 0; k < n; k++) {
          uint32_t t;
          wr_rd_u32_leb(&r, &t);
        }
        if (wr_rd_u32_leb(&r, &chosen))
          return wasm_err_trap;
      }
      int target_idx = block_depth - (int)chosen;
      if (target_idx < 0)
        goto done;
      int ar = blocks[target_idx].arity;
      wasm_val mv[8];
      for (int i = ar - 1; i >= 0; i--)
        mv[i] = pop(&frame);
      if (blocks[target_idx].label_type == 0x03) {
        frame.sp = blocks[target_idx].sp;
        for (int i = 0; i < ar; i++)
          push(&frame, mv[i]);
        r.p = blocks[target_idx].cont;
        block_depth = target_idx;
      } else {
        if (target_idx == 0) {
          frame.sp = 0;
          for (int i = 0; i < ar; i++)
            push(&frame, mv[i]);
          goto done;
        }
        if (wr_scan_n_ends(&r, (int)chosen + 1))
          return wasm_err_trap;
        frame.sp = blocks[target_idx].sp;
        block_depth = target_idx - 1;
        for (int i = 0; i < ar; i++)
          push(&frame, mv[i]);
      }
      break;
    }

    case 0x0F:
      goto done;

    case 0x10: {
      uint32_t fidx;
      if (wr_rd_u32_leb(&r, &fidx))
        return wasm_err_trap;
      func_type* callee_type =
          &inst->mod->types[inst->mod->funcs[fidx].type_idx];
      int ac = callee_type->param_count;
      wasm_val call_args[256];
      for (int i = ac - 1; i >= 0; i--)
        call_args[i] = pop(&frame);
      wasm_val call_results[8];
      int rc = callee_type->result_count;
      wasm_err err =
          exec_func(inst, (int)fidx, call_args, ac, call_results, rc);
      if (err == wasm_err_thrown)
        goto do_throw;
      if (err)
        return err;
      for (int i = 0; i < rc; i++)
        push(&frame, call_results[i]);
      break;
    }

    case 0x11: {
      uint32_t type_idx, table_idx;
      if (wr_rd_u32_leb(&r, &type_idx) || wr_rd_u32_leb(&r, &table_idx))
        return wasm_err_trap;
      wasm_val idx_v = pop(&frame);
      uint32_t idx = (uint32_t)idx_v.val.i32;
      if (idx >= (uint32_t)inst->table_size)
        return wasm_err_trap;
      int32_t fidx = inst->table[idx];
      if (fidx < 0 || fidx >= inst->mod->func_count)
        return wasm_err_trap;
      func_type* callee_type =
          &inst->mod->types[inst->mod->funcs[fidx].type_idx];
      func_type* expected = &inst->mod->types[type_idx];
      if (callee_type->param_count != expected->param_count ||
          callee_type->result_count != expected->result_count)
        return wasm_err_trap;
      int ac = callee_type->param_count;
      wasm_val call_args[256];
      for (int i = ac - 1; i >= 0; i--)
        call_args[i] = pop(&frame);
      wasm_val call_results[8];
      int rc = callee_type->result_count;
      wasm_err err = exec_func(inst, fidx, call_args, ac, call_results, rc);
      if (err == wasm_err_thrown)
        goto do_throw;
      if (err)
        return err;
      for (int i = 0; i < rc; i++)
        push(&frame, call_results[i]);
      break;
    }

    case 0x12: {
      uint32_t fidx;
      if (wr_rd_u32_leb(&r, &fidx))
        return wasm_err_trap;
      func_type* ct = &inst->mod->types[inst->mod->funcs[fidx].type_idx];
      int ac = ct->param_count;
      wasm_val call_args[256];
      for (int i = ac - 1; i >= 0; i--)
        call_args[i] = pop(&frame);
      return exec_func(inst, (int)fidx, call_args, ac, results, resultc);
    }
    case 0x13: {
      uint32_t type_idx, table_idx;
      if (wr_rd_u32_leb(&r, &type_idx) || wr_rd_u32_leb(&r, &table_idx))
        return wasm_err_trap;
      wasm_val idx_v = pop(&frame);
      uint32_t idx = (uint32_t)idx_v.val.i32;
      if (idx >= (uint32_t)inst->table_size)
        return wasm_err_trap;
      int32_t fidx = inst->table[idx];
      if (fidx < 0 || fidx >= inst->mod->func_count)
        return wasm_err_trap;
      func_type* ct = &inst->mod->types[inst->mod->funcs[fidx].type_idx];
      func_type* ex = &inst->mod->types[type_idx];
      if (ct->param_count != ex->param_count ||
          ct->result_count != ex->result_count)
        return wasm_err_trap;
      int ac = ct->param_count;
      wasm_val call_args[256];
      for (int i = ac - 1; i >= 0; i--)
        call_args[i] = pop(&frame);
      return exec_func(inst, fidx, call_args, ac, results, resultc);
    }

    case 0x1A:
      pop(&frame);
      break;
    case 0x1B: {
      wasm_val cond = pop(&frame), val2 = pop(&frame), val1 = pop(&frame);
      push(&frame, cond.val.i32 ? val1 : val2);
      break;
    }
    case 0x1C: {
      uint32_t tc;
      if (wr_rd_u32_leb(&r, &tc))
        return wasm_err_trap;
      while (tc--) {
        uint8_t t;
        if (wr_rd_u8(&r, &t))
          return wasm_err_trap;
      }
      wasm_val cond = pop(&frame), val2 = pop(&frame), val1 = pop(&frame);
      push(&frame, cond.val.i32 ? val1 : val2);
      break;
    }

    case 0x20: {
      uint32_t li;
      if (wr_rd_u32_leb(&r, &li))
        return wasm_err_trap;
      push(&frame, frame.locals[li]);
      break;
    }
    case 0x21: {
      uint32_t li;
      if (wr_rd_u32_leb(&r, &li))
        return wasm_err_trap;
      frame.locals[li] = pop(&frame);
      break;
    }
    case 0x22: {
      uint32_t li;
      if (wr_rd_u32_leb(&r, &li))
        return wasm_err_trap;
      frame.locals[li] = peek(&frame);
      break;
    }
    case 0x23: {
      uint32_t gi;
      if (wr_rd_u32_leb(&r, &gi))
        return wasm_err_trap;
      wasm_val v = {inst->globals[gi].type, inst->globals[gi].val};
      push(&frame, v);
      break;
    }
    case 0x24: {
      uint32_t gi;
      if (wr_rd_u32_leb(&r, &gi))
        return wasm_err_trap;
      inst->globals[gi].val = pop(&frame).val;
      break;
    }
    case 0x25: {
      uint32_t ti;
      if (wr_rd_u32_leb(&r, &ti))
        return wasm_err_trap;
      wasm_val idx_v = pop(&frame);
      uint32_t idx = (uint32_t)idx_v.val.i32;
      if (idx >= (uint32_t)inst->table_size)
        return wasm_err_trap;
      wasm_val v = {val_i32};
      v.val.i32 = inst->table[idx];
      push(&frame, v);
      break;
    }
    case 0x26: {
      uint32_t ti;
      if (wr_rd_u32_leb(&r, &ti))
        return wasm_err_trap;
      wasm_val ref_v = pop(&frame);
      wasm_val idx_v = pop(&frame);
      uint32_t idx = (uint32_t)idx_v.val.i32;
      if (idx >= (uint32_t)inst->table_size)
        return wasm_err_trap;
      inst->table[idx] = ref_v.val.i32;
      break;
    }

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
    case 0x35: {
      uint32_t align, offset;
      if (wr_rd_u32_leb(&r, &align) || wr_rd_u32_leb(&r, &offset))
        return wasm_err_trap;
      wasm_val addr_v = pop(&frame);
      uint64_t eff_addr = (uint64_t)(uint32_t)addr_v.val.i32 + (uint64_t)offset;
      size_t width = (op == 0x29 || op == 0x2B) ? 8 :
                     (op == 0x28 || op == 0x2A || op == 0x34 || op == 0x35) ? 4 :
                     (op == 0x2E || op == 0x2F || op == 0x32 || op == 0x33) ? 2 : 1;
      if (eff_addr + width > inst->mem.size)
        return wasm_err_trap;
      uint32_t addr = (uint32_t)eff_addr;
      wasm_val v = {0};
      switch (op) {
      case 0x28:
        v.type = val_i32;
        memcpy(&v.val.i32, inst->mem.data + addr, 4);
        break;
      case 0x29:
        v.type = val_i64;
        memcpy(&v.val.i64, inst->mem.data + addr, 8);
        break;
      case 0x2A:
        v.type = val_f32;
        memcpy(&v.val.f32, inst->mem.data + addr, 4);
        break;
      case 0x2B:
        v.type = val_f64;
        memcpy(&v.val.f64, inst->mem.data + addr, 8);
        break;
      case 0x2C: {
        int8_t x;
        memcpy(&x, inst->mem.data + addr, 1);
        v.type = val_i32;
        v.val.i32 = x;
        break;
      }
      case 0x2D: {
        uint8_t x;
        memcpy(&x, inst->mem.data + addr, 1);
        v.type = val_i32;
        v.val.i32 = x;
        break;
      }
      case 0x2E: {
        int16_t x;
        memcpy(&x, inst->mem.data + addr, 2);
        v.type = val_i32;
        v.val.i32 = x;
        break;
      }
      case 0x2F: {
        uint16_t x;
        memcpy(&x, inst->mem.data + addr, 2);
        v.type = val_i32;
        v.val.i32 = x;
        break;
      }
      case 0x30: {
        int8_t x;
        memcpy(&x, inst->mem.data + addr, 1);
        v.type = val_i64;
        v.val.i64 = x;
        break;
      }
      case 0x31: {
        uint8_t x;
        memcpy(&x, inst->mem.data + addr, 1);
        v.type = val_i64;
        v.val.i64 = x;
        break;
      }
      case 0x32: {
        int16_t x;
        memcpy(&x, inst->mem.data + addr, 2);
        v.type = val_i64;
        v.val.i64 = x;
        break;
      }
      case 0x33: {
        uint16_t x;
        memcpy(&x, inst->mem.data + addr, 2);
        v.type = val_i64;
        v.val.i64 = x;
        break;
      }
      case 0x34: {
        int32_t x;
        memcpy(&x, inst->mem.data + addr, 4);
        v.type = val_i64;
        v.val.i64 = x;
        break;
      }
      case 0x35: {
        uint32_t x;
        memcpy(&x, inst->mem.data + addr, 4);
        v.type = val_i64;
        v.val.i64 = x;
        break;
      }
      }
      push(&frame, v);
      break;
    }

    case 0x36:
    case 0x37:
    case 0x38:
    case 0x39:
    case 0x3A:
    case 0x3B:
    case 0x3C:
    case 0x3D:
    case 0x3E: {
      uint32_t align, offset;
      if (wr_rd_u32_leb(&r, &align) || wr_rd_u32_leb(&r, &offset))
        return wasm_err_trap;
      wasm_val val_v = pop(&frame);
      wasm_val addr_v = pop(&frame);
      uint64_t eff_addr = (uint64_t)(uint32_t)addr_v.val.i32 + (uint64_t)offset;
      size_t width = (op == 0x37 || op == 0x39) ? 8 :
                     (op == 0x36 || op == 0x38 || op == 0x3E) ? 4 :
                     (op == 0x3B || op == 0x3D) ? 2 : 1;
      if (eff_addr + width > inst->mem.size)
        return wasm_err_trap;
      uint32_t addr = (uint32_t)eff_addr;
      switch (op) {
      case 0x36:
        memcpy(inst->mem.data + addr, &val_v.val.i32, 4);
        break;
      case 0x37:
        memcpy(inst->mem.data + addr, &val_v.val.i64, 8);
        break;
      case 0x38:
        memcpy(inst->mem.data + addr, &val_v.val.f32, 4);
        break;
      case 0x39:
        memcpy(inst->mem.data + addr, &val_v.val.f64, 8);
        break;
      case 0x3A: {
        uint8_t x = (uint8_t)val_v.val.i32;
        memcpy(inst->mem.data + addr, &x, 1);
        break;
      }
      case 0x3B: {
        uint16_t x = (uint16_t)val_v.val.i32;
        memcpy(inst->mem.data + addr, &x, 2);
        break;
      }
      case 0x3C: {
        uint8_t x = (uint8_t)val_v.val.i64;
        memcpy(inst->mem.data + addr, &x, 1);
        break;
      }
      case 0x3D: {
        uint16_t x = (uint16_t)val_v.val.i64;
        memcpy(inst->mem.data + addr, &x, 2);
        break;
      }
      case 0x3E: {
        uint32_t x = (uint32_t)val_v.val.i64;
        memcpy(inst->mem.data + addr, &x, 4);
        break;
      }
      }
      break;
    }

    case 0x3F: {
      uint8_t x;
      wr_rd_u8(&r, &x);
      wasm_val v = {val_i32};
      v.val.i32 = (int32_t)(inst->mem.size / WASM_PAGE_SIZE);
      push(&frame, v);
      break;
    }
    case 0x40: {
      uint8_t x;
      wr_rd_u8(&r, &x);
      wasm_val pages_v = pop(&frame);
      size_t new_size =
          inst->mem.size + (size_t)pages_v.val.i32 * WASM_PAGE_SIZE;
      wasm_val v = {val_i32};
      if (new_size <= WASM_MAX_MEMORY) {
        inst->mem.data = (uint8_t*)realloc(inst->mem.data, new_size);
        memset(inst->mem.data + inst->mem.size, 0, new_size - inst->mem.size);
        v.val.i32 = (int32_t)(inst->mem.size / WASM_PAGE_SIZE);
        inst->mem.size = new_size;
      } else {
        v.val.i32 = -1;
      }
      push(&frame, v);
      break;
    }

    case 0x41: {
      int32_t v;
      if (wr_rd_i32_leb(&r, &v))
        return wasm_err_trap;
      wasm_val w = {val_i32};
      w.val.i32 = v;
      push(&frame, w);
      break;
    }
    case 0x42: {
      int64_t v;
      if (wr_rd_i64_leb(&r, &v))
        return wasm_err_trap;
      wasm_val w = {val_i64};
      w.val.i64 = v;
      push(&frame, w);
      break;
    }
    case 0x43: {
      float v;
      if (wr_rd_f32(&r, &v))
        return wasm_err_trap;
      wasm_val w = {val_f32};
      w.val.f32 = v;
      push(&frame, w);
      break;
    }
    case 0x44: {
      double v;
      if (wr_rd_f64(&r, &v))
        return wasm_err_trap;
      wasm_val w = {val_f64};
      w.val.f64 = v;
      push(&frame, w);
      break;
    }

    case 0x45: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.i32 == 0;
      push(&frame, v);
      break;
    }
    case 0x46: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.i32 == b.val.i32;
      push(&frame, v);
      break;
    }
    case 0x47: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.i32 != b.val.i32;
      push(&frame, v);
      break;
    }
    case 0x48: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.i32 < b.val.i32;
      push(&frame, v);
      break;
    }
    case 0x49: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = (uint32_t)a.val.i32 < (uint32_t)b.val.i32;
      push(&frame, v);
      break;
    }
    case 0x4A: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.i32 > b.val.i32;
      push(&frame, v);
      break;
    }
    case 0x4B: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = (uint32_t)a.val.i32 > (uint32_t)b.val.i32;
      push(&frame, v);
      break;
    }
    case 0x4C: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.i32 <= b.val.i32;
      push(&frame, v);
      break;
    }
    case 0x4D: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = (uint32_t)a.val.i32 <= (uint32_t)b.val.i32;
      push(&frame, v);
      break;
    }
    case 0x4E: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.i32 >= b.val.i32;
      push(&frame, v);
      break;
    }
    case 0x4F: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = (uint32_t)a.val.i32 >= (uint32_t)b.val.i32;
      push(&frame, v);
      break;
    }

    case 0x50: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.i64 == 0;
      push(&frame, v);
      break;
    }
    case 0x51: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.i64 == b.val.i64;
      push(&frame, v);
      break;
    }
    case 0x52: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.i64 != b.val.i64;
      push(&frame, v);
      break;
    }
    case 0x53: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.i64 < b.val.i64;
      push(&frame, v);
      break;
    }
    case 0x54: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = (uint64_t)a.val.i64 < (uint64_t)b.val.i64;
      push(&frame, v);
      break;
    }
    case 0x55: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.i64 > b.val.i64;
      push(&frame, v);
      break;
    }
    case 0x56: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = (uint64_t)a.val.i64 > (uint64_t)b.val.i64;
      push(&frame, v);
      break;
    }
    case 0x57: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.i64 <= b.val.i64;
      push(&frame, v);
      break;
    }
    case 0x58: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = (uint64_t)a.val.i64 <= (uint64_t)b.val.i64;
      push(&frame, v);
      break;
    }
    case 0x59: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.i64 >= b.val.i64;
      push(&frame, v);
      break;
    }
    case 0x5A: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = (uint64_t)a.val.i64 >= (uint64_t)b.val.i64;
      push(&frame, v);
      break;
    }

    case 0x5B: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.f32 == b.val.f32;
      push(&frame, v);
      break;
    }
    case 0x5C: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.f32 != b.val.f32;
      push(&frame, v);
      break;
    }
    case 0x5D: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.f32 < b.val.f32;
      push(&frame, v);
      break;
    }
    case 0x5E: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.f32 > b.val.f32;
      push(&frame, v);
      break;
    }
    case 0x5F: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.f32 <= b.val.f32;
      push(&frame, v);
      break;
    }
    case 0x60: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.f32 >= b.val.f32;
      push(&frame, v);
      break;
    }
    case 0x61: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.f64 == b.val.f64;
      push(&frame, v);
      break;
    }
    case 0x62: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.f64 != b.val.f64;
      push(&frame, v);
      break;
    }
    case 0x63: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.f64 < b.val.f64;
      push(&frame, v);
      break;
    }
    case 0x64: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.f64 > b.val.f64;
      push(&frame, v);
      break;
    }
    case 0x65: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.f64 <= b.val.f64;
      push(&frame, v);
      break;
    }
    case 0x66: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.f64 >= b.val.f64;
      push(&frame, v);
      break;
    }

    case 0x67: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.i32 == 0 ? 32 : __builtin_clz((uint32_t)a.val.i32);
      push(&frame, v);
      break;
    }
    case 0x68: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.i32 == 0 ? 32 : __builtin_ctz((uint32_t)a.val.i32);
      push(&frame, v);
      break;
    }
    case 0x69: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = __builtin_popcount((uint32_t)a.val.i32);
      push(&frame, v);
      break;
    }
    case 0x6A: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.i32 + b.val.i32;
      push(&frame, v);
      break;
    }
    case 0x6B: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.i32 - b.val.i32;
      push(&frame, v);
      break;
    }
    case 0x6C: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.i32 * b.val.i32;
      push(&frame, v);
      break;
    }
    case 0x6D: {
      wasm_val b = pop(&frame), a = pop(&frame);
      if (!b.val.i32)
        return wasm_err_trap;
      wasm_val v = {val_i32};
      v.val.i32 = a.val.i32 / b.val.i32;
      push(&frame, v);
      break;
    }
    case 0x6E: {
      wasm_val b = pop(&frame), a = pop(&frame);
      if (!b.val.i32)
        return wasm_err_trap;
      wasm_val v = {val_i32};
      v.val.i32 = (int32_t)((uint32_t)a.val.i32 / (uint32_t)b.val.i32);
      push(&frame, v);
      break;
    }
    case 0x6F: {
      wasm_val b = pop(&frame), a = pop(&frame);
      if (!b.val.i32)
        return wasm_err_trap;
      wasm_val v = {val_i32};
      v.val.i32 = a.val.i32 % b.val.i32;
      push(&frame, v);
      break;
    }
    case 0x70: {
      wasm_val b = pop(&frame), a = pop(&frame);
      if (!b.val.i32)
        return wasm_err_trap;
      wasm_val v = {val_i32};
      v.val.i32 = (int32_t)((uint32_t)a.val.i32 % (uint32_t)b.val.i32);
      push(&frame, v);
      break;
    }
    case 0x71: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.i32 & b.val.i32;
      push(&frame, v);
      break;
    }
    case 0x72: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.i32 | b.val.i32;
      push(&frame, v);
      break;
    }
    case 0x73: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.i32 ^ b.val.i32;
      push(&frame, v);
      break;
    }
    case 0x74: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.i32 << (b.val.i32 & 31);
      push(&frame, v);
      break;
    }
    case 0x75: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = a.val.i32 >> (b.val.i32 & 31);
      push(&frame, v);
      break;
    }
    case 0x76: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = (int32_t)((uint32_t)a.val.i32 >> (b.val.i32 & 31));
      push(&frame, v);
      break;
    }
    case 0x77: {
      wasm_val b = pop(&frame), a = pop(&frame);
      uint32_t n = b.val.i32 & 31;
      wasm_val v = {val_i32};
      v.val.i32 = (int32_t)(((uint32_t)a.val.i32 << n) |
                            ((uint32_t)a.val.i32 >> (32 - n)));
      push(&frame, v);
      break;
    }
    case 0x78: {
      wasm_val b = pop(&frame), a = pop(&frame);
      uint32_t n = b.val.i32 & 31;
      wasm_val v = {val_i32};
      v.val.i32 = (int32_t)(((uint32_t)a.val.i32 >> n) |
                            ((uint32_t)a.val.i32 << (32 - n)));
      push(&frame, v);
      break;
    }

    case 0x79: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_i64};
      v.val.i64 = a.val.i64 == 0 ? 64 : __builtin_clzll((uint64_t)a.val.i64);
      push(&frame, v);
      break;
    }
    case 0x7A: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_i64};
      v.val.i64 = a.val.i64 == 0 ? 64 : __builtin_ctzll((uint64_t)a.val.i64);
      push(&frame, v);
      break;
    }
    case 0x7B: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_i64};
      v.val.i64 = __builtin_popcountll((uint64_t)a.val.i64);
      push(&frame, v);
      break;
    }
    case 0x7C: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i64};
      v.val.i64 = a.val.i64 + b.val.i64;
      push(&frame, v);
      break;
    }
    case 0x7D: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i64};
      v.val.i64 = a.val.i64 - b.val.i64;
      push(&frame, v);
      break;
    }
    case 0x7E: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i64};
      v.val.i64 = a.val.i64 * b.val.i64;
      push(&frame, v);
      break;
    }
    case 0x7F: {
      wasm_val b = pop(&frame), a = pop(&frame);
      if (!b.val.i64)
        return wasm_err_trap;
      wasm_val v = {val_i64};
      v.val.i64 = a.val.i64 / b.val.i64;
      push(&frame, v);
      break;
    }
    case 0x80: {
      wasm_val b = pop(&frame), a = pop(&frame);
      if (!b.val.i64)
        return wasm_err_trap;
      wasm_val v = {val_i64};
      v.val.i64 = (int64_t)((uint64_t)a.val.i64 / (uint64_t)b.val.i64);
      push(&frame, v);
      break;
    }
    case 0x81: {
      wasm_val b = pop(&frame), a = pop(&frame);
      if (!b.val.i64)
        return wasm_err_trap;
      wasm_val v = {val_i64};
      v.val.i64 = a.val.i64 % b.val.i64;
      push(&frame, v);
      break;
    }
    case 0x82: {
      wasm_val b = pop(&frame), a = pop(&frame);
      if (!b.val.i64)
        return wasm_err_trap;
      wasm_val v = {val_i64};
      v.val.i64 = (int64_t)((uint64_t)a.val.i64 % (uint64_t)b.val.i64);
      push(&frame, v);
      break;
    }
    case 0x83: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i64};
      v.val.i64 = a.val.i64 & b.val.i64;
      push(&frame, v);
      break;
    }
    case 0x84: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i64};
      v.val.i64 = a.val.i64 | b.val.i64;
      push(&frame, v);
      break;
    }
    case 0x85: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i64};
      v.val.i64 = a.val.i64 ^ b.val.i64;
      push(&frame, v);
      break;
    }
    case 0x86: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i64};
      v.val.i64 = a.val.i64 << (b.val.i64 & 63);
      push(&frame, v);
      break;
    }
    case 0x87: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i64};
      v.val.i64 = a.val.i64 >> (b.val.i64 & 63);
      push(&frame, v);
      break;
    }
    case 0x88: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_i64};
      v.val.i64 = (int64_t)((uint64_t)a.val.i64 >> (b.val.i64 & 63));
      push(&frame, v);
      break;
    }
    case 0x89: {
      wasm_val b = pop(&frame), a = pop(&frame);
      uint64_t n = (uint64_t)b.val.i64 & 63;
      wasm_val v = {val_i64};
      v.val.i64 = (int64_t)(((uint64_t)a.val.i64 << n) |
                            ((uint64_t)a.val.i64 >> (64 - n)));
      push(&frame, v);
      break;
    }
    case 0x8A: {
      wasm_val b = pop(&frame), a = pop(&frame);
      uint64_t n = (uint64_t)b.val.i64 & 63;
      wasm_val v = {val_i64};
      v.val.i64 = (int64_t)(((uint64_t)a.val.i64 >> n) |
                            ((uint64_t)a.val.i64 << (64 - n)));
      push(&frame, v);
      break;
    }

    case 0x8B: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_f32};
      v.val.f32 = fabsf(a.val.f32);
      push(&frame, v);
      break;
    }
    case 0x8C: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_f32};
      v.val.f32 = -a.val.f32;
      push(&frame, v);
      break;
    }
    case 0x8D: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_f32};
      v.val.f32 = ceilf(a.val.f32);
      push(&frame, v);
      break;
    }
    case 0x8E: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_f32};
      v.val.f32 = floorf(a.val.f32);
      push(&frame, v);
      break;
    }
    case 0x8F: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_f32};
      v.val.f32 = truncf(a.val.f32);
      push(&frame, v);
      break;
    }
    case 0x90: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_f32};
      v.val.f32 = nearbyintf(a.val.f32);
      push(&frame, v);
      break;
    }
    case 0x91: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_f32};
      v.val.f32 = sqrtf(a.val.f32);
      push(&frame, v);
      break;
    }
    case 0x92: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_f32};
      v.val.f32 = a.val.f32 + b.val.f32;
      push(&frame, v);
      break;
    }
    case 0x93: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_f32};
      v.val.f32 = a.val.f32 - b.val.f32;
      push(&frame, v);
      break;
    }
    case 0x94: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_f32};
      v.val.f32 = a.val.f32 * b.val.f32;
      push(&frame, v);
      break;
    }
    case 0x95: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_f32};
      v.val.f32 = a.val.f32 / b.val.f32;
      push(&frame, v);
      break;
    }
    case 0x96: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_f32};
      v.val.f32 = fminf(a.val.f32, b.val.f32);
      push(&frame, v);
      break;
    }
    case 0x97: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_f32};
      v.val.f32 = fmaxf(a.val.f32, b.val.f32);
      push(&frame, v);
      break;
    }
    case 0x98: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_f32};
      v.val.f32 = copysignf(a.val.f32, b.val.f32);
      push(&frame, v);
      break;
    }

    case 0x99: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_f64};
      v.val.f64 = fabs(a.val.f64);
      push(&frame, v);
      break;
    }
    case 0x9A: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_f64};
      v.val.f64 = -a.val.f64;
      push(&frame, v);
      break;
    }
    case 0x9B: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_f64};
      v.val.f64 = ceil(a.val.f64);
      push(&frame, v);
      break;
    }
    case 0x9C: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_f64};
      v.val.f64 = floor(a.val.f64);
      push(&frame, v);
      break;
    }
    case 0x9D: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_f64};
      v.val.f64 = trunc(a.val.f64);
      push(&frame, v);
      break;
    }
    case 0x9E: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_f64};
      v.val.f64 = nearbyint(a.val.f64);
      push(&frame, v);
      break;
    }
    case 0x9F: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_f64};
      v.val.f64 = sqrt(a.val.f64);
      push(&frame, v);
      break;
    }
    case 0xA0: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_f64};
      v.val.f64 = a.val.f64 + b.val.f64;
      push(&frame, v);
      break;
    }
    case 0xA1: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_f64};
      v.val.f64 = a.val.f64 - b.val.f64;
      push(&frame, v);
      break;
    }
    case 0xA2: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_f64};
      v.val.f64 = a.val.f64 * b.val.f64;
      push(&frame, v);
      break;
    }
    case 0xA3: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_f64};
      v.val.f64 = a.val.f64 / b.val.f64;
      push(&frame, v);
      break;
    }
    case 0xA4: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_f64};
      v.val.f64 = fmin(a.val.f64, b.val.f64);
      push(&frame, v);
      break;
    }
    case 0xA5: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_f64};
      v.val.f64 = fmax(a.val.f64, b.val.f64);
      push(&frame, v);
      break;
    }
    case 0xA6: {
      wasm_val b = pop(&frame), a = pop(&frame);
      wasm_val v = {val_f64};
      v.val.f64 = copysign(a.val.f64, b.val.f64);
      push(&frame, v);
      break;
    }

    case 0xA7: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = (int32_t)a.val.i64;
      push(&frame, v);
      break;
    }
    case 0xA8: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = (int32_t)a.val.f32;
      push(&frame, v);
      break;
    }
    case 0xA9: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = (int32_t)(uint32_t)a.val.f32;
      push(&frame, v);
      break;
    }
    case 0xAA: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = (int32_t)a.val.f64;
      push(&frame, v);
      break;
    }
    case 0xAB: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = (int32_t)(uint32_t)a.val.f64;
      push(&frame, v);
      break;
    }
    case 0xAC: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_i64};
      v.val.i64 = (int64_t)a.val.i32;
      push(&frame, v);
      break;
    }
    case 0xAD: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_i64};
      v.val.i64 = (int64_t)(uint32_t)a.val.i32;
      push(&frame, v);
      break;
    }
    case 0xAE: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_i64};
      v.val.i64 = (int64_t)a.val.f32;
      push(&frame, v);
      break;
    }
    case 0xAF: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_i64};
      v.val.i64 = (int64_t)(uint64_t)a.val.f32;
      push(&frame, v);
      break;
    }
    case 0xB0: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_i64};
      v.val.i64 = (int64_t)a.val.f64;
      push(&frame, v);
      break;
    }
    case 0xB1: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_i64};
      v.val.i64 = (int64_t)(uint64_t)a.val.f64;
      push(&frame, v);
      break;
    }
    case 0xB2: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_f32};
      v.val.f32 = (float)a.val.i32;
      push(&frame, v);
      break;
    }
    case 0xB3: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_f32};
      v.val.f32 = (float)(uint32_t)a.val.i32;
      push(&frame, v);
      break;
    }
    case 0xB4: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_f32};
      v.val.f32 = (float)a.val.i64;
      push(&frame, v);
      break;
    }
    case 0xB5: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_f32};
      v.val.f32 = (float)(uint64_t)a.val.i64;
      push(&frame, v);
      break;
    }
    case 0xB6: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_f32};
      v.val.f32 = (float)a.val.f64;
      push(&frame, v);
      break;
    }
    case 0xB7: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_f64};
      v.val.f64 = (double)a.val.i32;
      push(&frame, v);
      break;
    }
    case 0xB8: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_f64};
      v.val.f64 = (double)(uint32_t)a.val.i32;
      push(&frame, v);
      break;
    }
    case 0xB9: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_f64};
      v.val.f64 = (double)a.val.i64;
      push(&frame, v);
      break;
    }
    case 0xBA: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_f64};
      v.val.f64 = (double)(uint64_t)a.val.i64;
      push(&frame, v);
      break;
    }
    case 0xBB: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_f64};
      v.val.f64 = (double)a.val.f32;
      push(&frame, v);
      break;
    }
    case 0xBC: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_i32};
      memcpy(&v.val.i32, &a.val.f32, 4);
      push(&frame, v);
      break;
    }
    case 0xBD: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_i64};
      memcpy(&v.val.i64, &a.val.f64, 8);
      push(&frame, v);
      break;
    }
    case 0xBE: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_f32};
      memcpy(&v.val.f32, &a.val.i32, 4);
      push(&frame, v);
      break;
    }
    case 0xBF: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_f64};
      memcpy(&v.val.f64, &a.val.i64, 8);
      push(&frame, v);
      break;
    }

    case 0xC0: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = (int32_t)(int8_t)a.val.i32;
      push(&frame, v);
      break;
    }
    case 0xC1: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = (int32_t)(int16_t)a.val.i32;
      push(&frame, v);
      break;
    }
    case 0xC2: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_i64};
      v.val.i64 = (int64_t)(int8_t)(int32_t)a.val.i64;
      push(&frame, v);
      break;
    }
    case 0xC3: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_i64};
      v.val.i64 = (int64_t)(int16_t)(int32_t)a.val.i64;
      push(&frame, v);
      break;
    }
    case 0xC4: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_i64};
      v.val.i64 = (int64_t)(int32_t)a.val.i64;
      push(&frame, v);
      break;
    }

    case 0x06: { /* try */
      int32_t bt;
      if (wr_rd_i32_leb(&r, &bt))
        return wasm_err_trap;
      int pc = 0, rc = 0;
      wr_block_type_info(inst->mod, bt, &pc, &rc);
      if (block_depth + 1 >= MAX_BLOCKS)
        return wasm_err_trap;
      blocks[++block_depth] = (block_entry){0x06, frame.sp - pc, rc, rc, r.p};
      break;
    }
    case 0x07: { /* catch $tag -- reached normally, skip remaining catch bodies */
      uint32_t tag;
      if (wr_rd_u32_leb(&r, &tag))
        return wasm_err_trap;
      int ea = blocks[block_depth].end_arity;
      wasm_val mv[8];
      for (int i = ea - 1; i >= 0; i--)
        mv[i] = pop(&frame);
      int sc;
      while ((sc = wr_scan_to_catch(&r, NULL)) > 0) {
      }
      if (sc < 0)
        return wasm_err_trap;
      frame.sp = blocks[block_depth].sp;
      block_depth--;
      for (int i = 0; i < ea; i++)
        push(&frame, mv[i]);
      break;
    }
    case 0x08: { /* throw $tag */
      uint32_t tag_idx;
      if (wr_rd_u32_leb(&r, &tag_idx))
        return wasm_err_trap;
      if (tag_idx >= (uint32_t)inst->mod->tag_count)
        return wasm_err_trap;
      int tt = inst->mod->tag_types[tag_idx];
      func_type* ft_tag = &inst->mod->types[tt];
      inst->thrown_tag = (int)tag_idx;
      inst->thrown_val_count = ft_tag->param_count;
      for (int i = ft_tag->param_count - 1; i >= 0; i--)
        inst->thrown_vals[i] = pop(&frame);
      goto do_throw;
    }
    case 0x09: { /* rethrow $depth */
      uint32_t d;
      if (wr_rd_u32_leb(&r, &d))
        return wasm_err_trap;
      (void)d;
      goto do_throw; /* exception already in inst->thrown_* */
    }
    case 0x18: { /* delegate $depth -- propagate to enclosing try */
      uint32_t d;
      if (wr_rd_u32_leb(&r, &d))
        return wasm_err_trap;
      int ti = block_depth - (int)d - 1;
      frame.sp = blocks[block_depth].sp;
      block_depth--;
      if (ti > 0 && blocks[ti].label_type == 0x06) {
        /* found enclosing try -- scan its catch */
        reader sr = {blocks[ti].cont, fn->code + fn->code_len};
        uint32_t ct;
        int res = wr_scan_to_catch(&sr, &ct);
        if (res == 1 && ct == (uint32_t)inst->thrown_tag) {
          r = sr;
          frame.sp = blocks[ti].sp;
          block_depth = ti;
          blocks[ti].label_type = 0x07;
          for (int i = 0; i < inst->thrown_val_count; i++)
            push(&frame, inst->thrown_vals[i]);
          inst->thrown_tag = -1;
          break;
        } else if (res == 2) {
          r = sr;
          frame.sp = blocks[ti].sp;
          block_depth = ti;
          blocks[ti].label_type = 0x19;
          inst->thrown_tag = -1;
          break;
        }
      }
      return wasm_err_thrown;
    }
    case 0x19: { /* catch_all -- reached normally, skip to end */
      int ea = blocks[block_depth].end_arity;
      wasm_val mv[8];
      for (int i = ea - 1; i >= 0; i--)
        mv[i] = pop(&frame);
      while (wr_scan_to_catch(&r, NULL) > 0) {
      }
      frame.sp = blocks[block_depth].sp;
      block_depth--;
      for (int i = 0; i < ea; i++)
        push(&frame, mv[i]);
      break;
    }

    case 0xD0: {
      uint8_t ht;
      if (wr_rd_u8(&r, &ht))
        return wasm_err_trap;
      wasm_val v = {val_i32};
      v.val.i32 = -1;
      push(&frame, v);
      break;
    }
    case 0xD1: {
      wasm_val a = pop(&frame);
      wasm_val v = {val_i32};
      v.val.i32 = (a.val.i32 == -1) ? 1 : 0;
      push(&frame, v);
      break;
    }
    case 0xD2: {
      uint32_t fi;
      if (wr_rd_u32_leb(&r, &fi))
        return wasm_err_trap;
      wasm_val v = {val_i32};
      v.val.i32 = (int32_t)fi;
      push(&frame, v);
      break;
    }

    case 0xFC: {
      wasm_err fc_err = wr_exec_fc(inst, &r, &frame);
      if (fc_err != wasm_ok)
        return fc_err;
      break;
    }

    case 0xFD: {
      {
        wasm_err serr = wr_exec_simd(inst, &r, &frame);
        if (serr != wasm_ok)
          return serr;
      }
      break;
    }


    case 0xFE: {
      wasm_err fe_err = wr_exec_fe(inst, &r, &frame);
      if (fe_err != wasm_ok)
        return fe_err;
      break;
    }

    default:
      return wasm_err_invalid;

    do_throw: {
      int ti = block_depth;
      while (ti > 0 && blocks[ti].label_type != 0x06)
        ti--;
      if (ti <= 0 || blocks[ti].label_type != 0x06)
        return wasm_err_thrown;
      reader sr = {(const uint8_t*)blocks[ti].cont, fn->code + fn->code_len};
      uint32_t ct;
      int res;
      int caught = 0;
      while ((res = wr_scan_to_catch(&sr, &ct)) > 0) {
        if (res == 1 && ct == (uint32_t)inst->thrown_tag) {
          r = sr;
          frame.sp = blocks[ti].sp;
          block_depth = ti;
          blocks[ti].label_type = 0x07;
          for (int k = 0; k < inst->thrown_val_count; k++)
            push(&frame, inst->thrown_vals[k]);
          inst->thrown_tag = -1;
          caught = 1;
          break;
        } else if (res == 2) {
          r = sr;
          frame.sp = blocks[ti].sp;
          block_depth = ti;
          blocks[ti].label_type = 0x19;
          inst->thrown_tag = -1;
          caught = 1;
          break;
        }
      }
      if (!caught) {
        frame.sp = blocks[ti].sp;
        block_depth = ti - 1;
        return wasm_err_thrown;
      }
    } break;
    }
  }

done:
  for (int i = 0; i < resultc && i < ft->result_count; i++)
    results[i] = (frame.sp > i) ? frame.stack[frame.sp - ft->result_count + i]
                                : (wasm_val){0};
  return wasm_ok;
}

#undef frame

static exec_frame* g_frame_pool[1024];
static int g_frame_pool_sp = 0;

/*
 * exec_code: borrow an `exec_frame` from `g_frame_pool` (or malloc if empty),
 * run `exec_code_inner`, and return the frame to the pool.
 */
static wasm_err exec_code(inst, fn, ft, args, argc, results, resultc)
wasm_instance* inst;
func_def* fn;
func_type* ft;
wasm_val* args;
int argc;
wasm_val* results;
int resultc;
{
  exec_frame* f;
  if (g_frame_pool_sp > 0) {
    f = g_frame_pool[--g_frame_pool_sp];
  } else {
    f = (exec_frame*)malloc(sizeof(exec_frame));
    if (!f)
      return wasm_err_oom;
  }
  wasm_err err = exec_code_inner(inst, fn, ft, args, argc, results, resultc, f);
  if (g_frame_pool_sp < 1024) {
    g_frame_pool[g_frame_pool_sp++] = f;
  } else {
    free(f);
  }
  return err;
}

/*
 * exec_func: dispatch a call to function index `func_idx` on `inst` (either
 * calling a registered host import or invoking `exec_code` for a defined func).
 */
static wasm_err exec_func(inst, func_idx, args, argc, results, resultc)
wasm_instance* inst;
int func_idx;
wasm_val* args;
int argc;
wasm_val* results;
int resultc;
{
  if (func_idx < inst->mod->import_func_count) {
    import_def* imp = NULL;
    int ii = 0;
    for (int i = 0; i < inst->mod->import_count; i++) {
      if (inst->mod->imports[i].kind == ext_func) {
        if (ii == func_idx) {
          imp = &inst->mod->imports[i];
          break;
        }
        ii++;
      }
    }
    if (!imp)
      return wasm_err_notfound;
    for (int i = 0; i < inst->host_import_count; i++) {
      host_import* hi = &inst->host_imports[i];
      if (strcmp(hi->module, imp->module) == 0 &&
          strcmp(hi->name, imp->name) == 0) {
        wasm_val r = hi->fn(inst, args, argc);
        if (resultc > 0)
          results[0] = r;
        return wasm_ok;
      }
    }
    return wasm_err_notfound;
  }
  func_def* fn = &inst->mod->funcs[func_idx];
  func_type* ft = &inst->mod->types[fn->type_idx];
  return exec_code(inst, fn, ft, args, argc, results, resultc);
}

/*
 * wasm_instance_init: instantiate parsed module `mod` into `inst`, preserving
 * previously registered host imports, allocating linear memory, applying
 * active data/element segments, and running the optional start function.
 */
wasm_err wasm_instance_init(inst, mod)
wasm_instance* inst;
wasm_module* mod;
{
  host_import saved[WASM_MAX_IMPORTS];
  int saved_count = inst->host_import_count;
  if (saved_count)
    memcpy(saved, inst->host_imports, sizeof(host_import) * saved_count);
  memset(inst, 0, sizeof(*inst));
  if (saved_count)
    memcpy(inst->host_imports, saved, sizeof(host_import) * saved_count);
  inst->host_import_count = saved_count;
  inst->mod = mod;
  inst->mem.size = (mod->min_pages > 1 ? mod->min_pages : 1) * WASM_PAGE_SIZE;
  inst->mem.data = (uint8_t*)calloc(1, inst->mem.size);
  if (!inst->mem.data)
    return wasm_err_oom;
  memcpy(inst->globals, mod->globals, sizeof(global_def) * mod->global_count);
  inst->table_size =
      (int)(mod->table_min < WASM_MAX_TABLE ? mod->table_min : WASM_MAX_TABLE);
  memset(inst->table, -1, sizeof(int32_t) * (size_t)inst->table_size);
  inst->thrown_tag = -1;
  for (int _fi = 0; _fi < WASM_WASI_MAX_FDS; _fi++)
    inst->wasi_fds[_fi] = (_fi < 3) ? _fi : -1;

  reader r = {mod->bytes, mod->bytes + mod->bytes_len};
  uint32_t magic, version;
  memcpy(&magic, r.p, 4);
  r.p += 4;
  memcpy(&version, r.p, 4);
  r.p += 4;
  while (r.p < r.end) {
    uint8_t id;
    uint32_t sec_len;
    if (wr_rd_u8(&r, &id) || wr_rd_u32_leb(&r, &sec_len))
      break;
    const uint8_t* sec_end = r.p + sec_len;
    reader sr = {r.p, sec_end};
    if (id == sec_data)
      wr_parse_data_section(inst, mod, &sr);
    if (id == sec_element)
      wr_parse_element_section(inst, mod, &sr);
    r.p = sec_end;
  }

  if (mod->has_start)
    return exec_func(inst, mod->start_func, NULL, 0, NULL, 0);
  return wasm_ok;
}

/*
 * wasm_instance_free: close any open non-stdio WASI file descriptors and free
 * the linear memory buffer of `inst`.
 */
void wasm_instance_free(inst)
wasm_instance* inst;
{
  for (int _fi = 3; _fi < WASM_WASI_MAX_FDS; _fi++)
    if (inst->wasi_fds[_fi] >= 0)
      WR_CLOSE(inst->wasi_fds[_fi]);
  free(inst->mem.data);
  inst->mem.data = NULL;
  inst->mem.size = 0;
}

/*
 * wasm_instance_call: public entry point to invoke function `func_idx` on
 * `inst` with `args[0..argc-1]`, storing outputs in `results[0..resultc-1]`.
 */
wasm_err wasm_instance_call(inst, func_idx, args, argc, results, resultc)
wasm_instance* inst;
int func_idx;
wasm_val* args;
int argc;
wasm_val* results;
int resultc;
{
  return exec_func(inst, func_idx, args, argc, results, resultc);
}

