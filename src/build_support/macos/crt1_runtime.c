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

#include <stdint.h>

/*
 * Process-wide argument/environment globals expected in classic pre-10.8
 * Mach-O main executables on Darwin.
 */
int NXArgc = 0;
char **NXArgv = 0;
char **environ = 0;
const char *__progname = "";

extern int *_NSGetArgc(void);
extern char ***_NSGetArgv(void);
extern char ***_NSGetEnviron(void);
extern void (*mach_init_routine)(void) __attribute__((weak_import));
extern int (*_cthread_init_routine)(void) __attribute__((weak_import));
extern void __keymgr_dwarf2_register_sections(void) __attribute__((weak_import));
extern int main(int argc, char **argv, char **envp, char **apple);
extern void exit(int status) __attribute__((noreturn));

void __ctb_darwin_start(uintptr_t *initial_sp) __attribute__((noreturn));

void __ctb_darwin_start(uintptr_t *initial_sp) {
    int argc = (int)initial_sp[0];
    char **argv = (char **)&initial_sp[1];
    char **envp = &argv[argc + 1];
    char **apple = envp;
    while (*apple != 0) {
        apple++;
    }
    apple++;

    NXArgc = argc;
    NXArgv = argv;
    environ = envp;

    if (argc > 0 && argv[0] != 0) {
        const char *cursor = argv[0];
        const char *base = cursor;
        while (*cursor != '\0') {
            if (*cursor == '/') {
                base = cursor + 1;
            }
            cursor++;
        }
        __progname = base;
    }

    /*
     * On Darwin 8 (Mac OS X 10.4 Tiger), libSystem.B.dylib exports
     * mach_init_routine and _cthread_init_routine to initialize mach_task_self_
     * and pthread state before main(). On Darwin 9+ (10.5+), libSystem's own
     * dyld initializer runs first and clears these pointers (or omits them,
     * handled via weak_import).
     */
    if (&mach_init_routine != 0 && mach_init_routine != 0) {
        mach_init_routine();
    }
    if (&_cthread_init_routine != 0 && _cthread_init_routine != 0) {
        (*_cthread_init_routine)();
    }

    int *ns_argc = _NSGetArgc();
    if (ns_argc != 0) {
        *ns_argc = argc;
    }
    char ***ns_argv = _NSGetArgv();
    if (ns_argv != 0) {
        *ns_argv = argv;
    }
    char ***ns_env = _NSGetEnviron();
    if (ns_env != 0) {
        *ns_env = envp;
    }

    /*
     * Register (__TEXT, __eh_frame) unwind sections across loaded images with
     * Darwin 8/9's keymgr list so libgcc_s.1.dylib can unwind frames.
     */
    if (&__keymgr_dwarf2_register_sections != 0) {
        __keymgr_dwarf2_register_sections();
    }

    int rc = main(argc, argv, envp, apple);
    exit(rc);
}
