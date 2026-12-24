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
#include <time.h>

#ifdef _WIN32
#include <io.h>
#include <fcntl.h>
#include <sys/stat.h>
#ifndef O_RDONLY
#define O_RDONLY _O_RDONLY
#define O_WRONLY _O_WRONLY
#define O_RDWR _O_RDWR
#define O_CREAT _O_CREAT
#define O_TRUNC _O_TRUNC
#define O_EXCL _O_EXCL
#define O_APPEND _O_APPEND
#define O_BINARY _O_BINARY
#endif
#define WASI_OPEN(p, f, m) _open(p, f | _O_BINARY, m)
#define WASI_READ(f, b, n) _read(f, b, n)
#define WASI_WRITE(f, b, n) _write(f, b, (unsigned)n)
#define WASI_CLOSE(f) _close(f)
#define WASI_LSEEK(f, o, w) _lseeki64(f, o, w)
#define WASI_FSTAT(f, s) _fstat64(f, s)
typedef struct __stat64 wasi_stat_t;
#else
#include <fcntl.h>
#include <unistd.h>
#include <sys/stat.h>
#define WASI_OPEN(p, f, m) open(p, f, m)
#define WASI_READ(f, b, n) read(f, b, n)
#define WASI_WRITE(f, b, n) write(f, b, n)
#define WASI_CLOSE(f) close(f)
#define WASI_LSEEK(f, o, w) lseek(f, o, w)
#define WASI_FSTAT(f, s) fstat(f, s)
typedef struct stat wasi_stat_t;
#ifndef O_BINARY
#define O_BINARY 0
#endif
#endif

/* WASI errno values */
#define WASI_ESUCCESS 0
#define WASI_EBADF 8
#define WASI_EINVAL 28
#define WASI_EIO 29
#define WASI_ENOSYS 52
#define WASI_ENOTSUP 58
#define WASI_ESPIPE 70
#define WASI_ENOTCAPABLE 76

/* WASI filetype codes */
#define WASI_FILETYPE_UNKNOWN 0
#define WASI_FILETYPE_BLOCK_DEVICE 1
#define WASI_FILETYPE_CHARACTER_DEVICE 2
#define WASI_FILETYPE_DIRECTORY 3
#define WASI_FILETYPE_REGULAR_FILE 4
#define WASI_FILETYPE_SYMBOLIC_LINK 7


static int wasi_hostfd(wasm_instance* inst, int wfd) {
  if (wfd < 0 || wfd >= WASM_WASI_MAX_FDS)
    return -1;
  return inst->wasi_fds[wfd];
}

static int wasi_alloc_fd(wasm_instance* inst, int host_fd) {
  for (int i = 3; i < WASM_WASI_MAX_FDS; i++)
    if (inst->wasi_fds[i] < 0) {
      inst->wasi_fds[i] = host_fd;
      return i;
    }
  return -1;
}

static wasm_val wasi_fd_write(wasm_instance* inst, wasm_val* args, int argc) {
  (void)argc;
  int wfd = args[0].val.i32;
  uint32_t iovs = (uint32_t)args[1].val.i32;
  int iovs_len = args[2].val.i32;
  uint32_t nw_ptr = (uint32_t)args[3].val.i32;
  int hfd = wasi_hostfd(inst, wfd);
  int total = 0;
  wasm_val r = {val_i32};
  if (hfd < 0) {
    r.val.i32 = WASI_EBADF;
    return r;
  }
  for (int i = 0; i < iovs_len; i++) {
    uint32_t ptr, len;
    memcpy(&ptr, inst->mem.data + iovs + i * 8, 4);
    memcpy(&len, inst->mem.data + iovs + i * 8 + 4, 4);
    if ((size_t)ptr + len <= inst->mem.size) {
      int n = (int)WASI_WRITE(hfd, inst->mem.data + ptr, (int)len);
      if (n < 0) {
        r.val.i32 = WASI_EIO;
        return r;
      }
      total += n;
    }
  }
  if ((size_t)nw_ptr + 4 <= inst->mem.size)
    memcpy(inst->mem.data + nw_ptr, &total, 4);
  r.val.i32 = 0;
  return r;
}

static wasm_val wasi_fd_read(wasm_instance* inst, wasm_val* args, int argc) {
  (void)argc;
  int wfd = args[0].val.i32;
  uint32_t iovs = (uint32_t)args[1].val.i32;
  int iovs_len = args[2].val.i32;
  uint32_t nr_ptr = (uint32_t)args[3].val.i32;
  int hfd = wasi_hostfd(inst, wfd);
  int total = 0;
  wasm_val r = {val_i32};
  if (hfd < 0) {
    r.val.i32 = WASI_EBADF;
    return r;
  }
  for (int i = 0; i < iovs_len; i++) {
    uint32_t ptr, len;
    memcpy(&ptr, inst->mem.data + iovs + i * 8, 4);
    memcpy(&len, inst->mem.data + iovs + i * 8 + 4, 4);
    if ((size_t)ptr + len <= inst->mem.size) {
      int n = (int)WASI_READ(hfd, inst->mem.data + ptr, (int)len);
      if (n < 0) {
        r.val.i32 = WASI_EIO;
        return r;
      }
      total += n;
      if (n < (int)len)
        break;
    }
  }
  if ((size_t)nr_ptr + 4 <= inst->mem.size)
    memcpy(inst->mem.data + nr_ptr, &total, 4);
  r.val.i32 = 0;
  return r;
}

static wasm_val wasi_proc_exit(wasm_instance* inst, wasm_val* args, int argc) {
  (void)inst;
  (void)argc;
  exit(args[0].val.i32);
  wasm_val r = {val_i32};
  return r;
}

static wasm_val wasi_args_sizes_get(wasm_instance* inst, wasm_val* args,
                                    int argc) {
  (void)argc;
  int zero = 0;
  uint32_t p0 = (uint32_t)args[0].val.i32, p1 = (uint32_t)args[1].val.i32;
  if ((size_t)p0 + 4 <= inst->mem.size)
    memcpy(inst->mem.data + p0, &zero, 4);
  if ((size_t)p1 + 4 <= inst->mem.size)
    memcpy(inst->mem.data + p1, &zero, 4);
  wasm_val r = {val_i32};
  r.val.i32 = 0;
  return r;
}

static wasm_val wasi_args_get(wasm_instance* inst, wasm_val* args, int argc) {
  (void)inst;
  (void)args;
  (void)argc;
  wasm_val r = {val_i32};
  r.val.i32 = 0;
  return r;
}

static wasm_val wasi_environ_sizes_get(wasm_instance* inst, wasm_val* args,
                                       int argc) {
  (void)argc;
  int zero = 0;
  uint32_t p0 = (uint32_t)args[0].val.i32, p1 = (uint32_t)args[1].val.i32;
  if ((size_t)p0 + 4 <= inst->mem.size)
    memcpy(inst->mem.data + p0, &zero, 4);
  if ((size_t)p1 + 4 <= inst->mem.size)
    memcpy(inst->mem.data + p1, &zero, 4);
  wasm_val r = {val_i32};
  r.val.i32 = 0;
  return r;
}

static wasm_val wasi_environ_get(wasm_instance* inst, wasm_val* args,
                                 int argc) {
  (void)inst;
  (void)args;
  (void)argc;
  wasm_val r = {val_i32};
  r.val.i32 = 0;
  return r;
}

static wasm_val wasi_fd_close(wasm_instance* inst, wasm_val* args, int argc) {
  (void)argc;
  int wfd = args[0].val.i32;
  wasm_val r = {val_i32};
  if (wfd < 3 || wfd >= WASM_WASI_MAX_FDS || inst->wasi_fds[wfd] < 0) {
    r.val.i32 = WASI_EBADF;
    return r;
  }
  WASI_CLOSE(inst->wasi_fds[wfd]);
  inst->wasi_fds[wfd] = -1;
  r.val.i32 = 0;
  return r;
}

static wasm_val wasi_fd_seek(wasm_instance* inst, wasm_val* args, int argc) {
  (void)argc;
  int wfd = args[0].val.i32;
  int64_t offset = args[1].val.i64;
  int whence = args[2].val.i32;
  uint32_t npos_ptr = (uint32_t)args[3].val.i32;
  wasm_val r = {val_i32};
  int hfd = wasi_hostfd(inst, wfd);
  if (hfd < 0) {
    r.val.i32 = WASI_EBADF;
    return r;
  }
  int64_t newpos = (int64_t)WASI_LSEEK(hfd, (long long)offset, whence);
  if (newpos < 0) {
    r.val.i32 = WASI_ESPIPE;
    return r;
  }
  if ((size_t)npos_ptr + 8 <= inst->mem.size)
    memcpy(inst->mem.data + npos_ptr, &newpos, 8);
  r.val.i32 = 0;
  return r;
}

static wasm_val wasi_fd_tell(wasm_instance* inst, wasm_val* args, int argc) {
  (void)argc;
  int wfd = args[0].val.i32;
  uint32_t pos_ptr = (uint32_t)args[1].val.i32;
  wasm_val r = {val_i32};
  int hfd = wasi_hostfd(inst, wfd);
  if (hfd < 0) {
    r.val.i32 = WASI_EBADF;
    return r;
  }
  int64_t pos = (int64_t)WASI_LSEEK(hfd, 0, 1 /* SEEK_CUR */);
  if (pos < 0) {
    r.val.i32 = WASI_ESPIPE;
    return r;
  }
  if ((size_t)pos_ptr + 8 <= inst->mem.size)
    memcpy(inst->mem.data + pos_ptr, &pos, 8);
  r.val.i32 = 0;
  return r;
}

static wasm_val wasi_fd_pread(wasm_instance* inst, wasm_val* args, int argc) {
  (void)argc;
  int wfd = args[0].val.i32;
  uint32_t iovs = (uint32_t)args[1].val.i32;
  int iovs_len = args[2].val.i32;
  int64_t offset = args[3].val.i64;
  uint32_t nr_ptr = (uint32_t)args[4].val.i32;
  wasm_val r = {val_i32};
  int hfd = wasi_hostfd(inst, wfd);
  if (hfd < 0) {
    r.val.i32 = WASI_EBADF;
    return r;
  }
  int64_t saved = (int64_t)WASI_LSEEK(hfd, 0, 1);
  WASI_LSEEK(hfd, (long long)offset, 0);
  int total = 0;
  for (int i = 0; i < iovs_len; i++) {
    uint32_t ptr, len;
    memcpy(&ptr, inst->mem.data + iovs + i * 8, 4);
    memcpy(&len, inst->mem.data + iovs + i * 8 + 4, 4);
    if ((size_t)ptr + len <= inst->mem.size) {
      int n = (int)WASI_READ(hfd, inst->mem.data + ptr, (int)len);
      if (n <= 0)
        break;
      total += n;
    }
  }
  if (saved >= 0)
    WASI_LSEEK(hfd, (long long)saved, 0);
  if ((size_t)nr_ptr + 4 <= inst->mem.size)
    memcpy(inst->mem.data + nr_ptr, &total, 4);
  r.val.i32 = 0;
  return r;
}

static wasm_val wasi_fd_pwrite(wasm_instance* inst, wasm_val* args, int argc) {
  (void)argc;
  int wfd = args[0].val.i32;
  uint32_t iovs = (uint32_t)args[1].val.i32;
  int iovs_len = args[2].val.i32;
  int64_t offset = args[3].val.i64;
  uint32_t nw_ptr = (uint32_t)args[4].val.i32;
  wasm_val r = {val_i32};
  int hfd = wasi_hostfd(inst, wfd);
  if (hfd < 0) {
    r.val.i32 = WASI_EBADF;
    return r;
  }
  int64_t saved = (int64_t)WASI_LSEEK(hfd, 0, 1);
  WASI_LSEEK(hfd, (long long)offset, 0);
  int total = 0;
  for (int i = 0; i < iovs_len; i++) {
    uint32_t ptr, len;
    memcpy(&ptr, inst->mem.data + iovs + i * 8, 4);
    memcpy(&len, inst->mem.data + iovs + i * 8 + 4, 4);
    if ((size_t)ptr + len <= inst->mem.size) {
      int n = (int)WASI_WRITE(hfd, inst->mem.data + ptr, (int)len);
      if (n < 0)
        break;
      total += n;
    }
  }
  if (saved >= 0)
    WASI_LSEEK(hfd, (long long)saved, 0);
  if ((size_t)nw_ptr + 4 <= inst->mem.size)
    memcpy(inst->mem.data + nw_ptr, &total, 4);
  r.val.i32 = 0;
  return r;
}

static wasm_val wasi_fd_fdstat_get(wasm_instance* inst, wasm_val* args,
                                   int argc) {
  (void)argc;
  int wfd = args[0].val.i32;
  uint32_t stat_ptr = (uint32_t)args[1].val.i32;
  wasm_val r = {val_i32};
  int hfd = wasi_hostfd(inst, wfd);
  if (hfd < 0) {
    r.val.i32 = WASI_EBADF;
    return r;
  }
  if ((size_t)stat_ptr + 24 > inst->mem.size) {
    r.val.i32 = WASI_EINVAL;
    return r;
  }
  uint8_t* s = inst->mem.data + stat_ptr;
  memset(s, 0, 24);
  /* fs_filetype (1 byte) */
  if (wfd < 3)
    s[0] = WASI_FILETYPE_CHARACTER_DEVICE;
  else {
    wasi_stat_t st;
    memset(&st, 0, sizeof(st));
    if (WASI_FSTAT(hfd, &st) == 0) {
#ifdef _WIN32
      s[0] = (st.st_mode & _S_IFDIR) ? WASI_FILETYPE_DIRECTORY
                                     : WASI_FILETYPE_REGULAR_FILE;
#else
      if (S_ISREG(st.st_mode))
        s[0] = WASI_FILETYPE_REGULAR_FILE;
      else if (S_ISDIR(st.st_mode))
        s[0] = WASI_FILETYPE_DIRECTORY;
      else if (S_ISCHR(st.st_mode))
        s[0] = WASI_FILETYPE_CHARACTER_DEVICE;
      else if (S_ISBLK(st.st_mode))
        s[0] = WASI_FILETYPE_BLOCK_DEVICE;
      else if (S_ISLNK(st.st_mode))
        s[0] = WASI_FILETYPE_SYMBOLIC_LINK;
#endif
    }
  }
  /* fs_flags (2 bytes at offset 2), fs_rights_base (8 at 8), fs_rights_inh (8 at 16) */
  uint64_t all_rights = ~(uint64_t)0;
  memcpy(s + 8, &all_rights, 8);
  memcpy(s + 16, &all_rights, 8);
  r.val.i32 = 0;
  return r;
}

static wasm_val wasi_fd_fdstat_set_flags(wasm_instance* inst, wasm_val* args,
                                         int argc) {
  (void)inst;
  (void)args;
  (void)argc;
  wasm_val r = {val_i32};
  r.val.i32 = 0;
  return r;
}

static wasm_val wasi_fd_fdstat_set_rights(wasm_instance* inst, wasm_val* args,
                                          int argc) {
  (void)inst;
  (void)args;
  (void)argc;
  wasm_val r = {val_i32};
  r.val.i32 = 0;
  return r;
}

static wasm_val wasi_fd_prestat_get(wasm_instance* inst, wasm_val* args,
                                    int argc) {
  (void)inst;
  (void)args;
  (void)argc;
  /* no preopened directories: always EBADF */
  wasm_val r = {val_i32};
  r.val.i32 = WASI_EBADF;
  return r;
}

static wasm_val wasi_fd_prestat_dir_name(wasm_instance* inst, wasm_val* args,
                                         int argc) {
  (void)inst;
  (void)args;
  (void)argc;
  wasm_val r = {val_i32};
  r.val.i32 = WASI_EBADF;
  return r;
}

static wasm_val wasi_fd_filestat_get(wasm_instance* inst, wasm_val* args,
                                     int argc) {
  (void)argc;
  int wfd = args[0].val.i32;
  uint32_t stat_ptr = (uint32_t)args[1].val.i32;
  wasm_val r = {val_i32};
  int hfd = wasi_hostfd(inst, wfd);
  if (hfd < 0) {
    r.val.i32 = WASI_EBADF;
    return r;
  }
  if ((size_t)stat_ptr + 64 > inst->mem.size) {
    r.val.i32 = WASI_EINVAL;
    return r;
  }
  uint8_t* s = inst->mem.data + stat_ptr;
  memset(s, 0, 64);
  wasi_stat_t st;
  memset(&st, 0, sizeof(st));
  if (WASI_FSTAT(hfd, &st) == 0) {
    uint64_t sz = (uint64_t)st.st_size;
    memcpy(s + 32, &sz, 8); /* size at offset 32 */
    uint8_t ftype =
        (wfd < 3) ? WASI_FILETYPE_CHARACTER_DEVICE : WASI_FILETYPE_REGULAR_FILE;
#ifndef _WIN32
    if (S_ISDIR(st.st_mode))
      ftype = WASI_FILETYPE_DIRECTORY;
    else if (S_ISCHR(st.st_mode))
      ftype = WASI_FILETYPE_CHARACTER_DEVICE;
    else if (S_ISBLK(st.st_mode))
      ftype = WASI_FILETYPE_BLOCK_DEVICE;
    else if (S_ISLNK(st.st_mode))
      ftype = WASI_FILETYPE_SYMBOLIC_LINK;
    else if (S_ISREG(st.st_mode))
      ftype = WASI_FILETYPE_REGULAR_FILE;
#endif
    s[16] = ftype; /* filetype at offset 16 */
  }
  r.val.i32 = 0;
  return r;
}

static wasm_val wasi_fd_filestat_set_times(wasm_instance* inst, wasm_val* args,
                                           int argc) {
  (void)inst;
  (void)args;
  (void)argc;
  wasm_val r = {val_i32};
  r.val.i32 = 0;
  return r;
}

static wasm_val wasi_fd_sync(wasm_instance* inst, wasm_val* args, int argc) {
  (void)inst;
  (void)args;
  (void)argc;
  wasm_val r = {val_i32};
  r.val.i32 = 0;
  return r;
}

static wasm_val wasi_fd_datasync(wasm_instance* inst, wasm_val* args,
                                 int argc) {
  (void)inst;
  (void)args;
  (void)argc;
  wasm_val r = {val_i32};
  r.val.i32 = 0;
  return r;
}

static wasm_val wasi_fd_advise(wasm_instance* inst, wasm_val* args, int argc) {
  (void)inst;
  (void)args;
  (void)argc;
  wasm_val r = {val_i32};
  r.val.i32 = 0;
  return r;
}

static wasm_val wasi_fd_allocate(wasm_instance* inst, wasm_val* args,
                                 int argc) {
  (void)inst;
  (void)args;
  (void)argc;
  wasm_val r = {val_i32};
  r.val.i32 = 0;
  return r;
}

static wasm_val wasi_fd_renumber(wasm_instance* inst, wasm_val* args,
                                 int argc) {
  (void)argc;
  int from = args[0].val.i32, to = args[1].val.i32;
  wasm_val r = {val_i32};
  if (from < 0 || from >= WASM_WASI_MAX_FDS || to < 0 ||
      to >= WASM_WASI_MAX_FDS) {
    r.val.i32 = WASI_EBADF;
    return r;
  }
  if (inst->wasi_fds[to] >= 3)
    WASI_CLOSE(inst->wasi_fds[to]);
  inst->wasi_fds[to] = inst->wasi_fds[from];
  inst->wasi_fds[from] = -1;
  r.val.i32 = 0;
  return r;
}

static wasm_val wasi_fd_readdir(wasm_instance* inst, wasm_val* args, int argc) {
  (void)inst;
  (void)args;
  (void)argc;
  wasm_val r = {val_i32};
  r.val.i32 = WASI_ENOSYS;
  return r;
}

static wasm_val wasi_path_open(wasm_instance* inst, wasm_val* args, int argc) {
  (void)argc;
  /* dirfd(i32) dirflags(i32) path_ptr(i32) path_len(i32) oflags(i32)
     rights_base(i64) rights_inh(i64) fdflags(i32) opened_fd_ptr(i32) */
  uint32_t path_ptr = (uint32_t)args[2].val.i32;
  uint32_t path_len = (uint32_t)args[3].val.i32;
  int oflags = args[4].val.i32;
  int fdflags = args[7].val.i32;
  uint32_t fd_ptr = (uint32_t)args[8].val.i32;
  wasm_val r = {val_i32};
  if ((size_t)path_ptr + path_len > inst->mem.size || path_len >= 1024) {
    r.val.i32 = WASI_EINVAL;
    return r;
  }
  char path[1024];
  memcpy(path, inst->mem.data + path_ptr, path_len);
  path[path_len] = 0;
  /* map WASI oflags -> host open flags (FD_READ=0x02, FD_WRITE=0x40) */
  int flags = O_BINARY;
  uint64_t rb = args[5].val.i64;
  int can_read = (rb & 0x02) != 0;
  int can_write = (rb & 0x40) != 0;
  if (can_read && can_write)
    flags |= O_RDWR;
  else if (can_write)
    flags |= O_WRONLY;
  else
    flags |= O_RDONLY;
  if (oflags & 1)
    flags |= O_CREAT;
  if (oflags & 4)
    flags |= O_EXCL;
  if (oflags & 8)
    flags |= O_TRUNC;
  if (fdflags & 1)
    flags |= O_APPEND;
  int hfd = WASI_OPEN(path, flags, 0644);
  if (hfd < 0) {
    r.val.i32 = 44 /* ENOENT */;
    return r;
  }
  int wfd = wasi_alloc_fd(inst, hfd);
  if (wfd < 0) {
    WASI_CLOSE(hfd);
    r.val.i32 = 33 /* EMFILE */;
    return r;
  }
  if ((size_t)fd_ptr + 4 <= inst->mem.size)
    memcpy(inst->mem.data + fd_ptr, &wfd, 4);
  r.val.i32 = 0;
  return r;
}

static wasm_val wasi_path_filestat_get(wasm_instance* inst, wasm_val* args,
                                       int argc) {
  (void)inst;
  (void)args;
  (void)argc;
  wasm_val r = {val_i32};
  r.val.i32 = WASI_ENOSYS;
  return r;
}

static wasm_val wasi_path_create_directory(wasm_instance* inst, wasm_val* args,
                                           int argc) {
  (void)inst;
  (void)args;
  (void)argc;
  wasm_val r = {val_i32};
  r.val.i32 = WASI_ENOSYS;
  return r;
}

static wasm_val wasi_path_remove_directory(wasm_instance* inst, wasm_val* args,
                                           int argc) {
  (void)inst;
  (void)args;
  (void)argc;
  wasm_val r = {val_i32};
  r.val.i32 = WASI_ENOSYS;
  return r;
}

static wasm_val wasi_path_unlink_file(wasm_instance* inst, wasm_val* args,
                                      int argc) {
  (void)inst;
  (void)args;
  (void)argc;
  wasm_val r = {val_i32};
  r.val.i32 = WASI_ENOSYS;
  return r;
}

static wasm_val wasi_path_rename(wasm_instance* inst, wasm_val* args,
                                 int argc) {
  (void)inst;
  (void)args;
  (void)argc;
  wasm_val r = {val_i32};
  r.val.i32 = WASI_ENOSYS;
  return r;
}

static wasm_val wasi_path_link(wasm_instance* inst, wasm_val* args, int argc) {
  (void)inst;
  (void)args;
  (void)argc;
  wasm_val r = {val_i32};
  r.val.i32 = WASI_ENOSYS;
  return r;
}

static wasm_val wasi_path_symlink(wasm_instance* inst, wasm_val* args,
                                  int argc) {
  (void)inst;
  (void)args;
  (void)argc;
  wasm_val r = {val_i32};
  r.val.i32 = WASI_ENOSYS;
  return r;
}

static wasm_val wasi_path_readlink(wasm_instance* inst, wasm_val* args,
                                   int argc) {
  (void)inst;
  (void)args;
  (void)argc;
  wasm_val r = {val_i32};
  r.val.i32 = WASI_ENOSYS;
  return r;
}

static wasm_val wasi_path_filestat_set_times(wasm_instance* inst,
                                             wasm_val* args, int argc) {
  (void)inst;
  (void)args;
  (void)argc;
  wasm_val r = {val_i32};
  r.val.i32 = WASI_ENOSYS;
  return r;
}

static wasm_val wasi_poll_oneoff(wasm_instance* inst, wasm_val* args,
                                 int argc) {
  (void)argc;
  uint32_t nevents_ptr = (uint32_t)args[3].val.i32;
  int zero = 0;
  if ((size_t)nevents_ptr + 4 <= inst->mem.size)
    memcpy(inst->mem.data + nevents_ptr, &zero, 4);
  wasm_val r = {val_i32};
  r.val.i32 = 0;
  return r;
}

static wasm_val wasi_sock_recv(wasm_instance* inst, wasm_val* args, int argc) {
  (void)inst;
  (void)args;
  (void)argc;
  wasm_val r = {val_i32};
  r.val.i32 = WASI_ENOSYS;
  return r;
}

static wasm_val wasi_sock_send(wasm_instance* inst, wasm_val* args, int argc) {
  (void)inst;
  (void)args;
  (void)argc;
  wasm_val r = {val_i32};
  r.val.i32 = WASI_ENOSYS;
  return r;
}

static wasm_val wasi_sock_shutdown(wasm_instance* inst, wasm_val* args,
                                   int argc) {
  (void)inst;
  (void)args;
  (void)argc;
  wasm_val r = {val_i32};
  r.val.i32 = WASI_ENOSYS;
  return r;
}

static wasm_val wasi_sched_yield(wasm_instance* inst, wasm_val* args,
                                 int argc) {
  (void)inst;
  (void)args;
  (void)argc;
  wasm_val r = {val_i32};
  r.val.i32 = 0;
  return r;
}

static wasm_val wasi_random_get(wasm_instance* inst, wasm_val* args, int argc) {
  (void)argc;
  uint32_t buf_ptr = (uint32_t)args[0].val.i32;
  uint32_t buf_len = (uint32_t)args[1].val.i32;
  if (inst->mem.data && (size_t)buf_ptr + buf_len <= inst->mem.size) {
    for (uint32_t i = 0; i < buf_len; i++)
      inst->mem.data[buf_ptr + i] = (uint8_t)(rand() & 0xFF);
  }
  wasm_val r = {val_i32};
  r.val.i32 = 0;
  return r;
}

static wasm_val wasi_clock_res_get(wasm_instance* inst, wasm_val* args,
                                   int argc) {
  (void)argc;
  uint32_t res_ptr = (uint32_t)args[1].val.i32;
  int64_t res = 1; /* 1 nanosecond resolution */
  if ((size_t)res_ptr + 8 <= inst->mem.size)
    memcpy(inst->mem.data + res_ptr, &res, 8);
  wasm_val r = {val_i32};
  r.val.i32 = 0;
  return r;
}

static wasm_val wasi_clock_time_get(wasm_instance* inst, wasm_val* args,
                                    int argc) {
  (void)argc;
  uint32_t out_ptr = (uint32_t)args[2].val.i32;
  int64_t t = 0;
  if ((size_t)out_ptr + 8 <= inst->mem.size)
    memcpy(inst->mem.data + out_ptr, &t, 8);
  wasm_val r = {val_i32};
  r.val.i32 = 0;
  return r;
}

void wasm_wasi_register(wasm_instance* inst) {
#define W(name, fn)                                                            \
  wasm_instance_add_host(inst, "wasi_snapshot_preview1", name, fn, -1)
  W("fd_write", wasi_fd_write);
  W("fd_read", wasi_fd_read);
  W("fd_pread", wasi_fd_pread);
  W("fd_pwrite", wasi_fd_pwrite);
  W("fd_close", wasi_fd_close);
  W("fd_seek", wasi_fd_seek);
  W("fd_tell", wasi_fd_tell);
  W("fd_fdstat_get", wasi_fd_fdstat_get);
  W("fd_fdstat_set_flags", wasi_fd_fdstat_set_flags);
  W("fd_fdstat_set_rights", wasi_fd_fdstat_set_rights);
  W("fd_filestat_get", wasi_fd_filestat_get);
  W("fd_filestat_set_times", wasi_fd_filestat_set_times);
  W("fd_sync", wasi_fd_sync);
  W("fd_datasync", wasi_fd_datasync);
  W("fd_advise", wasi_fd_advise);
  W("fd_allocate", wasi_fd_allocate);
  W("fd_renumber", wasi_fd_renumber);
  W("fd_readdir", wasi_fd_readdir);
  W("fd_prestat_get", wasi_fd_prestat_get);
  W("fd_prestat_dir_name", wasi_fd_prestat_dir_name);
  W("path_open", wasi_path_open);
  W("path_filestat_get", wasi_path_filestat_get);
  W("path_filestat_set_times", wasi_path_filestat_set_times);
  W("path_create_directory", wasi_path_create_directory);
  W("path_remove_directory", wasi_path_remove_directory);
  W("path_unlink_file", wasi_path_unlink_file);
  W("path_rename", wasi_path_rename);
  W("path_link", wasi_path_link);
  W("path_symlink", wasi_path_symlink);
  W("path_readlink", wasi_path_readlink);
  W("poll_oneoff", wasi_poll_oneoff);
  W("sched_yield", wasi_sched_yield);
  W("random_get", wasi_random_get);
  W("clock_time_get", wasi_clock_time_get);
  W("clock_res_get", wasi_clock_res_get);
  W("proc_exit", wasi_proc_exit);
  W("args_sizes_get", wasi_args_sizes_get);
  W("args_get", wasi_args_get);
  W("environ_sizes_get", wasi_environ_sizes_get);
  W("environ_get", wasi_environ_get);
  W("sock_recv", wasi_sock_recv);
  W("sock_send", wasi_sock_send);
  W("sock_shutdown", wasi_sock_shutdown);
#undef W
}

static wasm_val rt_memset(wasm_instance* inst, wasm_val* args, int argc) {
  (void)argc;
  uint32_t dst = (uint32_t)args[0].val.i32;
  int c = args[1].val.i32 & 0xFF;
  uint32_t n = (uint32_t)args[2].val.i32;
  if (inst->mem.data && (size_t)dst + n <= inst->mem.size)
    memset(inst->mem.data + dst, c, n);
  wasm_val r = {val_i32};
  r.val.i32 = args[0].val.i32;
  return r;
}

static wasm_val rt_memcpy(wasm_instance* inst, wasm_val* args, int argc) {
  (void)argc;
  uint32_t dst = (uint32_t)args[0].val.i32;
  uint32_t src = (uint32_t)args[1].val.i32;
  uint32_t n = (uint32_t)args[2].val.i32;
  if (inst->mem.data && (size_t)dst + n <= inst->mem.size &&
      (size_t)src + n <= inst->mem.size)
    memcpy(inst->mem.data + dst, inst->mem.data + src, n);
  wasm_val r = {val_i32};
  r.val.i32 = args[0].val.i32;
  return r;
}

static wasm_val rt_memmove(wasm_instance* inst, wasm_val* args, int argc) {
  (void)argc;
  uint32_t dst = (uint32_t)args[0].val.i32;
  uint32_t src = (uint32_t)args[1].val.i32;
  uint32_t n = (uint32_t)args[2].val.i32;
  if (inst->mem.data && (size_t)dst + n <= inst->mem.size &&
      (size_t)src + n <= inst->mem.size)
    memmove(inst->mem.data + dst, inst->mem.data + src, n);
  wasm_val r = {val_i32};
  r.val.i32 = args[0].val.i32;
  return r;
}

static wasm_val rt_multi3(wasm_instance* inst, wasm_val* args, int argc) {
  (void)argc;
  uint32_t rptr = (uint32_t)args[0].val.i32;
  uint64_t a_lo = (uint64_t)args[1].val.i64;
  int64_t a_hi = args[2].val.i64;
  uint64_t b_lo = (uint64_t)args[3].val.i64;
  int64_t b_hi = args[4].val.i64;
  uint64_t lo = a_lo * b_lo;
  int64_t hi = (int64_t)((uint64_t)a_hi * b_lo + a_lo * (uint64_t)b_hi);
  if ((size_t)rptr + 16 <= inst->mem.size) {
    memcpy(inst->mem.data + rptr, &lo, 8);
    memcpy(inst->mem.data + rptr + 8, &hi, 8);
  }
  wasm_val r = {val_i32};
  r.val.i32 = 0;
  return r;
}

void wasm_runtime_register(wasm_instance* inst) {
#define E(name, fn) wasm_instance_add_host(inst, "env", name, fn, -1)
  E("memset", rt_memset);
  E("memcpy", rt_memcpy);
  E("memmove", rt_memmove);
  E("__multi3", rt_multi3);
#undef E
}

