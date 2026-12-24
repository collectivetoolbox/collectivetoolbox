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
  memcpy(&n, pop(frame).val.v128, 16)
#define V128_PUSH(r)                                                           \
  do {                                                                         \
    wasm_val _v = {val_v128};                                                  \
    memcpy(_v.val.v128, &(r), 16);                                             \
    push(frame, _v);                                                          \
  } while (0)
#define SATS8(x) ((x) > 127 ? 127 : ((x) < -128 ? -128 : (int8_t)(x)))
#define SATU8(x) ((x) > 255 ? 255 : ((x) < 0 ? 0 : (uint8_t)(x)))
#define SATS16(x) ((x) > 32767 ? 32767 : ((x) < -32768 ? -32768 : (int16_t)(x)))
#define SATU16(x) ((x) > 65535 ? 65535 : ((x) < 0 ? 0 : (uint16_t)(x)))

/* wr_spush: push SIMD/scalar value `v` onto operand stack of frame `f`. */
static void wr_spush(f, v)
exec_frame* f;
wasm_val v;
{
  f->stack[f->sp++] = v;
}

/* wr_spop: pop and return the top value from operand stack of frame `f`. */
static wasm_val wr_spop(f)
exec_frame* f;
{
  return f->stack[--f->sp];
}
#define push wr_spush
#define pop wr_spop

/*
 * wr_exec_simd: execute a 0xFD-prefixed WebAssembly SIMD (v128) instruction
 * against `inst`, reading the sub-opcode and immediates from `r` and
 * manipulating operands on `frame`.
 */
wasm_err wr_exec_simd(inst, r, frame)
wasm_instance* inst;
reader* r;
exec_frame* frame;
{
      uint32_t sub;
      if (wr_rd_u32_leb(r, &sub))
        return wasm_err_trap;
      /* ---- memory ---- */
      if (sub <= 0x0B || sub == 0x62 || sub == 0x63) {
        uint32_t align, offs;
        if (wr_rd_u32_leb(r, &align) || wr_rd_u32_leb(r, &offs))
          return wasm_err_trap;
        int is_store = (sub == 0x0B);
        v128 sv;
        memset(&sv, 0, 16);
        if (is_store) {
          V128_POP(sv_tmp);
          memcpy(&sv, &sv_tmp, 16);
        }
        uint32_t addr = (uint32_t)pop(frame).val.i32 + offs;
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
        return wasm_ok;
      }
      /* ---- load/store lane: stack is [addr, vec] with vec on top ---- */
      if (sub >= 0x5A && sub <= 0x61) {
        uint32_t align, offs;
        uint8_t ln;
        if (wr_rd_u32_leb(r, &align) || wr_rd_u32_leb(r, &offs) || wr_rd_u8(r, &ln))
          return wasm_err_trap;
        V128_POP(vec_tmp);
        v128 vec;
        memcpy(&vec, &vec_tmp, 16);
        uint32_t addr = (uint32_t)pop(frame).val.i32 + offs;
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
        return wasm_ok;
      }
      /* ---- const / shuffle / swizzle / splat ---- */
      if (sub == 0x0C) {
        wasm_val v = {val_v128};
        if (wr_rd_v128(r, v.val.v128))
          return wasm_err_trap;
        push(frame, v);
        return wasm_ok;
      }
      if (sub == 0x0D) { /* i8x16.shuffle */
        uint8_t lanes[16];
        if (wr_rd_v128(r, lanes))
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
        return wasm_ok;
      }
      if (sub == 0x0E) { /* i8x16.swizzle */
        V128_POP(idx);
        V128_POP(a);
        v128 r;
        for (int i = 0; i < 16; i++)
          r.u8[i] = idx.u8[i] < 16 ? a.u8[idx.u8[i]] : 0;
        V128_PUSH(r);
        return wasm_ok;
      }
      if (sub >= 0x0F && sub <= 0x14) { /* splats */
        wasm_val sv = pop(frame);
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
        return wasm_ok;
      }
      /* ---- extract/replace lane ---- */
      if (sub >= 0x15 && sub <= 0x22) {
        uint8_t ln;
        if (wr_rd_u8(r, &ln))
          return wasm_err_trap;
        switch (sub) {
        case 0x15: {
          V128_POP(a);
          wasm_val v = {val_i32};
          v.val.i32 = (int32_t)a.i8[ln & 15];
          push(frame, v);
          break;
        }
        case 0x16: {
          V128_POP(a);
          wasm_val v = {val_i32};
          v.val.i32 = (int32_t)a.u8[ln & 15];
          push(frame, v);
          break;
        }
        case 0x17: {
          wasm_val s = pop(frame);
          V128_POP(a);
          a.i8[ln & 15] = (int8_t)s.val.i32;
          V128_PUSH(a);
          break;
        }
        case 0x18: {
          V128_POP(a);
          wasm_val v = {val_i32};
          v.val.i32 = (int32_t)a.i16[ln & 7];
          push(frame, v);
          break;
        }
        case 0x19: {
          V128_POP(a);
          wasm_val v = {val_i32};
          v.val.i32 = (int32_t)a.u16[ln & 7];
          push(frame, v);
          break;
        }
        case 0x1A: {
          wasm_val s = pop(frame);
          V128_POP(a);
          a.i16[ln & 7] = (int16_t)s.val.i32;
          V128_PUSH(a);
          break;
        }
        case 0x1B: {
          V128_POP(a);
          wasm_val v = {val_i32};
          v.val.i32 = a.i32[ln & 3];
          push(frame, v);
          break;
        }
        case 0x1C: {
          wasm_val s = pop(frame);
          V128_POP(a);
          a.i32[ln & 3] = s.val.i32;
          V128_PUSH(a);
          break;
        }
        case 0x1D: {
          V128_POP(a);
          wasm_val v = {val_i64};
          v.val.i64 = a.i64[ln & 1];
          push(frame, v);
          break;
        }
        case 0x1E: {
          wasm_val s = pop(frame);
          V128_POP(a);
          a.i64[ln & 1] = s.val.i64;
          V128_PUSH(a);
          break;
        }
        case 0x1F: {
          V128_POP(a);
          wasm_val v = {val_f32};
          v.val.f32 = a.f32[ln & 3];
          push(frame, v);
          break;
        }
        case 0x20: {
          wasm_val s = pop(frame);
          V128_POP(a);
          a.f32[ln & 3] = s.val.f32;
          V128_PUSH(a);
          break;
        }
        case 0x21: {
          V128_POP(a);
          wasm_val v = {val_f64};
          v.val.f64 = a.f64[ln & 1];
          push(frame, v);
          break;
        }
        case 0x22: {
          wasm_val s = pop(frame);
          V128_POP(a);
          a.f64[ln & 1] = s.val.f64;
          V128_PUSH(a);
          break;
        }
        }
        return wasm_ok;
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
        push(frame, v);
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
        push(frame, v);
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
        push(frame, v);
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
        wasm_val s = pop(frame);
        V128_POP(a);
        v128 r;
        int sh = s.val.i32 & 7;
        for (int i = 0; i < 16; i++)
          r.u8[i] = a.u8[i] << sh;
        V128_PUSH(r);
        break;
      }
      case 0x72: {
        wasm_val s = pop(frame);
        V128_POP(a);
        v128 r;
        int sh = s.val.i32 & 7;
        for (int i = 0; i < 16; i++)
          r.i8[i] = a.i8[i] >> sh;
        V128_PUSH(r);
        break;
      }
      case 0x73: {
        wasm_val s = pop(frame);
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
        push(frame, v);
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
        push(frame, v);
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
        wasm_val s = pop(frame);
        V128_POP(a);
        v128 r;
        int sh = s.val.i32 & 15;
        for (int i = 0; i < 8; i++)
          r.u16[i] = a.u16[i] << sh;
        V128_PUSH(r);
        break;
      }
      case 0x92: {
        wasm_val s = pop(frame);
        V128_POP(a);
        v128 r;
        int sh = s.val.i32 & 15;
        for (int i = 0; i < 8; i++)
          r.i16[i] = a.i16[i] >> sh;
        V128_PUSH(r);
        break;
      }
      case 0x93: {
        wasm_val s = pop(frame);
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
        push(frame, v);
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
        push(frame, v);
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
        wasm_val s = pop(frame);
        V128_POP(a);
        v128 r;
        int sh = s.val.i32 & 31;
        for (int i = 0; i < 4; i++)
          r.u32[i] = a.u32[i] << sh;
        V128_PUSH(r);
        break;
      }
      case 0xB2: {
        wasm_val s = pop(frame);
        V128_POP(a);
        v128 r;
        int sh = s.val.i32 & 31;
        for (int i = 0; i < 4; i++)
          r.i32[i] = a.i32[i] >> sh;
        V128_PUSH(r);
        break;
      }
      case 0xB3: {
        wasm_val s = pop(frame);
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
        push(frame, v);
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
        push(frame, v);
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
        wasm_val s = pop(frame);
        V128_POP(a);
        v128 r;
        int sh = s.val.i32 & 63;
        for (int i = 0; i < 2; i++)
          r.u64[i] = a.u64[i] << sh;
        V128_PUSH(r);
        break;
      }
      case 0xD2: {
        wasm_val s = pop(frame);
        V128_POP(a);
        v128 r;
        int sh = s.val.i32 & 63;
        for (int i = 0; i < 2; i++)
          r.i64[i] = a.i64[i] >> sh;
        V128_PUSH(r);
        break;
      }
      case 0xD3: {
        wasm_val s = pop(frame);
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
      return wasm_ok;

  return wasm_ok;
}
