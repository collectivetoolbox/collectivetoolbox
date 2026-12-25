#define occ_entry_t struct dc_occ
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

/*
 * grp_occ.h -- Optional 32/64-bit fast-RAM inverted token-occurrence bucket
 * (`struct dc_occ`), separated from `graph.h` so `graph.c` and `p_idx.c` stay
 * well within 1973/1974 UNIX V4/V5 `/lib/c0`'s 200-slot symbol table.
 */
struct dc_occ {
    cp_t oc_ch;
    int oc_hhi;
    int oc_hlo;
    int *oc_nidx;
    int oc_len;
    int oc_cap;
    struct dc_occ *oc_next;
};
