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

#ifndef WASMRT_H
#define WASMRT_H

#define WASMRT_VERSION_MAJOR 1
#define WASMRT_VERSION_MINOR 0
#define WASMRT_VERSION_PATCH 0

#include <stdint.h>
#include <stddef.h>
#include <stdio.h>

#define WASM_MAGIC 0x6D736100
#define WASM_VERSION 1
#define WASM_MAX_LOCALS 4096
#define WASM_MAX_STACK 4096
#define WASM_MAX_FUNCS 2048
#define WASM_MAX_TYPES 1024
#define WASM_MAX_EXPORTS 4096
#define WASM_MAX_IMPORTS 256
#define WASM_MAX_GLOBALS 2048
#define WASM_MAX_MEMORY ((size_t)2048 * 1024 * 1024)
#define WASM_PAGE_SIZE 65536
#define WASM_MAX_DATA_SEGS 64
#define WASM_MAX_ELEM_SEGS 64
#define WASM_MAX_TABLE 1024
#define WASM_MAX_TAGS 64
#define WASM_WASI_MAX_FDS 64

typedef enum {
  val_i32 = 0x7F,
  val_i64 = 0x7E,
  val_f32 = 0x7D,
  val_f64 = 0x7C,
  val_v128 = 0x7B,
} val_type;

typedef enum {
  sec_custom = 0,
  sec_type = 1,
  sec_import = 2,
  sec_function = 3,
  sec_table = 4,
  sec_memory = 5,
  sec_global = 6,
  sec_export = 7,
  sec_start = 8,
  sec_element = 9,
  sec_code = 10,
  sec_data = 11,
  sec_tag = 13,
} section_id;

typedef enum {
  ext_func = 0,
  ext_table = 1,
  ext_mem = 2,
  ext_global = 3,
} extern_kind;

typedef union {
  int32_t i32;
  int64_t i64;
  float f32;
  double f64;
  uint8_t v128[16];
} val_data;

typedef struct {
  val_type type;
  val_data val;
} wasm_val;

typedef struct {
  val_type params[WASM_MAX_LOCALS];
  int param_count;
  val_type results[8];
  int result_count;
} func_type;

typedef struct {
  const uint8_t* code;
  size_t code_len;
  int type_idx;
  val_type locals[WASM_MAX_LOCALS];
  int local_count;
} func_def;

typedef struct {
  char name[256];
  extern_kind kind;
  int index;
} export_def;

typedef struct {
  char module[256];
  char name[256];
  extern_kind kind;
  int index;
} import_def;

typedef struct {
  val_type type;
  val_data val;
  int mutable;
} global_def;

typedef struct {
  const uint8_t* data;
  uint32_t size;
  int passive;
} data_seg;

typedef struct {
  const uint8_t* payload; /* points to count u32 LEB128 in binary */
  uint32_t count;
  int passive;
  int use_exprs;
} elem_seg;

typedef struct {
  uint8_t* data;
  size_t size;
  size_t capacity;
} wasm_memory;

typedef struct wasm_module wasm_module;
typedef struct wasm_instance wasm_instance;

typedef wasm_val (*host_func)(wasm_instance* inst, wasm_val* args, int argc);

typedef struct {
  char module[256];
  char name[256];
  host_func fn;
  int type_idx;
} host_import;

struct wasm_module {
  func_type types[WASM_MAX_TYPES];
  int type_count;

  func_def funcs[WASM_MAX_FUNCS];
  int func_count;
  int import_func_count;

  export_def exports[WASM_MAX_EXPORTS];
  int export_count;

  import_def imports[WASM_MAX_IMPORTS];
  int import_count;

  global_def globals[WASM_MAX_GLOBALS];
  int global_count;

  int start_func;
  int has_start;

  uint32_t min_pages;
  uint32_t table_min;

  data_seg data_segs[WASM_MAX_DATA_SEGS];
  int data_seg_count;

  elem_seg elem_segs[WASM_MAX_ELEM_SEGS];
  int elem_seg_count;

  int tag_types[WASM_MAX_TAGS];
  int tag_count;

  const uint8_t* bytes;
  size_t bytes_len;
};

struct wasm_instance {
  wasm_module* mod;
  wasm_memory mem;
  global_def globals[WASM_MAX_GLOBALS];
  host_import host_imports[WASM_MAX_IMPORTS];
  int host_import_count;
  uint8_t data_seg_dropped[WASM_MAX_DATA_SEGS];
  uint8_t elem_seg_dropped[WASM_MAX_ELEM_SEGS];
  int32_t table[WASM_MAX_TABLE];
  int table_size;
  int thrown_tag;
  wasm_val thrown_vals[8];
  int thrown_val_count;
  int wasi_fds[WASM_WASI_MAX_FDS]; /* host file descriptors; -1 = invalid */
};

typedef enum {
  wasm_ok = 0,
  wasm_err_invalid = 1,
  wasm_err_oom = 2,
  wasm_err_trap = 3,
  wasm_err_notfound = 4,
  wasm_err_type = 5,
  wasm_err_thrown = 6,
} wasm_err;

/*
 * Public wasmrt lifecycle API:
 *   wasm_module_load()       - parse binary Wasm module bytes into `mod`
 *   wasm_instance_init()     - instantiate `mod` into `inst` (allocates memory)
 *   wasm_instance_free()     - release linear memory and open WASI descriptors
 *   wasm_instance_call()     - invoke function `func_idx` with `args[0..argc-1]`
 *   wasm_find_export()       - return export index for `(name, kind)`, or -1
 *   wasm_instance_add_host() - bind host callback `fn` to import `(module, name)`
 */
wasm_err wasm_module_load(wasm_module* mod, const uint8_t* bytes, size_t len);
wasm_err wasm_instance_init(wasm_instance* inst, wasm_module* mod);
void wasm_instance_free(wasm_instance* inst);
wasm_err wasm_instance_call(wasm_instance* inst, int func_idx, wasm_val* args,
                            int argc, wasm_val* results, int resultc);
int wasm_find_export(wasm_module* mod, const char* name, extern_kind kind);
void wasm_instance_add_host(wasm_instance* inst, const char* module,
                            const char* name, host_func fn, int type_idx);
void wasm_wasi_register(wasm_instance* inst);
void wasm_runtime_register(wasm_instance* inst);


/* Internal helpers shared between wr_parse.c and wr_exec.c. */
typedef struct {
  const uint8_t* p;
  const uint8_t* end;
} reader;

int wr_rd_u8(reader* r, uint8_t* out);
int wr_rd_u32_leb(reader* r, uint32_t* out);
int wr_rd_i32_leb(reader* r, int32_t* out);
int wr_rd_i64_leb(reader* r, int64_t* out);
int wr_rd_f32(reader* r, float* out);
int wr_rd_f64(reader* r, double* out);
int wr_rd_v128(reader* r, uint8_t out[16]);
int wr_rd_bytes(reader* r, size_t n, const uint8_t** out);
int wr_rd_name(reader* r, char* buf, size_t bufsz);
int wr_rd_valtype(reader* r, val_type* out);
wasm_err wr_parse_type_section(wasm_module* mod, reader* r);
wasm_err wr_parse_import_section(wasm_module* mod, reader* r);
wasm_err wr_parse_function_section(wasm_module* mod, reader* r);
wasm_err wr_parse_export_section(wasm_module* mod, reader* r);
wasm_err wr_parse_global_section(wasm_module* mod, reader* r);
wasm_err wr_parse_memory_section(wasm_module* mod, reader* r);
wasm_err wr_parse_table_section(wasm_module* mod, reader* r);
wasm_err wr_parse_element_section(wasm_instance* inst, wasm_module* mod, reader* r);
wasm_err wr_parse_start_section(wasm_module* mod, reader* r);
wasm_err wr_parse_tag_section(wasm_module* mod, reader* r);
wasm_err wr_parse_code_section(wasm_module* mod, reader* r);
wasm_err wr_parse_data_section(wasm_instance* inst, wasm_module* mod, reader* r);

typedef struct {
  wasm_val stack[WASM_MAX_STACK];
  int sp;
  wasm_val locals[WASM_MAX_LOCALS];
  int local_count;
} exec_frame;

/* Extended opcode and bytecode-scanner helpers implemented in wr_ext.c / wr_simd.c. */
wasm_err wr_exec_simd(wasm_instance* inst, reader* r, exec_frame* frame);
wasm_err wr_exec_fc(wasm_instance* inst, reader* r, exec_frame* frame);
wasm_err wr_exec_fe(wasm_instance* inst, reader* r, exec_frame* frame);
int wr_skip_imm(reader* r, uint8_t op);
int wr_scan_to_end_or_else(reader* r, int* found_else);
int wr_scan_n_ends(reader* r, int n);
int wr_scan_to_catch(reader* r, uint32_t* tag_out);
void wr_block_type_info(wasm_module* mod, int32_t bt, int* pc, int* rc);

#endif /* WASMRT_H */
