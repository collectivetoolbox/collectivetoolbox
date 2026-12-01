/* SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * This file is part of Collective Toolbox, a database and document workspace and utilities.
 * Copyright (C) 2026 Collective Toolbox Developers
 * Contact: info@collectivetoolbox.com
 *
 * Prefix header used when compiling LLVM's SVR4 PowerPC libunwind into
 * libctb_darwin_legacy_shim_ppc.a. Pre-includes the Darwin sysroot C/pthread
 * headers while __APPLE__ is defined, then undefines __APPLE__ and enables
 * static .eh_frame / .eh_frame_hdr lookup (__eh_frame_start..__eh_frame_end)
 * so libunwind uses SVR4 PowerPC DWARF register numbering and ELF assembly
 * directives rather than Apple Compact Unwind / dyld hooks.
 */

#ifndef CTB_PPC_LIBUNWIND_PREFIX_H
#define CTB_PPC_LIBUNWIND_PREFIX_H

#ifndef __ASSEMBLER__
#include <assert.h>
#include <pthread.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#endif

#undef __APPLE__
#define _LIBUNWIND_IS_BAREMETAL 1
#define _LIBUNWIND_IS_NATIVE_ONLY 1
#define _LIBUNWIND_USE_DLADDR 0

#endif /* CTB_PPC_LIBUNWIND_PREFIX_H */
