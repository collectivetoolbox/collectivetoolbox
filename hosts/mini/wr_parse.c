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

int wr_rd_u8(reader* r, uint8_t* out) {
  if (r->p >= r->end)
    return -1;
  *out = *r->p++;
  return 0;
}

int wr_rd_u32_leb(reader* r, uint32_t* out) {
  uint32_t result = 0;
  int shift = 0;
  uint8_t b;
  do {
    if (wr_rd_u8(r, &b))
      return -1;
    result |= (uint32_t)(b & 0x7F) << shift;
    shift += 7;
  } while (b & 0x80);
  *out = result;
  return 0;
}

int wr_rd_i32_leb(reader* r, int32_t* out) {
  int32_t result = 0;
  int shift = 0;
  uint8_t b;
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

int wr_rd_i64_leb(reader* r, int64_t* out) {
  int64_t result = 0;
  int shift = 0;
  uint8_t b;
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

int wr_rd_f32(reader* r, float* out) {
  if (r->p + 4 > r->end)
    return -1;
  uint32_t bits;
  memcpy(&bits, r->p, 4);
  memcpy(out, &bits, 4);
  r->p += 4;
  return 0;
}

int wr_rd_f64(reader* r, double* out) {
  if (r->p + 8 > r->end)
    return -1;
  uint64_t bits;
  memcpy(&bits, r->p, 8);
  memcpy(out, &bits, 8);
  r->p += 8;
  return 0;
}

int wr_rd_v128(reader* r, uint8_t out[16]) {
  if (r->p + 16 > r->end)
    return -1;
  memcpy(out, r->p, 16);
  r->p += 16;
  return 0;
}

int wr_rd_bytes(reader* r, size_t n, const uint8_t** out) {
  if (r->p + n > r->end)
    return -1;
  *out = r->p;
  r->p += n;
  return 0;
}

int wr_rd_name(reader* r, char* buf, size_t bufsz) {
  uint32_t len;
  if (wr_rd_u32_leb(r, &len))
    return -1;
  if (r->p + len > r->end)
    return -1;
  size_t copy = len < bufsz - 1 ? len : bufsz - 1;
  memcpy(buf, r->p, copy);
  buf[copy] = 0;
  r->p += len;
  return 0;
}

int wr_rd_valtype(reader* r, val_type* out) {
  uint8_t b;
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

wasm_err wr_parse_type_section(wasm_module* mod, reader* r) {
  uint32_t count;
  if (wr_rd_u32_leb(r, &count))
    return wasm_err_invalid;
  if (count > WASM_MAX_TYPES)
    return wasm_err_invalid;
  mod->type_count = (int)count;
  for (uint32_t i = 0; i < count; i++) {
    uint8_t tag;
    if (wr_rd_u8(r, &tag) || tag != 0x60)
      return wasm_err_invalid;
    uint32_t pc;
    if (wr_rd_u32_leb(r, &pc))
      return wasm_err_invalid;
    if (pc > WASM_MAX_LOCALS)
      return wasm_err_invalid;
    mod->types[i].param_count = (int)pc;
    for (uint32_t j = 0; j < pc; j++)
      if (wr_rd_valtype(r, &mod->types[i].params[j]))
        return wasm_err_invalid;
    uint32_t rc;
    if (wr_rd_u32_leb(r, &rc))
      return wasm_err_invalid;
    if (rc > 8)
      return wasm_err_invalid;
    mod->types[i].result_count = (int)rc;
    for (uint32_t j = 0; j < rc; j++)
      if (wr_rd_valtype(r, &mod->types[i].results[j]))
        return wasm_err_invalid;
  }
  return wasm_ok;
}

wasm_err wr_parse_import_section(wasm_module* mod, reader* r) {
  uint32_t count;
  if (wr_rd_u32_leb(r, &count))
    return wasm_err_invalid;
  if (count > WASM_MAX_IMPORTS)
    return wasm_err_invalid;
  mod->import_count = (int)count;
  for (uint32_t i = 0; i < count; i++) {
    if (wr_rd_name(r, mod->imports[i].module, sizeof(mod->imports[i].module)))
      return wasm_err_invalid;
    if (wr_rd_name(r, mod->imports[i].name, sizeof(mod->imports[i].name)))
      return wasm_err_invalid;
    uint8_t kind;
    if (wr_rd_u8(r, &kind))
      return wasm_err_invalid;
    mod->imports[i].kind = (extern_kind)kind;
    uint32_t idx;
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

wasm_err wr_parse_function_section(wasm_module* mod, reader* r) {
  uint32_t count;
  if (wr_rd_u32_leb(r, &count))
    return wasm_err_invalid;
  if (mod->import_func_count + count > WASM_MAX_FUNCS)
    return wasm_err_invalid;
  for (uint32_t i = 0; i < count; i++) {
    uint32_t tidx;
    if (wr_rd_u32_leb(r, &tidx))
      return wasm_err_invalid;
    mod->funcs[mod->import_func_count + i].type_idx = (int)tidx;
  }
  mod->func_count = mod->import_func_count + (int)count;
  return wasm_ok;
}

wasm_err wr_parse_export_section(wasm_module* mod, reader* r) {
  uint32_t count;
  if (wr_rd_u32_leb(r, &count))
    return wasm_err_invalid;
  if (count > WASM_MAX_EXPORTS)
    return wasm_err_invalid;
  mod->export_count = (int)count;
  for (uint32_t i = 0; i < count; i++) {
    if (wr_rd_name(r, mod->exports[i].name, sizeof(mod->exports[i].name)))
      return wasm_err_invalid;
    uint8_t kind;
    if (wr_rd_u8(r, &kind))
      return wasm_err_invalid;
    mod->exports[i].kind = (extern_kind)kind;
    uint32_t idx;
    if (wr_rd_u32_leb(r, &idx))
      return wasm_err_invalid;
    mod->exports[i].index = (int)idx;
  }
  return wasm_ok;
}

wasm_err wr_parse_global_section(wasm_module* mod, reader* r) {
  uint32_t count;
  if (wr_rd_u32_leb(r, &count))
    return wasm_err_invalid;
  if (count > WASM_MAX_GLOBALS)
    return wasm_err_invalid;
  mod->global_count = (int)count;
  for (uint32_t i = 0; i < count; i++) {
    if (wr_rd_valtype(r, &mod->globals[i].type))
      return wasm_err_invalid;
    uint8_t mut;
    if (wr_rd_u8(r, &mut))
      return wasm_err_invalid;
    mod->globals[i].mutable = mut;
    uint8_t op;
    if (wr_rd_u8(r, &op))
      return wasm_err_invalid;
    switch (op) {
    case 0x41: {
      int32_t v;
      if (wr_rd_i32_leb(r, &v))
        return wasm_err_invalid;
      mod->globals[i].val.i32 = v;
      break;
    }
    case 0x42: {
      int64_t v;
      if (wr_rd_i64_leb(r, &v))
        return wasm_err_invalid;
      mod->globals[i].val.i64 = v;
      break;
    }
    case 0x43: {
      float v;
      if (wr_rd_f32(r, &v))
        return wasm_err_invalid;
      mod->globals[i].val.f32 = v;
      break;
    }
    case 0x44: {
      double v;
      if (wr_rd_f64(r, &v))
        return wasm_err_invalid;
      mod->globals[i].val.f64 = v;
      break;
    }
    default:
      return wasm_err_invalid;
    }
    uint8_t end;
    if (wr_rd_u8(r, &end) || end != 0x0B)
      return wasm_err_invalid;
  }
  return wasm_ok;
}

wasm_err wr_parse_memory_section(wasm_module* mod, reader* r) {
  uint32_t count;
  if (wr_rd_u32_leb(r, &count))
    return wasm_err_invalid;
  for (uint32_t i = 0; i < count; i++) {
    uint8_t flags;
    uint32_t min;
    if (wr_rd_u8(r, &flags))
      return wasm_err_invalid;
    if (wr_rd_u32_leb(r, &min))
      return wasm_err_invalid;
    /* bit 0: has_max; bit 1: shared (always has max); bit 2: memory64 */
    if (flags & 3) {
      uint32_t max;
      if (wr_rd_u32_leb(r, &max))
        return wasm_err_invalid;
    }
    if (i == 0)
      mod->min_pages = min;
  }
  return wasm_ok;
}

wasm_err wr_parse_table_section(wasm_module* mod, reader* r) {
  uint32_t count;
  if (wr_rd_u32_leb(r, &count))
    return wasm_err_invalid;
  for (uint32_t i = 0; i < count; i++) {
    uint8_t ref_type;
    if (wr_rd_u8(r, &ref_type))
      return wasm_err_invalid;
    uint8_t flags;
    if (wr_rd_u8(r, &flags))
      return wasm_err_invalid;
    uint32_t min;
    if (wr_rd_u32_leb(r, &min))
      return wasm_err_invalid;
    if (flags & 1) {
      uint32_t max;
      if (wr_rd_u32_leb(r, &max))
        return wasm_err_invalid;
    }
    if (i == 0)
      mod->table_min = min;
  }
  return wasm_ok;
}

wasm_err wr_parse_element_section(wasm_instance* inst, wasm_module* mod,
                                      reader* r) {
  uint32_t count;
  if (wr_rd_u32_leb(r, &count))
    return wasm_err_invalid;
  if (!inst && mod)
    mod->elem_seg_count = (int)count;
  for (uint32_t i = 0; i < count; i++) {
    uint32_t flags;
    if (wr_rd_u32_leb(r, &flags))
      return wasm_err_invalid;

    int active = !(flags & 1);
    int has_table_idx = active && (flags & 2);
    int use_exprs = (flags & 4) != 0;

    uint32_t table_idx = 0;
    if (has_table_idx && wr_rd_u32_leb(r, &table_idx))
      return wasm_err_invalid;

    int32_t offset = 0;
    if (active) {
      uint8_t op;
      if (wr_rd_u8(r, &op))
        return wasm_err_invalid;
      if (op == 0x41) {
        if (wr_rd_i32_leb(r, &offset))
          return wasm_err_invalid;
      } else if (op == 0x23) {
        uint32_t gi;
        if (wr_rd_u32_leb(r, &gi))
          return wasm_err_invalid;
        if (inst)
          offset = inst->globals[gi].val.i32;
      } else
        return wasm_err_invalid;
      uint8_t end;
      if (wr_rd_u8(r, &end) || end != 0x0B)
        return wasm_err_invalid;
    }

    if (flags != 0 && flags != 4) {
      uint8_t type_byte;
      if (wr_rd_u8(r, &type_byte))
        return wasm_err_invalid;
    }

    if (!inst && mod && i < WASM_MAX_ELEM_SEGS) {
      mod->elem_segs[i].payload = r->p;
      mod->elem_segs[i].passive = !active;
      mod->elem_segs[i].use_exprs = use_exprs;
    }

    uint32_t num_elems;
    if (wr_rd_u32_leb(r, &num_elems))
      return wasm_err_invalid;

    if (!inst && mod && i < WASM_MAX_ELEM_SEGS)
      mod->elem_segs[i].count = num_elems;

    for (uint32_t j = 0; j < num_elems; j++) {
      int32_t fidx = -1;
      if (use_exprs) {
        uint8_t op;
        if (wr_rd_u8(r, &op))
          return wasm_err_invalid;
        if (op == 0xD2) {
          uint32_t fi;
          if (wr_rd_u32_leb(r, &fi))
            return wasm_err_invalid;
          fidx = (int32_t)fi;
        } else if (op == 0xD0) {
          uint8_t ht;
          if (wr_rd_u8(r, &ht))
            return wasm_err_invalid;
        } else
          return wasm_err_invalid;
        uint8_t end;
        if (wr_rd_u8(r, &end) || end != 0x0B)
          return wasm_err_invalid;
      } else {
        uint32_t fi;
        if (wr_rd_u32_leb(r, &fi))
          return wasm_err_invalid;
        fidx = (int32_t)fi;
      }
      if (active && inst && table_idx == 0) {
        uint32_t ti = (uint32_t)offset + j;
        if (ti < (uint32_t)inst->table_size)
          inst->table[ti] = fidx;
      }
    }
  }
  return wasm_ok;
}

wasm_err wr_parse_start_section(wasm_module* mod, reader* r) {
  uint32_t idx;
  if (wr_rd_u32_leb(r, &idx))
    return wasm_err_invalid;
  mod->start_func = (int)idx;
  mod->has_start = 1;
  return wasm_ok;
}

wasm_err wr_parse_tag_section(wasm_module* mod, reader* r) {
  uint32_t count;
  if (wr_rd_u32_leb(r, &count))
    return wasm_err_invalid;
  if (count > WASM_MAX_TAGS)
    return wasm_err_invalid;
  mod->tag_count = (int)count;
  for (uint32_t i = 0; i < count; i++) {
    uint8_t attr;
    if (wr_rd_u8(r, &attr))
      return wasm_err_invalid;
    uint32_t tidx;
    if (wr_rd_u32_leb(r, &tidx))
      return wasm_err_invalid;
    mod->tag_types[i] = (int)tidx;
  }
  return wasm_ok;
}

wasm_err wr_parse_code_section(wasm_module* mod, reader* r) {
  uint32_t count;
  if (wr_rd_u32_leb(r, &count))
    return wasm_err_invalid;
  for (uint32_t i = 0; i < count; i++) {
    uint32_t body_size;
    if (wr_rd_u32_leb(r, &body_size))
      return wasm_err_invalid;
    const uint8_t* body_start = r->p;
    uint32_t local_decl_count;
    if (wr_rd_u32_leb(r, &local_decl_count))
      return wasm_err_invalid;
    int fi = mod->import_func_count + (int)i;
    func_type* ft = &mod->types[mod->funcs[fi].type_idx];
    int lc = ft->param_count;
    for (int k = 0; k < ft->param_count; k++)
      mod->funcs[fi].locals[k] = ft->params[k];
    for (uint32_t j = 0; j < local_decl_count; j++) {
      uint32_t n;
      val_type vt;
      if (wr_rd_u32_leb(r, &n))
        return wasm_err_invalid;
      if (wr_rd_valtype(r, &vt))
        return wasm_err_invalid;
      for (uint32_t k = 0; k < n; k++) {
        if (lc >= WASM_MAX_LOCALS)
          return wasm_err_invalid;
        mod->funcs[fi].locals[lc++] = vt;
      }
    }
    mod->funcs[fi].local_count = lc;
    mod->funcs[fi].code = r->p;
    size_t header_size = (size_t)(r->p - body_start);
    if (body_size < header_size)
      return wasm_err_invalid;
    mod->funcs[fi].code_len = body_size - header_size;
    r->p = body_start + body_size;
    if (r->p > r->end)
      return wasm_err_invalid;
  }
  return wasm_ok;
}

wasm_err wr_parse_data_section(wasm_instance* inst, wasm_module* mod,
                                   reader* r) {
  uint32_t count;
  if (wr_rd_u32_leb(r, &count))
    return wasm_err_invalid;
  if (count > WASM_MAX_DATA_SEGS)
    return wasm_err_invalid;
  if (!inst)
    mod->data_seg_count = (int)count;
  for (uint32_t i = 0; i < count; i++) {
    uint32_t flags;
    if (wr_rd_u32_leb(r, &flags))
      return wasm_err_invalid;
    int passive = (flags == 1);
    if (flags == 2) {
      uint32_t mi;
      if (wr_rd_u32_leb(r, &mi))
        return wasm_err_invalid;
    }
    int32_t offset = 0;
    if (!passive) {
      uint8_t op;
      if (wr_rd_u8(r, &op))
        return wasm_err_invalid;
      if (op == 0x41) {
        if (wr_rd_i32_leb(r, &offset))
          return wasm_err_invalid;
      } else if (op == 0x23) {
        uint32_t gi;
        if (wr_rd_u32_leb(r, &gi))
          return wasm_err_invalid;
        if (inst)
          offset = inst->globals[gi].val.i32;
      } else {
        return wasm_err_invalid;
      }
      uint8_t end;
      if (wr_rd_u8(r, &end) || end != 0x0B)
        return wasm_err_invalid;
    }
    uint32_t data_len;
    if (wr_rd_u32_leb(r, &data_len))
      return wasm_err_invalid;
    const uint8_t* data;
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

/*
 * wasm_find_export: look up an exported entity by `name` and `kind`
 * (function/table/memory/global); returns its index or -1 if absent.
 */
int wasm_find_export(wasm_module* mod, const char* name, extern_kind kind) {
  for (int i = 0; i < mod->export_count; i++)
    if (mod->exports[i].kind == kind && strcmp(mod->exports[i].name, name) == 0)
      return mod->exports[i].index;
  return -1;
}

/*
 * wasm_instance_add_host: register a host callback `fn` for import
 * `(module, name)` on `inst`.
 */
void wasm_instance_add_host(wasm_instance* inst, const char* module,
                            const char* name, host_func fn, int type_idx) {
  host_import* hi = &inst->host_imports[inst->host_import_count++];
  strncpy(hi->module, module, 255);
  strncpy(hi->name, name, 255);
  hi->fn = fn;
  hi->type_idx = type_idx;
}
