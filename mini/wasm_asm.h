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

#ifndef DC_WASM_ASM_H
#define DC_WASM_ASM_H

/* Minimal Dc Wasm source -> WebAssembly binary assembler.
 * Intercepts __ctb_capability_yield() by replacing it with an import
 * env::__ctb_capability_yield () -> ().
 */

#include "dctf.h"

/* Assemble Dc Wasm source codepoints into Wasm binary bytes in `out`.
 * Sets *out_has_yield = 1 if __ctb_capability_yield was found and imported.
 * Sets *out_data_end to the end byte offset of packed active data segments.
 * Returns 0 on success, -1 on error.
 */
int dc_assemble_wasm(const cp_t *src, size_t src_len,
                     bytebuf_t *out,
                     int *out_has_yield,
                     unsigned long *out_data_end,
                     int verbose);

#endif
