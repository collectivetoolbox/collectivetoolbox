#!/usr/bin/env bash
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

set -euo pipefail

cd "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")" || exit 1

CC="${CC:-gcc}"
OUT="${OUT:-dc-exec}"

echo "Building ${OUT} with ${CC}..."
"${CC}" -O2 -Wall -Wextra -Wno-unused-function -Wno-missing-field-initializers -Wno-sign-compare -Wno-unused-parameter -Wno-incompatible-pointer-types -I. \
    main.c dctf.c graph.c wasm_asm.c host.c host_rq.c host_aq.c wr_std.c wr_parse.c wr_exec.c wr_ext.c wr_simd.c cmp_std.c \
    -lm -o "${OUT}"

echo "Built ./${OUT}"
