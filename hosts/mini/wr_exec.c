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


typedef struct {
  wasm_val stack[WASM_MAX_STACK];
  int sp;
  wasm_val locals[WASM_MAX_LOCALS];
  int local_count;
} exec_frame;

static void push(exec_frame* f, wasm_val v) {
  f->stack[f->sp++] = v;
}

static wasm_val pop(exec_frame* f) {
  return f->stack[--f->sp];
}

static wasm_val peek(exec_frame* f) {
  return f->stack[f->sp - 1];
}

typedef struct {
  uint8_t label_type;
  int sp;
  int arity; // values to carry on br (param_count for loop, result_count for block/if)
  int end_arity; // values produced at end (result_count for all)
  const uint8_t* cont;
} block_entry;

#define MAX_BLOCKS 256

static int skip_imm(reader* r, uint8_t op) {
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

static int scan_to_end_or_else(reader* r, int* found_else) {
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
      if (skip_imm(r, op))
        return -1;
    }
  }
  return -1;
}

static int scan_n_ends(reader* r, int n) {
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
      if (skip_imm(r, op))
        return -1;
    }
  }
  return depth == 0 ? 0 : -1;
}

/* Scan forward through a try body to find catch/catch_all/delegate/end at depth 1.
   Returns: 0=end, 1=catch (tag in *tag_out), 2=catch_all, 3=delegate, -1=error.
   On return, r->p points to the start of the catch/delegate body or past the end opcode. */
static int scan_to_catch(reader* r, uint32_t* tag_out) {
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
      if (skip_imm(r, op))
        return -1;
    }
  }
  return -1;
}

static void block_type_info(wasm_module* mod, int32_t bt, int* pc, int* rc) {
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

static wasm_err exec_func(wasm_instance* inst, int func_idx, wasm_val* args,
                          int argc, wasm_val* results, int resultc);

static wasm_err exec_code_inner(wasm_instance* inst, func_def* fn, func_type* ft,
                                wasm_val* args, int argc, wasm_val* results,
                                int resultc, exec_frame* frame_ptr) {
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
      block_type_info(inst->mod, bt, &pc, &rc);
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
      block_type_info(inst->mod, bt, &pc, &rc);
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
      block_type_info(inst->mod, bt, &pc, &rc);
      wasm_val cond = pop(&frame);
      if (cond.val.i32) {
        if (block_depth + 1 >= MAX_BLOCKS)
          return wasm_err_trap;
        blocks[++block_depth] =
            (block_entry){0x04, frame.sp - pc, rc, rc, NULL};
      } else {
        int found_else = 0;
        if (scan_to_end_or_else(&r, &found_else))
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
      if (scan_to_end_or_else(&r, NULL))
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
        if (scan_n_ends(&r, (int)depth + 1))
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
        if (scan_n_ends(&r, (int)chosen + 1))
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
      block_type_info(inst->mod, bt, &pc, &rc);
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
      while ((sc = scan_to_catch(&r, NULL)) > 0) {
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
        int res = scan_to_catch(&sr, &ct);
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
      while (scan_to_catch(&r, NULL) > 0) {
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
      uint32_t sub;
      if (wr_rd_u32_leb(&r, &sub))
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
        if (wr_rd_u32_leb(&r, &seg_idx) || wr_rd_u32_leb(&r, &mem_idx))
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
        if (wr_rd_u32_leb(&r, &seg_idx))
          return wasm_err_trap;
        if (seg_idx < (uint32_t)inst->mod->data_seg_count)
          inst->data_seg_dropped[seg_idx] = 1;
        break;
      }
      case 0x0A: {
        uint32_t dst_mem, src_mem;
        if (wr_rd_u32_leb(&r, &dst_mem) || wr_rd_u32_leb(&r, &src_mem))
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
        if (wr_rd_u32_leb(&r, &mem_idx))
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
        if (wr_rd_u32_leb(&r, &ei) || wr_rd_u32_leb(&r, &ti))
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
        if (wr_rd_u32_leb(&r, &ei))
          return wasm_err_trap;
        if (ei < (uint32_t)inst->mod->elem_seg_count)
          inst->elem_seg_dropped[ei] = 1;
        break;
      }
      case 0x0E: {
        uint32_t dt, st;
        if (wr_rd_u32_leb(&r, &dt) || wr_rd_u32_leb(&r, &st))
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
        if (wr_rd_u32_leb(&r, &ti))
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
        if (wr_rd_u32_leb(&r, &ti))
          return wasm_err_trap;
        wasm_val v = {val_i32};
        v.val.i32 = inst->table_size;
        push(&frame, v);
        break;
      }
      case 0x11: {
        uint32_t ti;
        if (wr_rd_u32_leb(&r, &ti))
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
      break;
    }

    case 0xFD: {
      uint32_t sub;
      if (wr_rd_u32_leb(&r, &sub))
        return wasm_err_trap;
      /* ---- memory ---- */
      if (sub <= 0x0B || sub == 0x62 || sub == 0x63) {
        uint32_t align, offs;
        if (wr_rd_u32_leb(&r, &align) || wr_rd_u32_leb(&r, &offs))
          return wasm_err_trap;
        int is_store = (sub == 0x0B);
        v128 sv;
        if (is_store) {
          V128_POP(sv_tmp);
          memcpy(&sv, &sv_tmp, 16);
        }
        uint32_t addr = (uint32_t)pop(&frame).val.i32 + offs;
        v128 res;
        memset(&res, 0, 16);
        switch (sub) {
        case 0x00:
          if ((size_t)addr + 16 > inst->mem.size)
            return wasm_err_trap;
          memcpy(&res, inst->mem.data + addr, 16);
          break;
        case 0x01:
          if ((size_t)addr + 8 > inst->mem.size)
            return wasm_err_trap;
          for (int i = 0; i < 8; i++)
            res.i16[i] = (int16_t)(int8_t)inst->mem.data[addr + i];
          break;
        case 0x02:
          if ((size_t)addr + 8 > inst->mem.size)
            return wasm_err_trap;
          for (int i = 0; i < 8; i++)
            res.i16[i] = (uint16_t)inst->mem.data[addr + i];
          break;
        case 0x03:
          if ((size_t)addr + 8 > inst->mem.size)
            return wasm_err_trap;
          {
            int16_t t[4];
            memcpy(t, inst->mem.data + addr, 8);
            for (int i = 0; i < 4; i++)
              res.i32[i] = (int32_t)t[i];
          }
          break;
        case 0x04:
          if ((size_t)addr + 8 > inst->mem.size)
            return wasm_err_trap;
          {
            uint16_t t[4];
            memcpy(t, inst->mem.data + addr, 8);
            for (int i = 0; i < 4; i++)
              res.u32[i] = (uint32_t)t[i];
          }
          break;
        case 0x05:
          if ((size_t)addr + 8 > inst->mem.size)
            return wasm_err_trap;
          {
            int32_t t[2];
            memcpy(t, inst->mem.data + addr, 8);
            for (int i = 0; i < 2; i++)
              res.i64[i] = (int64_t)t[i];
          }
          break;
        case 0x06:
          if ((size_t)addr + 8 > inst->mem.size)
            return wasm_err_trap;
          {
            uint32_t t[2];
            memcpy(t, inst->mem.data + addr, 8);
            for (int i = 0; i < 2; i++)
              res.u64[i] = (uint64_t)t[i];
          }
          break;
        case 0x07:
          if ((size_t)addr + 1 > inst->mem.size)
            return wasm_err_trap;
          {
            uint8_t b = inst->mem.data[addr];
            memset(res.u8, b, 16);
          }
          break;
        case 0x08:
          if ((size_t)addr + 2 > inst->mem.size)
            return wasm_err_trap;
          {
            uint16_t b;
            memcpy(&b, inst->mem.data + addr, 2);
            for (int i = 0; i < 8; i++)
              res.u16[i] = b;
          }
          break;
        case 0x09:
          if ((size_t)addr + 4 > inst->mem.size)
            return wasm_err_trap;
          {
            uint32_t b;
            memcpy(&b, inst->mem.data + addr, 4);
            for (int i = 0; i < 4; i++)
              res.u32[i] = b;
          }
          break;
        case 0x0A:
          if ((size_t)addr + 8 > inst->mem.size)
            return wasm_err_trap;
          {
            uint64_t b;
            memcpy(&b, inst->mem.data + addr, 8);
            res.u64[0] = res.u64[1] = b;
          }
          break;
        case 0x0B:
          if ((size_t)addr + 16 > inst->mem.size)
            return wasm_err_trap;
          memcpy(inst->mem.data + addr, &sv, 16);
          break;
        case 0x62:
          if ((size_t)addr + 4 > inst->mem.size)
            return wasm_err_trap;
          memcpy(res.u32, inst->mem.data + addr, 4);
          break;
        case 0x63:
          if ((size_t)addr + 8 > inst->mem.size)
            return wasm_err_trap;
          memcpy(res.u64, inst->mem.data + addr, 8);
          break;
        }
        if (!is_store)
          V128_PUSH(res);
        break;
      }
      /* ---- load/store lane: stack is [addr, vec] with vec on top ---- */
      if (sub >= 0x5A && sub <= 0x61) {
        uint32_t align, offs;
        uint8_t ln;
        if (wr_rd_u32_leb(&r, &align) || wr_rd_u32_leb(&r, &offs) || wr_rd_u8(&r, &ln))
          return wasm_err_trap;
        V128_POP(vec_tmp);
        v128 vec;
        memcpy(&vec, &vec_tmp, 16);
        uint32_t addr = (uint32_t)pop(&frame).val.i32 + offs;
        int is_store = (sub >= 0x5E);
        switch (sub) {
        case 0x5A:
          if ((size_t)addr + 1 > inst->mem.size)
            return wasm_err_trap;
          vec.u8[ln & 15] = inst->mem.data[addr];
          break;
        case 0x5B:
          if ((size_t)addr + 2 > inst->mem.size)
            return wasm_err_trap;
          memcpy(&vec.u16[ln & 7], inst->mem.data + addr, 2);
          break;
        case 0x5C:
          if ((size_t)addr + 4 > inst->mem.size)
            return wasm_err_trap;
          memcpy(&vec.u32[ln & 3], inst->mem.data + addr, 4);
          break;
        case 0x5D:
          if ((size_t)addr + 8 > inst->mem.size)
            return wasm_err_trap;
          memcpy(&vec.u64[ln & 1], inst->mem.data + addr, 8);
          break;
        case 0x5E:
          if ((size_t)addr + 1 > inst->mem.size)
            return wasm_err_trap;
          inst->mem.data[addr] = vec.u8[ln & 15];
          break;
        case 0x5F:
          if ((size_t)addr + 2 > inst->mem.size)
            return wasm_err_trap;
          memcpy(inst->mem.data + addr, &vec.u16[ln & 7], 2);
          break;
        case 0x60:
          if ((size_t)addr + 4 > inst->mem.size)
            return wasm_err_trap;
          memcpy(inst->mem.data + addr, &vec.u32[ln & 3], 4);
          break;
        case 0x61:
          if ((size_t)addr + 8 > inst->mem.size)
            return wasm_err_trap;
          memcpy(inst->mem.data + addr, &vec.u64[ln & 1], 8);
          break;
        }
        if (!is_store)
          V128_PUSH(vec);
        break;
      }
      /* ---- const / shuffle / swizzle / splat ---- */
      if (sub == 0x0C) {
        wasm_val v = {val_v128};
        if (wr_rd_v128(&r, v.val.v128))
          return wasm_err_trap;
        push(&frame, v);
        break;
      }
      if (sub == 0x0D) { /* i8x16.shuffle */
        uint8_t lanes[16];
        if (wr_rd_v128(&r, lanes))
          return wasm_err_trap;
        V128_POP(b);
        V128_POP(a);
        v128 res;
        uint8_t both[32];
        memcpy(both, &a, 16);
        memcpy(both + 16, &b, 16);
        for (int i = 0; i < 16; i++)
          res.u8[i] = both[lanes[i] & 31];
        V128_PUSH(res);
        break;
      }
      if (sub == 0x0E) { /* i8x16.swizzle */
        V128_POP(idx);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 16; i++)
          r.u8[i] = idx.u8[i] < 16 ? a.u8[idx.u8[i]] : 0;
        V128_PUSH(r);
        break;
      }
      if (sub >= 0x0F && sub <= 0x14) { /* splats */
        wasm_val sv = pop(&frame);
        v128 r;
        switch (sub) {
        case 0x0F:
          for (int i = 0; i < 16; i++)
            r.i8[i] = (int8_t)sv.val.i32;
          break;
        case 0x10:
          for (int i = 0; i < 8; i++)
            r.i16[i] = (int16_t)sv.val.i32;
          break;
        case 0x11:
          for (int i = 0; i < 4; i++)
            r.i32[i] = sv.val.i32;
          break;
        case 0x12:
          for (int i = 0; i < 2; i++)
            r.i64[i] = sv.val.i64;
          break;
        case 0x13:
          for (int i = 0; i < 4; i++)
            r.f32[i] = sv.val.f32;
          break;
        case 0x14:
          for (int i = 0; i < 2; i++)
            r.f64[i] = sv.val.f64;
          break;
        }
        V128_PUSH(r);
        break;
      }
      /* ---- extract/replace lane ---- */
      if (sub >= 0x15 && sub <= 0x22) {
        uint8_t ln;
        if (wr_rd_u8(&r, &ln))
          return wasm_err_trap;
        switch (sub) {
        case 0x15: {
          V128_POP(a);
          wasm_val v = {val_i32};
          v.val.i32 = (int32_t)a.i8[ln & 15];
          push(&frame, v);
          break;
        }
        case 0x16: {
          V128_POP(a);
          wasm_val v = {val_i32};
          v.val.i32 = (int32_t)a.u8[ln & 15];
          push(&frame, v);
          break;
        }
        case 0x17: {
          wasm_val s = pop(&frame);
          V128_POP(a);
          a.i8[ln & 15] = (int8_t)s.val.i32;
          V128_PUSH(a);
          break;
        }
        case 0x18: {
          V128_POP(a);
          wasm_val v = {val_i32};
          v.val.i32 = (int32_t)a.i16[ln & 7];
          push(&frame, v);
          break;
        }
        case 0x19: {
          V128_POP(a);
          wasm_val v = {val_i32};
          v.val.i32 = (int32_t)a.u16[ln & 7];
          push(&frame, v);
          break;
        }
        case 0x1A: {
          wasm_val s = pop(&frame);
          V128_POP(a);
          a.i16[ln & 7] = (int16_t)s.val.i32;
          V128_PUSH(a);
          break;
        }
        case 0x1B: {
          V128_POP(a);
          wasm_val v = {val_i32};
          v.val.i32 = a.i32[ln & 3];
          push(&frame, v);
          break;
        }
        case 0x1C: {
          wasm_val s = pop(&frame);
          V128_POP(a);
          a.i32[ln & 3] = s.val.i32;
          V128_PUSH(a);
          break;
        }
        case 0x1D: {
          V128_POP(a);
          wasm_val v = {val_i64};
          v.val.i64 = a.i64[ln & 1];
          push(&frame, v);
          break;
        }
        case 0x1E: {
          wasm_val s = pop(&frame);
          V128_POP(a);
          a.i64[ln & 1] = s.val.i64;
          V128_PUSH(a);
          break;
        }
        case 0x1F: {
          V128_POP(a);
          wasm_val v = {val_f32};
          v.val.f32 = a.f32[ln & 3];
          push(&frame, v);
          break;
        }
        case 0x20: {
          wasm_val s = pop(&frame);
          V128_POP(a);
          a.f32[ln & 3] = s.val.f32;
          V128_PUSH(a);
          break;
        }
        case 0x21: {
          V128_POP(a);
          wasm_val v = {val_f64};
          v.val.f64 = a.f64[ln & 1];
          push(&frame, v);
          break;
        }
        case 0x22: {
          wasm_val s = pop(&frame);
          V128_POP(a);
          a.f64[ln & 1] = s.val.f64;
          V128_PUSH(a);
          break;
        }
        }
        break;
      }
/* ---- comparisons (0x23-0x52) ---- */
#define VCMP(dt, N, op)                                                        \
  {                                                                            \
    V128_POP(b);                                                               \
    V128_POP(a);                                                               \
    v128 r;                                                                    \
    memset(&r, 0, 16);                                                         \
    for (int i = 0; i < (N); i++)                                              \
      if (a.dt[i] op b.dt[i])                                                  \
        memset(&r.dt[i], 0xFF, sizeof(r.dt[0]));                               \
    V128_PUSH(r);                                                              \
    break;                                                                     \
  }
      switch (sub) {
      case 0x23:
      VCMP(i8, 16, ==) case 0x24:
        VCMP(i8, 16, !=)
      case 0x25:
      VCMP(i8, 16, <) case 0x26:
        VCMP(u8, 16, <)
      case 0x27:
      VCMP(i8, 16, >) case 0x28:
        VCMP(u8, 16, >)
      case 0x29:
      VCMP(i8, 16, <=) case 0x2A:
        VCMP(u8, 16, <=)
      case 0x2B:
      VCMP(i8, 16, >=) case 0x2C:
        VCMP(u8, 16, >=)
      case 0x2D:
      VCMP(i16, 8, ==) case 0x2E:
        VCMP(i16, 8, !=)
      case 0x2F:
      VCMP(i16, 8, <) case 0x30:
        VCMP(u16, 8, <)
      case 0x31:
      VCMP(i16, 8, >) case 0x32:
        VCMP(u16, 8, >)
      case 0x33:
      VCMP(i16, 8, <=) case 0x34:
        VCMP(u16, 8, <=)
      case 0x35:
      VCMP(i16, 8, >=) case 0x36:
        VCMP(u16, 8, >=)
      case 0x37:
      VCMP(i32, 4, ==) case 0x38:
        VCMP(i32, 4, !=)
      case 0x39:
      VCMP(i32, 4, <) case 0x3A:
        VCMP(u32, 4, <)
      case 0x3B:
      VCMP(i32, 4, >) case 0x3C:
        VCMP(u32, 4, >)
      case 0x3D:
      VCMP(i32, 4, <=) case 0x3E:
        VCMP(u32, 4, <=)
      case 0x3F:
      VCMP(i32, 4, >=) case 0x40:
        VCMP(u32, 4, >=)
      case 0x41:
      VCMP(i64, 2, ==) case 0x42:
        VCMP(i64, 2, !=)
      case 0x43:
      VCMP(i64, 2, <) case 0x44:
        VCMP(i64, 2, >)
      case 0x45:
      VCMP(i64, 2, <=) case 0x46:
        VCMP(i64, 2, >=)
      case 0x47:
      VCMP(f32, 4, ==) case 0x48:
        VCMP(f32, 4, !=)
      case 0x49:
      VCMP(f32, 4, <) case 0x4A:
        VCMP(f32, 4, >)
      case 0x4B:
      VCMP(f32, 4, <=) case 0x4C:
        VCMP(f32, 4, >=)
      case 0x4D:
        VCMP(f64, 2, ==)
      case 0x4F:
      VCMP(f64, 2, <) case 0x50:
        VCMP(f64, 2, >)
      case 0x51:
      VCMP(f64, 2, <=) case 0x52:
        VCMP(f64, 2, >=)
      /* bitwise */
      case 0x53: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 16; i++)
          r.u8[i] = ~a.u8[i];
        V128_PUSH(r);
        break;
      }
      case 0x4E: /* LLVM10 draft v128.and (same code as 0x54 below) */
      case 0x54: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 16; i++)
          r.u8[i] = a.u8[i] & b.u8[i];
        V128_PUSH(r);
        break;
      }
      case 0x55: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 16; i++)
          r.u8[i] = a.u8[i] & ~b.u8[i];
        V128_PUSH(r);
        break;
      }
      case 0x56: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 16; i++)
          r.u8[i] = a.u8[i] | b.u8[i];
        V128_PUSH(r);
        break;
      }
      case 0x57: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 16; i++)
          r.u8[i] = a.u8[i] ^ b.u8[i];
        V128_PUSH(r);
        break;
      }
      case 0x58: {
        V128_POP(c);
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 16; i++)
          r.u8[i] = (a.u8[i] & c.u8[i]) | (b.u8[i] & ~c.u8[i]);
        V128_PUSH(r);
        break;
      }
      case 0x59: {
        V128_POP(a);
        int any = 0;
        for (int i = 0; i < 16; i++)
          if (a.u8[i]) {
            any = 1;
            break;
          }
        wasm_val v = {val_i32};
        v.val.i32 = any;
        push(&frame, v);
        break;
      }
      /* float rounding */
      case 0x64: {
        V128_POP(a);
        v128 r;
        r.f32[0] = (float)a.f64[0];
        r.f32[1] = (float)a.f64[1];
        r.f32[2] = r.f32[3] = 0.0f;
        V128_PUSH(r);
        break;
      }
      case 0x65: {
        V128_POP(a);
        v128 r;
        r.f64[0] = (double)a.f32[0];
        r.f64[1] = (double)a.f32[1];
        V128_PUSH(r);
        break;
      }
      case 0x66: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 16; i++)
          r.i8[i] = a.i8[i] < 0 ? -a.i8[i] : a.i8[i];
        V128_PUSH(r);
        break;
      }
      case 0x67: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 16; i++)
          r.i8[i] = -a.i8[i];
        V128_PUSH(r);
        break;
      }
      case 0x68: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 16; i++)
          r.u8[i] = (uint8_t)__builtin_popcount(a.u8[i]);
        V128_PUSH(r);
        break;
      }
      case 0x69: {
        V128_POP(a);
        int all = 1;
        for (int i = 0; i < 16; i++)
          if (!a.i8[i]) {
            all = 0;
            break;
          }
        wasm_val v = {val_i32};
        v.val.i32 = all;
        push(&frame, v);
        break;
      }
      case 0x6A: {
        V128_POP(a);
        int32_t m = 0;
        for (int i = 0; i < 16; i++)
          if (a.i8[i] < 0)
            m |= 1 << i;
        wasm_val v = {val_i32};
        v.val.i32 = m;
        push(&frame, v);
        break;
      }
      case 0x6B: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 8; i++)
          r.i8[i] = SATS8(a.i16[i]);
        for (int i = 0; i < 8; i++)
          r.i8[8 + i] = SATS8(b.i16[i]);
        V128_PUSH(r);
        break;
      }
      case 0x6C: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 8; i++)
          r.u8[i] = SATU8(a.i16[i]);
        for (int i = 0; i < 8; i++)
          r.u8[8 + i] = SATU8(b.i16[i]);
        V128_PUSH(r);
        break;
      }
      case 0x6D: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.f32[i] = ceilf(a.f32[i]);
        V128_PUSH(r);
        break;
      }
      case 0x6E: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.f32[i] = floorf(a.f32[i]);
        V128_PUSH(r);
        break;
      }
      case 0x6F: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.f32[i] = truncf(a.f32[i]);
        V128_PUSH(r);
        break;
      }
      case 0x70: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.f32[i] = nearbyintf(a.f32[i]);
        V128_PUSH(r);
        break;
      }
      case 0x71: {
        wasm_val s = pop(&frame);
        V128_POP(a);
        v128 r;
        int sh = s.val.i32 & 7;
        for (int i = 0; i < 16; i++)
          r.u8[i] = a.u8[i] << sh;
        V128_PUSH(r);
        break;
      }
      case 0x72: {
        wasm_val s = pop(&frame);
        V128_POP(a);
        v128 r;
        int sh = s.val.i32 & 7;
        for (int i = 0; i < 16; i++)
          r.i8[i] = a.i8[i] >> sh;
        V128_PUSH(r);
        break;
      }
      case 0x73: {
        wasm_val s = pop(&frame);
        V128_POP(a);
        v128 r;
        int sh = s.val.i32 & 7;
        for (int i = 0; i < 16; i++)
          r.u8[i] = a.u8[i] >> sh;
        V128_PUSH(r);
        break;
      }
      case 0x74: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 16; i++)
          r.i8[i] = a.i8[i] + b.i8[i];
        V128_PUSH(r);
        break;
      }
      case 0x75: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 16; i++)
          r.i8[i] = SATS8((int32_t)a.i8[i] + (int32_t)b.i8[i]);
        V128_PUSH(r);
        break;
      }
      case 0x76: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 16; i++)
          r.u8[i] = SATU8((int32_t)a.u8[i] + (int32_t)b.u8[i]);
        V128_PUSH(r);
        break;
      }
      case 0x77: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 16; i++)
          r.i8[i] = a.i8[i] - b.i8[i];
        V128_PUSH(r);
        break;
      }
      case 0x78: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 16; i++)
          r.i8[i] = SATS8((int32_t)a.i8[i] - (int32_t)b.i8[i]);
        V128_PUSH(r);
        break;
      }
      case 0x79: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 16; i++)
          r.u8[i] = SATU8((int32_t)a.u8[i] - (int32_t)b.u8[i]);
        V128_PUSH(r);
        break;
      }
      case 0x7A: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.f64[i] = ceil(a.f64[i]);
        V128_PUSH(r);
        break;
      }
      case 0x7B: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.f64[i] = floor(a.f64[i]);
        V128_PUSH(r);
        break;
      }
      case 0x7C: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 16; i++)
          r.i8[i] = a.i8[i] < b.i8[i] ? a.i8[i] : b.i8[i];
        V128_PUSH(r);
        break;
      }
      case 0x7D: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 16; i++)
          r.u8[i] = a.u8[i] < b.u8[i] ? a.u8[i] : b.u8[i];
        V128_PUSH(r);
        break;
      }
      case 0x7E: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 16; i++)
          r.i8[i] = a.i8[i] > b.i8[i] ? a.i8[i] : b.i8[i];
        V128_PUSH(r);
        break;
      }
      case 0x7F: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 16; i++)
          r.u8[i] = a.u8[i] > b.u8[i] ? a.u8[i] : b.u8[i];
        V128_PUSH(r);
        break;
      }
      case 0x80: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.f64[i] = trunc(a.f64[i]);
        V128_PUSH(r);
        break;
      }
      case 0x81: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 16; i++)
          r.u8[i] = ((uint16_t)a.u8[i] + b.u8[i] + 1) >> 1;
        V128_PUSH(r);
        break;
      }
      case 0x82: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 8; i++)
          r.i16[i] = (int16_t)a.i8[2 * i] + (int16_t)a.i8[2 * i + 1];
        V128_PUSH(r);
        break;
      }
      case 0x83: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 8; i++)
          r.u16[i] = (uint16_t)a.u8[2 * i] + (uint16_t)a.u8[2 * i + 1];
        V128_PUSH(r);
        break;
      }
      case 0x84: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.i32[i] = (int32_t)a.i16[2 * i] + (int32_t)a.i16[2 * i + 1];
        V128_PUSH(r);
        break;
      }
      case 0x85: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.u32[i] = (uint32_t)a.u16[2 * i] + (uint32_t)a.u16[2 * i + 1];
        V128_PUSH(r);
        break;
      }
      case 0x86: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 8; i++)
          r.i16[i] = a.i16[i] < 0 ? -a.i16[i] : a.i16[i];
        V128_PUSH(r);
        break;
      }
      case 0x87: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 8; i++)
          r.i16[i] = -a.i16[i];
        V128_PUSH(r);
        break;
      }
      case 0x88: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 8; i++)
          r.i16[i] =
              SATS16(((int32_t)a.i16[i] * (int32_t)b.i16[i] + 0x4000) >> 15);
        V128_PUSH(r);
        break;
      }
      case 0x89: {
        V128_POP(a);
        int all = 1;
        for (int i = 0; i < 8; i++)
          if (!a.i16[i]) {
            all = 0;
            break;
          }
        wasm_val v = {val_i32};
        v.val.i32 = all;
        push(&frame, v);
        break;
      }
      case 0x8A: {
        V128_POP(a);
        int32_t m = 0;
        for (int i = 0; i < 8; i++)
          if (a.i16[i] < 0)
            m |= 1 << i;
        wasm_val v = {val_i32};
        v.val.i32 = m;
        push(&frame, v);
        break;
      }
      case 0x8B: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.i16[i] = SATS16(a.i32[i]);
        for (int i = 0; i < 4; i++)
          r.i16[4 + i] = SATS16(b.i32[i]);
        V128_PUSH(r);
        break;
      }
      case 0x8C: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.u16[i] = SATU16(a.i32[i]);
        for (int i = 0; i < 4; i++)
          r.u16[4 + i] = SATU16(b.i32[i]);
        V128_PUSH(r);
        break;
      }
      case 0x8D: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 8; i++)
          r.i16[i] = (int16_t)a.i8[i];
        V128_PUSH(r);
        break;
      }
      case 0x8E: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 8; i++)
          r.i16[i] = (int16_t)a.i8[8 + i];
        V128_PUSH(r);
        break;
      }
      case 0x8F: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 8; i++)
          r.u16[i] = (uint16_t)a.u8[i];
        V128_PUSH(r);
        break;
      }
      case 0x90: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 8; i++)
          r.u16[i] = (uint16_t)a.u8[8 + i];
        V128_PUSH(r);
        break;
      }
      case 0x91: {
        wasm_val s = pop(&frame);
        V128_POP(a);
        v128 r;
        int sh = s.val.i32 & 15;
        for (int i = 0; i < 8; i++)
          r.u16[i] = a.u16[i] << sh;
        V128_PUSH(r);
        break;
      }
      case 0x92: {
        wasm_val s = pop(&frame);
        V128_POP(a);
        v128 r;
        int sh = s.val.i32 & 15;
        for (int i = 0; i < 8; i++)
          r.i16[i] = a.i16[i] >> sh;
        V128_PUSH(r);
        break;
      }
      case 0x93: {
        wasm_val s = pop(&frame);
        V128_POP(a);
        v128 r;
        int sh = s.val.i32 & 15;
        for (int i = 0; i < 8; i++)
          r.u16[i] = a.u16[i] >> sh;
        V128_PUSH(r);
        break;
      }
      case 0x94: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 8; i++)
          r.i16[i] = a.i16[i] + b.i16[i];
        V128_PUSH(r);
        break;
      }
      case 0x95: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 8; i++)
          r.i16[i] = SATS16((int32_t)a.i16[i] + (int32_t)b.i16[i]);
        V128_PUSH(r);
        break;
      }
      case 0x96: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 8; i++)
          r.u16[i] = SATU16((int32_t)a.u16[i] + (int32_t)b.u16[i]);
        V128_PUSH(r);
        break;
      }
      case 0x97: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 8; i++)
          r.i16[i] = a.i16[i] - b.i16[i];
        V128_PUSH(r);
        break;
      }
      case 0x98: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 8; i++)
          r.i16[i] = SATS16((int32_t)a.i16[i] - (int32_t)b.i16[i]);
        V128_PUSH(r);
        break;
      }
      case 0x99: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 8; i++)
          r.u16[i] = SATU16((int32_t)a.u16[i] - (int32_t)b.u16[i]);
        V128_PUSH(r);
        break;
      }
      case 0x9A: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.f64[i] = nearbyint(a.f64[i]);
        V128_PUSH(r);
        break;
      }
      case 0x9B: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 8; i++)
          r.i16[i] = a.i16[i] * b.i16[i];
        V128_PUSH(r);
        break;
      }
      case 0x9C: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 8; i++)
          r.i16[i] = a.i16[i] < b.i16[i] ? a.i16[i] : b.i16[i];
        V128_PUSH(r);
        break;
      }
      case 0x9D: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 8; i++)
          r.u16[i] = a.u16[i] < b.u16[i] ? a.u16[i] : b.u16[i];
        V128_PUSH(r);
        break;
      }
      case 0x9E: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 8; i++)
          r.i16[i] = a.i16[i] > b.i16[i] ? a.i16[i] : b.i16[i];
        V128_PUSH(r);
        break;
      }
      case 0x9F: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 8; i++)
          r.u16[i] = a.u16[i] > b.u16[i] ? a.u16[i] : b.u16[i];
        V128_PUSH(r);
        break;
      }
      case 0xA1: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 8; i++)
          r.u16[i] = ((uint32_t)a.u16[i] + b.u16[i] + 1) >> 1;
        V128_PUSH(r);
        break;
      }
      case 0xA2: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 8; i++)
          r.i16[i] = (int16_t)a.i8[i] * (int16_t)b.i8[i];
        V128_PUSH(r);
        break;
      }
      case 0xA3: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 8; i++)
          r.i16[i] = (int16_t)a.i8[8 + i] * (int16_t)b.i8[8 + i];
        V128_PUSH(r);
        break;
      }
      case 0xA4: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 8; i++)
          r.u16[i] = (uint16_t)a.u8[i] * (uint16_t)b.u8[i];
        V128_PUSH(r);
        break;
      }
      case 0xA5: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 8; i++)
          r.u16[i] = (uint16_t)a.u8[8 + i] * (uint16_t)b.u8[8 + i];
        V128_PUSH(r);
        break;
      }
      case 0xA6: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.i32[i] = a.i32[i] < 0 ? -a.i32[i] : a.i32[i];
        V128_PUSH(r);
        break;
      }
      case 0xA7: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.i32[i] = -a.i32[i];
        V128_PUSH(r);
        break;
      }
      case 0xA9: {
        V128_POP(a);
        int all = 1;
        for (int i = 0; i < 4; i++)
          if (!a.i32[i]) {
            all = 0;
            break;
          }
        wasm_val v = {val_i32};
        v.val.i32 = all;
        push(&frame, v);
        break;
      }
      case 0xAA: {
        V128_POP(a);
        int32_t m = 0;
        for (int i = 0; i < 4; i++)
          if (a.i32[i] < 0)
            m |= 1 << i;
        wasm_val v = {val_i32};
        v.val.i32 = m;
        push(&frame, v);
        break;
      }
      case 0xAD: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.i32[i] = (int32_t)a.i16[i];
        V128_PUSH(r);
        break;
      }
      case 0xAE: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.i32[i] = (int32_t)a.i16[4 + i];
        V128_PUSH(r);
        break;
      }
      case 0xAF: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.u32[i] = (uint32_t)a.u16[i];
        V128_PUSH(r);
        break;
      }
      case 0xB0: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.u32[i] = (uint32_t)a.u16[4 + i];
        V128_PUSH(r);
        break;
      }
      case 0xB1: {
        wasm_val s = pop(&frame);
        V128_POP(a);
        v128 r;
        int sh = s.val.i32 & 31;
        for (int i = 0; i < 4; i++)
          r.u32[i] = a.u32[i] << sh;
        V128_PUSH(r);
        break;
      }
      case 0xB2: {
        wasm_val s = pop(&frame);
        V128_POP(a);
        v128 r;
        int sh = s.val.i32 & 31;
        for (int i = 0; i < 4; i++)
          r.i32[i] = a.i32[i] >> sh;
        V128_PUSH(r);
        break;
      }
      case 0xB3: {
        wasm_val s = pop(&frame);
        V128_POP(a);
        v128 r;
        int sh = s.val.i32 & 31;
        for (int i = 0; i < 4; i++)
          r.u32[i] = a.u32[i] >> sh;
        V128_PUSH(r);
        break;
      }
      case 0xB4: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.i32[i] = a.i32[i] + b.i32[i];
        V128_PUSH(r);
        break;
      }
      case 0xB5: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.i32[i] = a.i32[i] * b.i32[i];
        V128_PUSH(r);
        break;
      } /* LLVM 10 draft alias for i32x4.mul */
      case 0xB7: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.i32[i] = a.i32[i] - b.i32[i];
        V128_PUSH(r);
        break;
      }
      case 0xBB: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.i32[i] = a.i32[i] < b.i32[i] ? a.i32[i] : b.i32[i];
        V128_PUSH(r);
        break;
      }
      case 0xBC: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.u32[i] = a.u32[i] < b.u32[i] ? a.u32[i] : b.u32[i];
        V128_PUSH(r);
        break;
      }
      case 0xBD: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.i32[i] = a.i32[i] > b.i32[i] ? a.i32[i] : b.i32[i];
        V128_PUSH(r);
        break;
      }
      case 0xBE: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.u32[i] = a.u32[i] > b.u32[i] ? a.u32[i] : b.u32[i];
        V128_PUSH(r);
        break;
      }
      case 0xBF: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.i32[i] = (int32_t)a.i16[2 * i] * (int32_t)b.i16[2 * i] +
                     (int32_t)a.i16[2 * i + 1] * (int32_t)b.i16[2 * i + 1];
        V128_PUSH(r);
        break;
      }
      case 0xC1: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.i32[i] = a.i32[i] * b.i32[i];
        V128_PUSH(r);
        break;
      }
      case 0xC2: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.i32[i] = (int32_t)a.i16[i] * (int32_t)b.i16[i];
        V128_PUSH(r);
        break;
      }
      case 0xC3: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.i32[i] = (int32_t)a.i16[4 + i] * (int32_t)b.i16[4 + i];
        V128_PUSH(r);
        break;
      }
      case 0xC4: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.u32[i] = (uint32_t)a.u16[i] * (uint32_t)b.u16[i];
        V128_PUSH(r);
        break;
      }
      case 0xC5: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.u32[i] = (uint32_t)a.u16[4 + i] * (uint32_t)b.u16[4 + i];
        V128_PUSH(r);
        break;
      }
      case 0xC6: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.i64[i] = a.i64[i] < 0 ? -a.i64[i] : a.i64[i];
        V128_PUSH(r);
        break;
      }
      case 0xC7: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.i64[i] = -a.i64[i];
        V128_PUSH(r);
        break;
      }
      case 0xC9: {
        V128_POP(a);
        int all = 1;
        for (int i = 0; i < 2; i++)
          if (!a.i64[i]) {
            all = 0;
            break;
          }
        wasm_val v = {val_i32};
        v.val.i32 = all;
        push(&frame, v);
        break;
      }
      case 0xCA: {
        V128_POP(a);
        int32_t m = 0;
        for (int i = 0; i < 2; i++)
          if (a.i64[i] < 0)
            m |= 1 << i;
        wasm_val v = {val_i32};
        v.val.i32 = m;
        push(&frame, v);
        break;
      }
      case 0xCD: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.i64[i] = (int64_t)a.i32[i];
        V128_PUSH(r);
        break;
      }
      case 0xCE: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.i64[i] = (int64_t)a.i32[2 + i];
        V128_PUSH(r);
        break;
      }
      case 0xCF: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.u64[i] = (uint64_t)a.u32[i];
        V128_PUSH(r);
        break;
      }
      case 0xD0: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.u64[i] = (uint64_t)a.u32[2 + i];
        V128_PUSH(r);
        break;
      }
      case 0xD1: {
        wasm_val s = pop(&frame);
        V128_POP(a);
        v128 r;
        int sh = s.val.i32 & 63;
        for (int i = 0; i < 2; i++)
          r.u64[i] = a.u64[i] << sh;
        V128_PUSH(r);
        break;
      }
      case 0xD2: {
        wasm_val s = pop(&frame);
        V128_POP(a);
        v128 r;
        int sh = s.val.i32 & 63;
        for (int i = 0; i < 2; i++)
          r.i64[i] = a.i64[i] >> sh;
        V128_PUSH(r);
        break;
      }
      case 0xD3: {
        wasm_val s = pop(&frame);
        V128_POP(a);
        v128 r;
        int sh = s.val.i32 & 63;
        for (int i = 0; i < 2; i++)
          r.u64[i] = a.u64[i] >> sh;
        V128_PUSH(r);
        break;
      }
      case 0xD4: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.i64[i] = a.i64[i] + b.i64[i];
        V128_PUSH(r);
        break;
      }
      case 0xD7: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.i64[i] = a.i64[i] - b.i64[i];
        V128_PUSH(r);
        break;
      }
      case 0xDC: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.i64[i] = a.i64[i] * b.i64[i];
        V128_PUSH(r);
        break;
      }
      case 0xDD: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.i64[i] = (int64_t)a.i32[i] * (int64_t)b.i32[i];
        V128_PUSH(r);
        break;
      }
      case 0xDE: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.i64[i] = (int64_t)a.i32[2 + i] * (int64_t)b.i32[2 + i];
        V128_PUSH(r);
        break;
      }
      case 0xDF: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.u64[i] = (uint64_t)a.u32[i] * (uint64_t)b.u32[i];
        V128_PUSH(r);
        break;
      }
      case 0xE0: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.u64[i] = (uint64_t)a.u32[2 + i] * (uint64_t)b.u32[2 + i];
        V128_PUSH(r);
        break;
      }
      case 0xE1: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.f32[i] = fabsf(a.f32[i]);
        V128_PUSH(r);
        break;
      }
      case 0xE2: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.f32[i] = -a.f32[i];
        V128_PUSH(r);
        break;
      }
      case 0xE4: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.f32[i] = sqrtf(a.f32[i]);
        V128_PUSH(r);
        break;
      }
      case 0xE5: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.f32[i] = a.f32[i] + b.f32[i];
        V128_PUSH(r);
        break;
      }
      case 0xE6: /* LLVM10 draft f32x4.mul; final spec f32x4.sub -- prefer LLVM10 */
      case 0xE7: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.f32[i] = a.f32[i] * b.f32[i];
        V128_PUSH(r);
        break;
      }
      case 0xE8: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.f32[i] = a.f32[i] / b.f32[i];
        V128_PUSH(r);
        break;
      }
      case 0xE9: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.f32[i] = fminf(a.f32[i], b.f32[i]);
        V128_PUSH(r);
        break;
      }
      case 0xEA: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.f32[i] = fmaxf(a.f32[i], b.f32[i]);
        V128_PUSH(r);
        break;
      }
      case 0xEB: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.f32[i] = b.f32[i] < a.f32[i] ? b.f32[i] : a.f32[i];
        V128_PUSH(r);
        break;
      }
      case 0xEC: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.f32[i] = b.f32[i] > a.f32[i] ? b.f32[i] : a.f32[i];
        V128_PUSH(r);
        break;
      }
      case 0xED: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.f64[i] = fabs(a.f64[i]);
        V128_PUSH(r);
        break;
      }
      case 0xEE: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.f64[i] = -a.f64[i];
        V128_PUSH(r);
        break;
      }
      case 0xF0: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.f64[i] = sqrt(a.f64[i]);
        V128_PUSH(r);
        break;
      }
      case 0xF1: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.f64[i] = a.f64[i] + b.f64[i];
        V128_PUSH(r);
        break;
      }
      case 0xF2: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.f64[i] = a.f64[i] - b.f64[i];
        V128_PUSH(r);
        break;
      }
      case 0xF3: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.f64[i] = a.f64[i] * b.f64[i];
        V128_PUSH(r);
        break;
      }
      case 0xF4: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.f64[i] = a.f64[i] / b.f64[i];
        V128_PUSH(r);
        break;
      }
      case 0xF5: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.f64[i] = fmin(a.f64[i], b.f64[i]);
        V128_PUSH(r);
        break;
      }
      case 0xF6: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.f64[i] = fmax(a.f64[i], b.f64[i]);
        V128_PUSH(r);
        break;
      }
      case 0xF7: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.f64[i] = b.f64[i] < a.f64[i] ? b.f64[i] : a.f64[i];
        V128_PUSH(r);
        break;
      }
      case 0xF8: {
        V128_POP(b);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.f64[i] = b.f64[i] > a.f64[i] ? b.f64[i] : a.f64[i];
        V128_PUSH(r);
        break;
      }
      case 0xF9: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++) {
          float f = a.f32[i];
          r.i32[i] = f != f                  ? 0
                     : f >= (float)INT32_MAX ? INT32_MAX
                     : f < (float)INT32_MIN  ? INT32_MIN
                                             : (int32_t)f;
        }
        V128_PUSH(r);
        break;
      }
      case 0xFA: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++) {
          float f = a.f32[i];
          r.u32[i] = f != f || f < 0      ? 0
                     : f >= 4294967296.0f ? UINT32_MAX
                                          : (uint32_t)f;
        }
        V128_PUSH(r);
        break;
      }
      case 0xFB: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.f32[i] = (float)a.i32[i];
        V128_PUSH(r);
        break;
      }
      case 0xFC: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 4; i++)
          r.f32[i] = (float)a.u32[i];
        V128_PUSH(r);
        break;
      }
      case 0xFD: {
        V128_POP(a);
        v128 r;
        memset(&r, 0, 16);
        for (int i = 0; i < 2; i++) {
          double d = a.f64[i];
          r.i32[i] = d != d                   ? 0
                     : d >= (double)INT32_MAX ? INT32_MAX
                     : d < (double)INT32_MIN  ? INT32_MIN
                                              : (int32_t)d;
        }
        V128_PUSH(r);
        break;
      }
      case 0xFE: {
        V128_POP(a);
        v128 r;
        memset(&r, 0, 16);
        for (int i = 0; i < 2; i++) {
          double d = a.f64[i];
          r.u32[i] = d != d || d < 0     ? 0
                     : d >= 4294967296.0 ? UINT32_MAX
                                         : (uint32_t)d;
        }
        V128_PUSH(r);
        break;
      }
      case 0xFF: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.f64[i] = (double)a.i32[i];
        V128_PUSH(r);
        break;
      }
      case 0x100: {
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 2; i++)
          r.f64[i] = (double)a.u32[i];
        V128_PUSH(r);
        break;
      }
      default:
        return wasm_err_invalid;
      }
      break;
    }

    case 0xFE: { /* atomics -- implemented as non-atomic equivalents for single-threaded use */
      uint32_t sub;
      if (wr_rd_u32_leb(&r, &sub))
        return wasm_err_trap;
      /* atomic.fence: no-op, reserved byte */
      if (sub == 3) {
        uint8_t _b;
        if (wr_rd_u8(&r, &_b))
          return wasm_err_trap;
        break;
      }
      /* all other atomics have memarg */
      uint32_t align, offs;
      if (wr_rd_u32_leb(&r, &align) || wr_rd_u32_leb(&r, &offs))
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
      while ((res = scan_to_catch(&sr, &ct)) > 0) {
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
static wasm_err exec_code(wasm_instance* inst, func_def* fn, func_type* ft,
                          wasm_val* args, int argc, wasm_val* results,
                          int resultc) {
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

static wasm_err exec_func(wasm_instance* inst, int func_idx, wasm_val* args,
                          int argc, wasm_val* results, int resultc) {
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

wasm_err wasm_module_load(wasm_module* mod, const uint8_t* bytes, size_t len) {
  memset(mod, 0, sizeof(*mod));
  mod->bytes = bytes;
  mod->bytes_len = len;
  mod->start_func = -1;

  reader r = {bytes, bytes + len};
  uint32_t magic, version;
  if (r.p + 8 > r.end)
    return wasm_err_invalid;
  memcpy(&magic, r.p, 4);
  r.p += 4;
  memcpy(&version, r.p, 4);
  r.p += 4;
  if (magic != WASM_MAGIC || version != WASM_VERSION)
    return wasm_err_invalid;

  while (r.p < r.end) {
    uint8_t id;
    uint32_t sec_len;
    if (wr_rd_u8(&r, &id) || wr_rd_u32_leb(&r, &sec_len))
      return wasm_err_invalid;
    const uint8_t* sec_end = r.p + sec_len;
    if (sec_end > r.end)
      return wasm_err_invalid;
    reader sr = {r.p, sec_end};

    wasm_err err = wasm_ok;
    switch (id) {
    case sec_type:
      err = wr_parse_type_section(mod, &sr);
      break;
    case sec_import:
      err = wr_parse_import_section(mod, &sr);
      break;
    case sec_function:
      err = wr_parse_function_section(mod, &sr);
      break;
    case sec_table:
      err = wr_parse_table_section(mod, &sr);
      break;
    case sec_element:
      err = wr_parse_element_section(NULL, mod, &sr);
      break;
    case sec_tag:
      err = wr_parse_tag_section(mod, &sr);
      break;
    case sec_export:
      err = wr_parse_export_section(mod, &sr);
      break;
    case sec_global:
      err = wr_parse_global_section(mod, &sr);
      break;
    case sec_memory:
      err = wr_parse_memory_section(mod, &sr);
      break;
    case sec_start:
      err = wr_parse_start_section(mod, &sr);
      break;
    case sec_code:
      err = wr_parse_code_section(mod, &sr);
      break;
    case sec_data:
      err = wr_parse_data_section(NULL, mod, &sr);
      break;
    default:
      break;
    }
    if (err)
      return err;
    r.p = sec_end;
  }
  return wasm_ok;
}

wasm_err wasm_instance_init(wasm_instance* inst, wasm_module* mod) {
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

void wasm_instance_free(wasm_instance* inst) {
  for (int _fi = 3; _fi < WASM_WASI_MAX_FDS; _fi++)
    if (inst->wasi_fds[_fi] >= 0)
      WR_CLOSE(inst->wasi_fds[_fi]);
  free(inst->mem.data);
  inst->mem.data = NULL;
  inst->mem.size = 0;
}

wasm_err wasm_instance_call(wasm_instance* inst, int func_idx, wasm_val* args,
                            int argc, wasm_val* results, int resultc) {
  return exec_func(inst, func_idx, args, argc, results, resultc);
}

int wasm_find_export(wasm_module* mod, const char* name, extern_kind kind) {
  for (int i = 0; i < mod->export_count; i++)
    if (mod->exports[i].kind == kind && strcmp(mod->exports[i].name, name) == 0)
      return mod->exports[i].index;
  return -1;
}

void wasm_instance_add_host(wasm_instance* inst, const char* module,
                            const char* name, host_func fn, int type_idx) {
  host_import* hi = &inst->host_imports[inst->host_import_count++];
  strncpy(hi->module, module, 255);
  strncpy(hi->name, name, 255);
  hi->fn = fn;
  hi->type_idx = type_idx;
}

