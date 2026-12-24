#include "compat.h"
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

/* Minimal dual-compiler smoke test for compat.h / compat.c. */

int main()
{
    char *p;
    char buf[32];
    C_FILE *fp;
    int n;
    char *c_alloc();
    char *c_reallc();
    char *c_mcpy();
    char *c_mset();
    C_FILE *c_open();

    p = c_alloc(16);
    if (!p) {
        c_eputs("alloc fail\n");
        return 1;
    }
    c_mcpy(p, "hello", 6);
    p = c_reallc(p, 16, 32);
    if (!p || c_scmp(p, "hello") != 0 || c_slen(p) != 5) {
        c_eputs("str/realloc fail\n");
        return 1;
    }
    c_free(p);

    fp = c_open("_cmpt.txt", "wb");
    if (!fp) {
        c_eputs("open w fail\n");
        return 1;
    }
    c_write(fp, "abc123", 6);
    c_close(fp);

    fp = c_open("_cmpt.txt", "rb");
    if (!fp) {
        c_eputs("open r fail\n");
        return 1;
    }
    c_mset(buf, 0, 32);
    n = c_read(fp, buf, 6);
    c_close(fp);
    if (n != 6 || c_mcmp(buf, "abc123", 6) != 0) {
        c_eputs("io fail\n");
        return 1;
    }

    c_puts("compat ok\n");
    return 0;
}
