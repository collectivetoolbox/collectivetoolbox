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

/*
 * wr_parse.c -- WebAssembly binary section decoder and module loader.
 *
 * Uses K&R C function definitions and top-of-block variable declarations for
 * portability toward pre-ANSI C compilers, while still relying on wasmrt.h
 * fixed-width types (uint8_t/uint32_t/int64_t/float/double) for full Wasm
 * fidelity on modern hosts.
 */

/*
 * wr_rd_u8: read one unsigned byte from reader `r` into `*out`.
 * Returns 0 on success, -1 if `r` is at end-of-buffer.
 */
int wr_rd_u8(r, out)
reader* r;
uint8_t* out;
{
  if (r->p >= r->end)
    return -1;
  *out = *r->p++;
  return 0;
}

/*
 * wr_rd_u32_leb: decode an unsigned LEB128 32-bit integer from `r` into `*out`.
 * Returns 0 on success, -1 on truncated input.
 */
int wr_rd_u32_leb(r, out)
reader* r;
uint32_t* out;
{
  uint32_t result; /* accumulated decoded value */
  int shift;       /* current bit shift (increments by 7 per byte) */
  uint8_t b;       /* latest byte read */
  result = 0;
  shift = 0;
  do {
    if (wr_rd_u8(r, &b))
      return -1;
    result |= (uint32_t)(b & 0x7F) << shift;
    shift += 7;
  } while (b & 0x80);
  *out = result;
  return 0;
}

/*
 * wr_rd_i32_leb: decode a signed LEB128 32-bit integer from `r` into `*out`,
 * sign-extending when bit 6 (0x40) of the final byte is set.
 */
int wr_rd_i32_leb(r, out)
reader* r;
int32_t* out;
{
  int32_t result; /* accumulated decoded value */
  int shift;      /* current bit shift (increments by 7 per byte) */
  uint8_t b;      /* latest byte read */
  result = 0;
  shift = 0;
  do {
    if (wr_rd_u8(r, &b))
      return -1;
    result |= (int32_t)(b & 0x7F) << shift;
    shift += 7;
  } while (b & 0x80);
  if (shift < 32 && (b & 0x40))
    result |= -(1 << shift);
  *out = result;
  return 0;
}

/*
 * wr_rd_i64_leb: decode a signed LEB128 64-bit integer from `r` into `*out`,
 * sign-extending when bit 6 (0x40) of the final byte is set.
 */
int wr_rd_i64_leb(r, out)
reader* r;
int64_t* out;
{
  int64_t result; /* accumulated decoded value */
  int shift;      /* current bit shift (increments by 7 per byte) */
  uint8_t b;      /* latest byte read */
  result = 0;
  shift = 0;
  do {
    if (wr_rd_u8(r, &b))
      return -1;
    result |= (int64_t)(b & 0x7F) << shift;
    shift += 7;
  } while (b & 0x80);
  if (shift < 64 && (b & 0x40))
    result |= -((int64_t)1 << shift);
  *out = result;
  return 0;
}

/* wr_rd_f32: read a 4-byte IEEE-754 little-endian float from `r` into `*out`. */
int wr_rd_f32(r, out)
reader* r;
float* out;
{
  uint32_t bits; /* raw 32-bit pattern copied to avoid unaligned access */
  if (r->p + 4 > r->end)
    return -1;
  memcpy(&bits, r->p, 4);
  memcpy(out, &bits, 4);
  r->p += 4;
  return 0;
}

/* wr_rd_f64: read an 8-byte IEEE-754 little-endian double from `r` into `*out`. */
int wr_rd_f64(r, out)
reader* r;
double* out;
{
  uint64_t bits; /* raw 64-bit pattern copied to avoid unaligned access */
  if (r->p + 8 > r->end)
    return -1;
  memcpy(&bits, r->p, 8);
  memcpy(out, &bits, 8);
  r->p += 8;
  return 0;
}

/* wr_rd_v128: read a 16-byte SIMD v128 immediate from `r` into `out[0..15]`. */
int wr_rd_v128(r, out)
reader* r;
uint8_t out[16];
{
  if (r->p + 16 > r->end)
    return -1;
  memcpy(out, r->p, 16);
  r->p += 16;
  return 0;
}

/* wr_rd_bytes: advance `r` by `n` bytes and return a pointer to the slice in `*out`. */
int wr_rd_bytes(r, n, out)
reader* r;
size_t n;
const uint8_t** out;
{
  if (r->p + n > r->end)
    return -1;
  *out = r->p;
  r->p += n;
  return 0;
}

/*
 * wr_rd_name: read a length-prefixed UTF-8 Wasm name into NUL-terminated
 * buffer `buf` of capacity `bufsz` (truncating if longer than `bufsz - 1`).
 */
int wr_rd_name(r, buf, bufsz)
reader* r;
char* buf;
size_t bufsz;
{
  uint32_t len; /* encoded byte length of name */
  size_t copy;  /* clamped byte count written to buf */
  if (wr_rd_u32_leb(r, &len))
    return -1;
  if (r->p + len > r->end)
    return -1;
  copy = len < bufsz - 1 ? len : bufsz - 1;
  memcpy(buf, r->p, copy);
  buf[copy] = 0;
  r->p += len;
  return 0;
}

/*
 * wr_rd_valtype: read one Wasm value-type byte and map it to `val_type`
 * (reference types map to `val_i32` in wasm32).
 */
int wr_rd_valtype(r, out)
reader* r;
val_type* out;
{
  uint8_t b; /* raw value-type encoding byte */
  if (wr_rd_u8(r, &b))
    return -1;
  switch (b) {
  case 0x7F:
    *out = val_i32;
    return 0;
  case 0x7E:
    *out = val_i64;
    return 0;
  case 0x7D:
    *out = val_f32;
    return 0;
  case 0x7C:
    *out = val_f64;
    return 0;
  case 0x7B:
    *out = val_v128;
    return 0;
  /* reference types stored as i32 in wasm32 */
  case 0x70:
  case 0x6F:
  case 0x68:
  case 0x67:
  case 0x66:
  case 0x65:
  case 0x64:
  case 0x63:
    *out = val_i32;
    return 0;
  default:
    return -1;
  }
}

/* wr_parse_type_section: decode section 1 (function signatures) into `mod->types`. */
wasm_err wr_parse_type_section(mod, r)
wasm_module* mod;
reader* r;
{
  uint32_t count; /* number of function type entries */
  uint32_t i;     /* type entry loop index */
  uint32_t j;     /* param/result loop index */
  uint8_t tag;    /* must be 0x60 (func type constructor) */
  uint32_t pc;    /* parameter count */
  uint32_t rc;    /* result count */
  if (wr_rd_u32_leb(r, &count))
    return wasm_err_invalid;
  if (count > WASM_MAX_TYPES)
    return wasm_err_invalid;
  mod->type_count = (int)count;
  for (i = 0; i < count; i++) {
    if (wr_rd_u8(r, &tag) || tag != 0x60)
      return wasm_err_invalid;
    if (wr_rd_u32_leb(r, &pc))
      return wasm_err_invalid;
    if (pc > WASM_MAX_LOCALS)
      return wasm_err_invalid;
    mod->types[i].param_count = (int)pc;
    for (j = 0; j < pc; j++)
      if (wr_rd_valtype(r, &mod->types[i].params[j]))
        return wasm_err_invalid;
    if (wr_rd_u32_leb(r, &rc))
      return wasm_err_invalid;
    if (rc > 8)
      return wasm_err_invalid;
    mod->types[i].result_count = (int)rc;
    for (j = 0; j < rc; j++)
      if (wr_rd_valtype(r, &mod->types[i].results[j]))
        return wasm_err_invalid;
  }
  return wasm_ok;
}

/* wr_parse_import_section: decode section 2 (imports) and reserve imported func slots. */
wasm_err wr_parse_import_section(mod, r)
wasm_module* mod;
reader* r;
{
  uint32_t count; /* number of import descriptors */
  uint32_t i;     /* import entry loop index */
  uint8_t kind;   /* extern_kind byte */
  uint32_t idx;   /* type index (for funcs) or descriptor index */
  if (wr_rd_u32_leb(r, &count))
    return wasm_err_invalid;
  if (count > WASM_MAX_IMPORTS)
    return wasm_err_invalid;
  mod->import_count = (int)count;
  for (i = 0; i < count; i++) {
    if (wr_rd_name(r, mod->imports[i].module, sizeof(mod->imports[i].module)))
      return wasm_err_invalid;
    if (wr_rd_name(r, mod->imports[i].name, sizeof(mod->imports[i].name)))
      return wasm_err_invalid;
    if (wr_rd_u8(r, &kind))
      return wasm_err_invalid;
    mod->imports[i].kind = (extern_kind)kind;
    if (wr_rd_u32_leb(r, &idx))
      return wasm_err_invalid;
    mod->imports[i].index = (int)idx;
    if (kind == ext_func) {
      mod->funcs[mod->import_func_count].type_idx = (int)idx;
      mod->import_func_count++;
      mod->func_count++;
    }
  }
  return wasm_ok;
}

/* wr_parse_function_section: decode section 3 (type indices for defined functions). */
wasm_err wr_parse_function_section(mod, r)
wasm_module* mod;
reader* r;
{
  uint32_t count; /* number of defined functions */
  uint32_t i;     /* function loop index */
  uint32_t tidx;  /* function type index */
  if (wr_rd_u32_leb(r, &count))
    return wasm_err_invalid;
  if (mod->import_func_count + count > WASM_MAX_FUNCS)
    return wasm_err_invalid;
  for (i = 0; i < count; i++) {
    if (wr_rd_u32_leb(r, &tidx))
      return wasm_err_invalid;
    mod->funcs[mod->import_func_count + i].type_idx = (int)tidx;
  }
  mod->func_count = mod->import_func_count + (int)count;
  return wasm_ok;
}

/* wr_parse_export_section: decode section 7 (exported funcs/tables/mems/globals). */
wasm_err wr_parse_export_section(mod, r)
wasm_module* mod;
reader* r;
{
  uint32_t count; /* number of export entries */
  uint32_t i;     /* export loop index */
  uint8_t kind;   /* extern_kind byte */
  uint32_t idx;   /* exported entity index */
  if (wr_rd_u32_leb(r, &count))
    return wasm_err_invalid;
  if (count > WASM_MAX_EXPORTS)
    return wasm_err_invalid;
  mod->export_count = (int)count;
  for (i = 0; i < count; i++) {
    if (wr_rd_name(r, mod->exports[i].name, sizeof(mod->exports[i].name)))
      return wasm_err_invalid;
    if (wr_rd_u8(r, &kind))
      return wasm_err_invalid;
    mod->exports[i].kind = (extern_kind)kind;
    if (wr_rd_u32_leb(r, &idx))
      return wasm_err_invalid;
    mod->exports[i].index = (int)idx;
  }
  return wasm_ok;
}

/* wr_parse_global_section: decode section 6 (globals and constant init exprs). */
wasm_err wr_parse_global_section(mod, r)
wasm_module* mod;
reader* r;
{
  uint32_t count; /* number of global definitions */
  uint32_t i;     /* global loop index */
  uint8_t mut;    /* mutability flag (0 = const, 1 = var) */
  uint8_t op;     /* constant init opcode (i32/i64/f32/f64.const) */
  uint8_t end;    /* terminating 0x0B end opcode */
  int32_t v32;    /* i32.const immediate */
  int64_t v64;    /* i64.const immediate */
  float vf32;     /* f32.const immediate */
  double vf64;    /* f64.const immediate */
  if (wr_rd_u32_leb(r, &count))
    return wasm_err_invalid;
  if (count > WASM_MAX_GLOBALS)
    return wasm_err_invalid;
  mod->global_count = (int)count;
  for (i = 0; i < count; i++) {
    if (wr_rd_valtype(r, &mod->globals[i].type))
      return wasm_err_invalid;
    if (wr_rd_u8(r, &mut))
      return wasm_err_invalid;
    mod->globals[i].mutable = mut;
    if (wr_rd_u8(r, &op))
      return wasm_err_invalid;
    switch (op) {
    case 0x41:
      if (wr_rd_i32_leb(r, &v32))
        return wasm_err_invalid;
      mod->globals[i].val.i32 = v32;
      break;
    case 0x42:
      if (wr_rd_i64_leb(r, &v64))
        return wasm_err_invalid;
      mod->globals[i].val.i64 = v64;
      break;
    case 0x43:
      if (wr_rd_f32(r, &vf32))
        return wasm_err_invalid;
      mod->globals[i].val.f32 = vf32;
      break;
    case 0x44:
      if (wr_rd_f64(r, &vf64))
        return wasm_err_invalid;
      mod->globals[i].val.f64 = vf64;
      break;
    default:
      return wasm_err_invalid;
    }
    if (wr_rd_u8(r, &end) || end != 0x0B)
      return wasm_err_invalid;
  }
  return wasm_ok;
}

/* wr_parse_memory_section: decode section 5 (linear memory limits). */
wasm_err wr_parse_memory_section(mod, r)
wasm_module* mod;
reader* r;
{
  uint32_t count; /* number of memory descriptors */
  uint32_t i;     /* memory loop index */
  uint8_t flags;  /* bit 0: has_max; bit 1: shared; bit 2: memory64 */
  uint32_t min;   /* minimum page count */
  uint32_t max;   /* optional maximum page count (skipped) */
  if (wr_rd_u32_leb(r, &count))
    return wasm_err_invalid;
  for (i = 0; i < count; i++) {
    if (wr_rd_u8(r, &flags))
      return wasm_err_invalid;
    if (wr_rd_u32_leb(r, &min))
      return wasm_err_invalid;
    /* bit 0: has_max; bit 1: shared (always has max); bit 2: memory64 */
    if (flags & 3) {
      if (wr_rd_u32_leb(r, &max))
        return wasm_err_invalid;
    }
    if (i == 0)
      mod->min_pages = min;
  }
  return wasm_ok;
}

/* wr_parse_table_section: decode section 4 (indirect-call table limits). */
wasm_err wr_parse_table_section(mod, r)
wasm_module* mod;
reader* r;
{
  uint32_t count;   /* number of table descriptors */
  uint32_t i;       /* table loop index */
  uint8_t ref_type; /* element reference type byte */
  uint8_t flags;    /* limits flags (bit 0 = has_max) */
  uint32_t min;     /* minimum table length */
  uint32_t max;     /* optional maximum table length (skipped) */
  if (wr_rd_u32_leb(r, &count))
    return wasm_err_invalid;
  for (i = 0; i < count; i++) {
    if (wr_rd_u8(r, &ref_type))
      return wasm_err_invalid;
    if (wr_rd_u8(r, &flags))
      return wasm_err_invalid;
    if (wr_rd_u32_leb(r, &min))
      return wasm_err_invalid;
    if (flags & 1) {
      if (wr_rd_u32_leb(r, &max))
        return wasm_err_invalid;
    }
    if (i == 0)
      mod->table_min = min;
  }
  return wasm_ok;
}

/*
 * wr_parse_element_section: decode section 9 (element segments). When `inst`
 * is NULL, records passive/expression segment metadata into `mod->elem_segs`.
 * When `inst` is non-NULL, populates active table entries in `inst->table`.
 */
wasm_err wr_parse_element_section(inst, mod, r)
wasm_instance* inst;
wasm_module* mod;
reader* r;
{
  uint32_t count;     /* number of element segments */
  uint32_t i;         /* segment loop index */
  uint32_t j;         /* element loop index */
  uint32_t flags;     /* segment encoding flags */
  int active;         /* 1 if active (initialized at instantiation) */
  int has_table_idx;  /* 1 if explicit table index follows flags */
  int use_exprs;      /* 1 if elements are init exprs rather than func indices */
  uint32_t table_idx; /* target table index (default 0) */
  int32_t offset;     /* evaluated base offset into table */
  uint8_t op;         /* init expr opcode */
  uint32_t gi;        /* global index for global.get offset */
  uint8_t end;        /* terminating 0x0B end opcode */
  uint8_t type_byte;  /* optional elemkind / reftype byte */
  uint32_t num_elems; /* number of elements in segment */
  int32_t fidx;       /* decoded function index (-1 for ref.null) */
  uint32_t fi;        /* unsigned func index immediate */
  uint8_t ht;         /* ref.null heap type byte */
  uint32_t ti;        /* destination index inside inst->table */
  if (wr_rd_u32_leb(r, &count))
    return wasm_err_invalid;
  if (!inst && mod)
    mod->elem_seg_count = (int)count;
  for (i = 0; i < count; i++) {
    if (wr_rd_u32_leb(r, &flags))
      return wasm_err_invalid;

    active = !(flags & 1);
    has_table_idx = active && (flags & 2);
    use_exprs = (flags & 4) != 0;

    table_idx = 0;
    if (has_table_idx && wr_rd_u32_leb(r, &table_idx))
      return wasm_err_invalid;

    offset = 0;
    if (active) {
      if (wr_rd_u8(r, &op))
        return wasm_err_invalid;
      if (op == 0x41) {
        if (wr_rd_i32_leb(r, &offset))
          return wasm_err_invalid;
      } else if (op == 0x23) {
        if (wr_rd_u32_leb(r, &gi))
          return wasm_err_invalid;
        if (inst)
          offset = inst->globals[gi].val.i32;
      } else
        return wasm_err_invalid;
      if (wr_rd_u8(r, &end) || end != 0x0B)
        return wasm_err_invalid;
    }

    if (flags != 0 && flags != 4) {
      if (wr_rd_u8(r, &type_byte))
        return wasm_err_invalid;
    }

    if (!inst && mod && i < WASM_MAX_ELEM_SEGS) {
      mod->elem_segs[i].payload = r->p;
      mod->elem_segs[i].passive = !active;
      mod->elem_segs[i].use_exprs = use_exprs;
    }

    if (wr_rd_u32_leb(r, &num_elems))
      return wasm_err_invalid;

    if (!inst && mod && i < WASM_MAX_ELEM_SEGS)
      mod->elem_segs[i].count = num_elems;

    for (j = 0; j < num_elems; j++) {
      fidx = -1;
      if (use_exprs) {
        if (wr_rd_u8(r, &op))
          return wasm_err_invalid;
        if (op == 0xD2) {
          if (wr_rd_u32_leb(r, &fi))
            return wasm_err_invalid;
          fidx = (int32_t)fi;
        } else if (op == 0xD0) {
          if (wr_rd_u8(r, &ht))
            return wasm_err_invalid;
        } else
          return wasm_err_invalid;
        if (wr_rd_u8(r, &end) || end != 0x0B)
          return wasm_err_invalid;
      } else {
        if (wr_rd_u32_leb(r, &fi))
          return wasm_err_invalid;
        fidx = (int32_t)fi;
      }
      if (active && inst && table_idx == 0) {
        ti = (uint32_t)offset + j;
        if (ti < (uint32_t)inst->table_size)
          inst->table[ti] = fidx;
      }
    }
  }
  return wasm_ok;
}

/* wr_parse_start_section: decode section 8 (optional start function index). */
wasm_err wr_parse_start_section(mod, r)
wasm_module* mod;
reader* r;
{
  uint32_t idx; /* start function index */
  if (wr_rd_u32_leb(r, &idx))
    return wasm_err_invalid;
  mod->start_func = (int)idx;
  mod->has_start = 1;
  return wasm_ok;
}

/* wr_parse_tag_section: decode section 13 (exception-handling tag types). */
wasm_err wr_parse_tag_section(mod, r)
wasm_module* mod;
reader* r;
{
  uint32_t count; /* number of tags */
  uint32_t i;     /* tag loop index */
  uint8_t attr;   /* tag attribute byte (reserved) */
  uint32_t tidx;  /* function type index describing tag payload */
  if (wr_rd_u32_leb(r, &count))
    return wasm_err_invalid;
  if (count > WASM_MAX_TAGS)
    return wasm_err_invalid;
  mod->tag_count = (int)count;
  for (i = 0; i < count; i++) {
    if (wr_rd_u8(r, &attr))
      return wasm_err_invalid;
    if (wr_rd_u32_leb(r, &tidx))
      return wasm_err_invalid;
    mod->tag_types[i] = (int)tidx;
  }
  return wasm_ok;
}

/* wr_parse_code_section: decode section 10 (local decls and code slice pointers). */
wasm_err wr_parse_code_section(mod, r)
wasm_module* mod;
reader* r;
{
  uint32_t count;            /* number of function bodies */
  uint32_t i;                /* body loop index */
  uint32_t body_size;        /* encoded body byte length */
  const uint8_t* body_start; /* pointer to start of body payload */
  uint32_t local_decl_count; /* number of (repeat, valtype) local groups */
  int fi;                    /* global function index (after imports) */
  func_type* ft;             /* function signature */
  int lc;                    /* running local count */
  int k;                     /* param copy loop index */
  uint32_t j;                /* local-group loop index */
  uint32_t uk;               /* local repeat loop index */
  uint32_t n;                /* repeat count in local group */
  val_type vt;               /* value type of local group */
  size_t header_size;        /* byte length of local declarations header */
  if (wr_rd_u32_leb(r, &count))
    return wasm_err_invalid;
  for (i = 0; i < count; i++) {
    if (wr_rd_u32_leb(r, &body_size))
      return wasm_err_invalid;
    body_start = r->p;
    if (wr_rd_u32_leb(r, &local_decl_count))
      return wasm_err_invalid;
    fi = mod->import_func_count + (int)i;
    ft = &mod->types[mod->funcs[fi].type_idx];
    lc = ft->param_count;
    for (k = 0; k < ft->param_count; k++)
      mod->funcs[fi].locals[k] = ft->params[k];
    for (j = 0; j < local_decl_count; j++) {
      if (wr_rd_u32_leb(r, &n))
        return wasm_err_invalid;
      if (wr_rd_valtype(r, &vt))
        return wasm_err_invalid;
      for (uk = 0; uk < n; uk++) {
        if (lc >= WASM_MAX_LOCALS)
          return wasm_err_invalid;
        mod->funcs[fi].locals[lc++] = vt;
      }
    }
    mod->funcs[fi].local_count = lc;
    mod->funcs[fi].code = r->p;
    header_size = (size_t)(r->p - body_start);
    if (body_size < header_size)
      return wasm_err_invalid;
    mod->funcs[fi].code_len = body_size - header_size;
    r->p = body_start + body_size;
    if (r->p > r->end)
      return wasm_err_invalid;
  }
  return wasm_ok;
}

/*
 * wr_parse_data_section: decode section 11 (data segments). When `inst` is
 * NULL, stores slice metadata in `mod->data_segs`. When `inst` is non-NULL,
 * copies active segments into `inst->mem.data`.
 */
wasm_err wr_parse_data_section(inst, mod, r)
wasm_instance* inst;
wasm_module* mod;
reader* r;
{
  uint32_t count;      /* number of data segments */
  uint32_t i;          /* segment loop index */
  uint32_t flags;      /* 0=active mem0, 1=passive, 2=active explicit mem */
  int passive;         /* 1 if passive segment */
  uint32_t mi;         /* explicit memory index for flags==2 */
  int32_t offset;      /* linear-memory destination offset */
  uint8_t op;          /* offset init expr opcode */
  uint32_t gi;         /* global index for global.get offset */
  uint8_t end;         /* terminating 0x0B end opcode */
  uint32_t data_len;   /* byte length of segment payload */
  const uint8_t* data; /* pointer to segment payload bytes */
  if (wr_rd_u32_leb(r, &count))
    return wasm_err_invalid;
  if (count > WASM_MAX_DATA_SEGS)
    return wasm_err_invalid;
  if (!inst)
    mod->data_seg_count = (int)count;
  for (i = 0; i < count; i++) {
    if (wr_rd_u32_leb(r, &flags))
      return wasm_err_invalid;
    passive = (flags == 1);
    if (flags == 2) {
      if (wr_rd_u32_leb(r, &mi))
        return wasm_err_invalid;
    }
    offset = 0;
    if (!passive) {
      if (wr_rd_u8(r, &op))
        return wasm_err_invalid;
      if (op == 0x41) {
        if (wr_rd_i32_leb(r, &offset))
          return wasm_err_invalid;
      } else if (op == 0x23) {
        if (wr_rd_u32_leb(r, &gi))
          return wasm_err_invalid;
        if (inst)
          offset = inst->globals[gi].val.i32;
      } else {
        return wasm_err_invalid;
      }
      if (wr_rd_u8(r, &end) || end != 0x0B)
        return wasm_err_invalid;
    }
    if (wr_rd_u32_leb(r, &data_len))
      return wasm_err_invalid;
    if (wr_rd_bytes(r, data_len, &data))
      return wasm_err_invalid;
    if (!inst) {
      mod->data_segs[i].data = data;
      mod->data_segs[i].size = data_len;
      mod->data_segs[i].passive = passive;
    } else if (!passive) {
      if ((size_t)offset + data_len > inst->mem.size)
        return wasm_err_trap;
      memcpy(inst->mem.data + offset, data, data_len);
    }
  }
  return wasm_ok;
}

/*
 * wasm_module_load: validate magic/version header and parse all sections of a
 * binary Wasm module buffer into `mod`.
 */
wasm_err wasm_module_load(mod, bytes, len)
wasm_module* mod;
const uint8_t* bytes;
size_t len;
{
  reader r;              /* top-level module cursor */
  reader sr;             /* sub-reader bounded to current section */
  uint32_t magic;        /* 4-byte Wasm magic (\0asm) */
  uint32_t version;      /* 4-byte Wasm version (1) */
  uint8_t id;            /* section id byte */
  uint32_t sec_len;      /* section byte length */
  const uint8_t* sec_end;/* end pointer of current section */
  wasm_err err;          /* section parser error code */

  memset(mod, 0, sizeof(*mod));
  mod->bytes = bytes;
  mod->bytes_len = len;
  mod->start_func = -1;

  r.p = bytes;
  r.end = bytes + len;
  if (r.p + 8 > r.end)
    return wasm_err_invalid;
  memcpy(&magic, r.p, 4);
  r.p += 4;
  memcpy(&version, r.p, 4);
  r.p += 4;
  if (magic != WASM_MAGIC || version != WASM_VERSION)
    return wasm_err_invalid;

  while (r.p < r.end) {
    if (wr_rd_u8(&r, &id) || wr_rd_u32_leb(&r, &sec_len))
      return wasm_err_invalid;
    sec_end = r.p + sec_len;
    if (sec_end > r.end)
      return wasm_err_invalid;
    sr.p = r.p;
    sr.end = sec_end;

    err = wasm_ok;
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

/*
 * wasm_find_export: look up an exported entity by `name` and `kind`
 * (function/table/memory/global); returns its index or -1 if absent.
 */
int wasm_find_export(mod, name, kind)
wasm_module* mod;
const char* name;
extern_kind kind;
{
  int i; /* export loop index */
  for (i = 0; i < mod->export_count; i++)
    if (mod->exports[i].kind == kind && strcmp(mod->exports[i].name, name) == 0)
      return mod->exports[i].index;
  return -1;
}

/*
 * wasm_instance_add_host: register a host callback `fn` for import
 * `(module, name)` on `inst`.
 */
void wasm_instance_add_host(inst, module, name, fn, type_idx)
wasm_instance* inst;
const char* module;
const char* name;
host_func fn;
int type_idx;
{
  host_import* hi; /* next free host import slot */
  hi = &inst->host_imports[inst->host_import_count++];
  strncpy(hi->module, module, 255);
  strncpy(hi->name, name, 255);
  hi->fn = fn;
  hi->type_idx = type_idx;
}
