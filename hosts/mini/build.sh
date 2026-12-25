#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# This file is part of Collective Toolbox, a database and document workspace and utilities.
# Copyright (C) 2026 Collective Toolbox Developers
# Contact: info@collectivetoolbox.com
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version.
#
# This program is distributed in the hope that it will be useful, but WITHOUT ANY
# WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR
# A PARTICULAR PURPOSE.  See the GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License along
# with this program.  If not, see <https://www.gnu.org/licenses/>.

set -eu

cd "$(dirname "$0")" || exit 1

CC="${CC:-cc}"
OUT="${OUT:-dc-exec}"
CFLAGS="${CFLAGS:--std=gnu89 -O3 -fno-strict-aliasing -Wno-implicit-function-declaration}"

echo "Building ${OUT} with ${CC} (${CFLAGS})..."
"${CC}" ${CFLAGS} -I. \
    main.c vmem.c dctf.c dctf_m.c \
    grp_rd.c graph.c grp_idx.c grp_rsr.c grp_xwm.c grp_qry.c \
    wasm_asm.c wasm_as2.c \
    host.c host_rq.c host_aq.c \
    wr_std.c wr_std2.c wr_num.c wr_parse.c wr_prs2.c wr_prs3.c \
    wr_stk.c wr_ext.c wr_xfc.c wr_ops.c wr_cal.c wr_exec.c \
    wr_init.c wr_ini2.c wr_disp.c wr_ckpt.c wr_mckp.c wr_msav.c \
    wr_simd.c wr_sim2.c \
    cmp_std.c \
    -o "${OUT}"

echo "Built ./${OUT}"
