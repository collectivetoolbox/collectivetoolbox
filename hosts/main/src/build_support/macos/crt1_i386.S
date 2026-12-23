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
 * IA-32 Mach-O LC_UNIXTHREAD entry stub for Mac OS X 10.4+ (Darwin 8+).
 *
 * On entry from XNU/dyld, %esp points to argc followed by argv[], NULL,
 * envp[], NULL, and apple[]. Align %esp to 16 bytes as required by the
 * IA-32 Darwin ABI and pass the initial stack pointer to __ctb_darwin_start.
 */
    .section __TEXT,__text,regular,pure_instructions
    .globl start
    .globl _start
    .p2align 4
start:
_start:
    xorl %ebp, %ebp
    movl %esp, %eax
    andl $-16, %esp
    subl $12, %esp
    pushl %eax
    call ___ctb_darwin_start
    hlt
