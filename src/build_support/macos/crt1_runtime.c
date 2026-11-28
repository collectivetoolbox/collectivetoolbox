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

/*
 * Classic 28-byte (__DATA, __dyld) section recognized by Darwin 8's dyld:
 * - dyld populates `func_lookup` (+4) at launch with its internal lookup entry
 *   point, which our exported `_dyld_func_lookup` function delegates to when
 *   called by `libSystem.B.dylib` (e.g., `NSVersionOfLinkTimeLibrary` inside
 *   `CoreFoundation`'s `_CFExecutableLinkedOnOrAfter`).
 * - Its presence also tells Darwin 8 dyld to defer framework initializers
 *   (such as `CoreFoundation`'s `__CFInitialize`) until after
 *   `mach_init_routine()` has initialized `mach_task_self_` and malloc's
 *   default zone, at which point we invoke
 *   `__dyld_make_delayed_module_initializer_calls`.
 * - On Darwin 9+ (10.5–10.14), dyld continues to honor `(__DATA, __dyld)` for
 *   full 10.4 `crt1.o` backwards compatibility.
 */
struct __ctb_dyld_section {
    uintptr_t lazy_binder;
    int (*func_lookup)(const char *dyld_func_name, void **address);
    uintptr_t reserved[5];
};

__attribute__((section("__DATA,__dyld"), used))
static volatile struct __ctb_dyld_section s_ctb_dyld_section = {
    0, 0, { 0, 0, 0, 0, 0 }
};

int _dyld_func_lookup(const char *dyld_func_name, void **address);

int _dyld_func_lookup(const char *dyld_func_name, void **address) {
    int (*lookup_fn)(const char *, void **) = s_ctb_dyld_section.func_lookup;
    if (lookup_fn != 0) {
        return lookup_fn(dyld_func_name, address);
    }
    if (address != 0) {
        *address = 0;
    }
    return 0;
}

extern int *_NSGetArgc(void);
extern char ***_NSGetArgv(void);
extern char ***_NSGetEnviron(void);
extern char **_NSGetProgname(void);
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
    char **ns_prog = _NSGetProgname();
    if (ns_prog != 0) {
        *ns_prog = (char *)__progname;
    }

    /*
     * Register (__TEXT, __eh_frame) unwind sections across loaded images with
     * Darwin 8/9's keymgr list so libgcc_s.1.dylib can unwind frames.
     */
    if (&__keymgr_dwarf2_register_sections != 0) {
        __keymgr_dwarf2_register_sections();
    }

    int (*lookup_fn)(const char *, void **) = s_ctb_dyld_section.func_lookup;
    if (lookup_fn != 0) {
        void (*run_delayed_inits)(void) = 0;
        lookup_fn(
            "__dyld_make_delayed_module_initializer_calls",
            (void **)&run_delayed_inits
        );
        if (run_delayed_inits != 0) {
            run_delayed_inits();
        }
    }

    int rc = main(argc, argv, envp, apple);
    exit(rc);
}
