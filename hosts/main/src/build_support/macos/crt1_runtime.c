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

#include <stddef.h>
#include <stdint.h>
#include "link.h"
#include "ppc_darwin_abi.h"

/*
 * Process-wide argument/environment globals expected in classic pre-10.8
 * Mach-O main executables on Darwin.
 */
int NXArgc = 0;
char **NXArgv = 0;
char **environ = 0;
const char *__progname = "";

#if defined(__powerpc__) || defined(__ppc__) || defined(__POWERPC__)
/*
 * Patched by `ctb-macho-ld -arch ppc` with the address (in mapped `__LINKEDIT`)
 * and entry count of:
 *   1. `(target_va, nl_ptr_va, addend)` external data fixups (`__ctb_data_fixups_*`),
 *      avoiding `MH_EXECUTE` `extrel` records (which pre-10.2 dyld rejects).
 *   2. Progressive-enhancement dylib install-name table (`__ctb_ppc_dylibs_*`)
 *      and `(slot_va, dylib_idx_and_flags, sym_str_va)` import descriptors
 *      (`__ctb_ppc_imports_*`), allowing a single Mach-O binary to bind native
 *      frameworks when present on newer macOS releases while launching cleanly
 *      on older Darwin / Rhapsody releases where newer frameworks or symbols
 *      do not yet exist.
 */
__attribute__((section(".data"), used)) volatile uint32_t __ctb_data_fixups_va = 0;
__attribute__((section(".data"), used)) volatile uint32_t __ctb_data_fixups_count = 0;
__attribute__((section(".data"), used)) volatile uint32_t __ctb_ppc_dylibs_va = 0;
__attribute__((section(".data"), used)) volatile uint32_t __ctb_ppc_dylibs_count = 0;
__attribute__((section(".data"), used)) volatile uint32_t __ctb_ppc_imports_va = 0;
__attribute__((section(".data"), used)) volatile uint32_t __ctb_ppc_imports_count = 0;
static uint32_t s_ppc_mach_task_self_fallback = 0;

extern char _mh_execute_header[];
extern char __eh_frame_hdr_start[];
extern char __eh_frame_hdr_end[];

int dl_iterate_phdr(
    int (*callback)(struct dl_phdr_info *info, size_t size, void *data),
    void *data
) {
    uintptr_t text_start = (uintptr_t)_mh_execute_header;
    uintptr_t hdr_start = (uintptr_t)__eh_frame_hdr_start;
    uintptr_t hdr_end = (uintptr_t)__eh_frame_hdr_end;
    if (callback == 0 || hdr_end <= hdr_start || hdr_start <= text_start) {
        return 0;
    }
    Elf32_Phdr phdrs[2];
    phdrs[0].p_type = PT_LOAD;
    phdrs[0].p_offset = 0u;
    phdrs[0].p_vaddr = 0u;
    phdrs[0].p_paddr = 0u;
    phdrs[0].p_filesz = (uint32_t)(hdr_start - text_start);
    phdrs[0].p_memsz = (uint32_t)(hdr_start - text_start);
    phdrs[0].p_flags = 5u;
    phdrs[0].p_align = 4096u;
    phdrs[1].p_type = PT_GNU_EH_FRAME;
    phdrs[1].p_offset = (uint32_t)(hdr_start - text_start);
    phdrs[1].p_vaddr = (uint32_t)(hdr_start - text_start);
    phdrs[1].p_paddr = (uint32_t)(hdr_start - text_start);
    phdrs[1].p_filesz = (uint32_t)(hdr_end - hdr_start);
    phdrs[1].p_memsz = (uint32_t)(hdr_end - hdr_start);
    phdrs[1].p_flags = 4u;
    phdrs[1].p_align = 4u;
    struct dl_phdr_info info;
    info.dlpi_addr = (Elf32_Addr)text_start;
    info.dlpi_name = "";
    info.dlpi_phdr = phdrs;
    info.dlpi_phnum = 2u;
    return callback(&info, sizeof(info), data);
}

extern int __ctb_boot_NSIsSymbolNameDefined(const char *symbolName);
extern void *__ctb_boot_NSLookupAndBindSymbol(const char *symbolName);
extern void *__ctb_boot_NSAddressOfSymbol(void *symbol);
extern int __ctb_boot_access(const char *path, int amode);
extern int __ctb_boot_write(int fd, const void *buf, unsigned int nbyte);
extern void __ctb_boot_abort(void) __attribute__((noreturn));
extern void __ctb_boot_exit(int status) __attribute__((noreturn));

void __ctb_ppc_missing_symbol_abort(const char *desc) __attribute__((noreturn));
void __ctb_ppc_missing_symbol_abort(const char *desc) {
    static const char prefix[] =
        "ctb-ppc: unimplemented Darwin symbol on this OS version: ";
    static const char suffix[] = "\n";
    (void)__ctb_boot_write(2, prefix, (unsigned int)(sizeof(prefix) - 1u));
    if (desc != 0) {
        unsigned int len = 0;
        while (desc[len] != '\0') {
            len++;
        }
        if (len > 0) {
            (void)__ctb_boot_write(2, desc, len);
        }
    }
    (void)__ctb_boot_write(2, suffix, 1u);
    __ctb_boot_abort();
}

static void *ctb_ppc_boot_ns_lookup(const char *macho_sym) {
    if (macho_sym == 0 || !__ctb_boot_NSIsSymbolNameDefined(macho_sym)) {
        return 0;
    }
    void *nsym = __ctb_boot_NSLookupAndBindSymbol(macho_sym);
    if (nsym == 0) {
        return 0;
    }
    return __ctb_boot_NSAddressOfSymbol(nsym);
}

static int ctb_ppc_find_substr(const char *hay, const char *needle) {
    for (int i = 0; hay[i] != '\0'; i++) {
        int j = 0;
        while (needle[j] != '\0' && hay[i + j] == needle[j]) {
            j++;
        }
        if (needle[j] == '\0') {
            return i;
        }
    }
    return -1;
}

static int ctb_ppc_framework_alt_path(
    const char *path,
    char *out,
    unsigned int cap
) {
    static const char marker[] = ".framework/Versions/";
    int pos = ctb_ppc_find_substr(path, marker);
    if (pos < 0) {
        return 0;
    }
    int prefix_end = pos + 11; /* includes ".framework/" */
    int last_slash = -1;
    int total_len = 0;
    while (path[total_len] != '\0') {
        if (path[total_len] == '/') {
            last_slash = total_len;
        }
        total_len++;
    }
    if (last_slash < prefix_end) {
        return 0;
    }
    const char *leaf = path + last_slash + 1;
    unsigned int leaf_len = (unsigned int)(total_len - (last_slash + 1));
    if ((unsigned int)prefix_end + leaf_len + 1u > cap) {
        return 0;
    }
    for (int i = 0; i < prefix_end; i++) {
        out[i] = path[i];
    }
    for (unsigned int j = 0; j <= leaf_len; j++) {
        out[(unsigned int)prefix_end + j] = leaf[j];
    }
    return 1;
}

static void *ctb_ppc_open_dylib_one(
    const char *path,
    void *raw_dlopen,
    void *raw_ns_add_img,
    void *raw_ns_add_lib
) {
    if (raw_dlopen != 0) {
        /* RTLD_LAZY (0x1) | RTLD_GLOBAL (0x8) = 9 */
        return CTB_DARWIN_CALL2(void *, raw_dlopen, path, 9);
    }
    if (raw_ns_add_img != 0) {
        /* NSADDIMAGE_OPTION_RETURN_ON_ERROR (1) | WITH_SEARCHING (2) = 3 */
        return CTB_DARWIN_CALL2(void *, raw_ns_add_img, path, 3u);
    }
    if (raw_ns_add_lib != 0) {
        /* Guard with access(R_OK = 4) so pre-10.1 dyld never aborts on missing files. */
        if (__ctb_boot_access(path, 4) == 0) {
            if (CTB_DARWIN_CALL1(int, raw_ns_add_lib, path) != 0) {
                return (void *)(uintptr_t)1;
            }
        }
    }
    return 0;
}

static void *ctb_ppc_open_dylib(
    const char *path,
    void *raw_dlopen,
    void *raw_ns_add_img,
    void *raw_ns_add_lib
) {
    void *h = ctb_ppc_open_dylib_one(
        path, raw_dlopen, raw_ns_add_img, raw_ns_add_lib
    );
    if (h != 0) {
        return h;
    }
    char alt[256];
    if (ctb_ppc_framework_alt_path(path, alt, sizeof(alt))) {
        h = ctb_ppc_open_dylib_one(
            alt, raw_dlopen, raw_ns_add_img, raw_ns_add_lib
        );
    }
    return h;
}

static void ctb_ppc_apply_data_fixups(void) {
    if (__ctb_data_fixups_va != 0 && __ctb_data_fixups_count != 0) {
        const uint32_t *fx = (const uint32_t *)(uintptr_t)__ctb_data_fixups_va;
        uint32_t count = __ctb_data_fixups_count;
        for (uint32_t i = 0; i < count; i++) {
            uint32_t target_va = fx[i * 3u + 0u];
            uint32_t nl_ptr_va = fx[i * 3u + 1u];
            uint32_t addend = fx[i * 3u + 2u];
            uint32_t sym_val = *(const uint32_t *)(uintptr_t)nl_ptr_va;
            *(uint32_t *)(uintptr_t)target_va =
                (sym_val != 0) ? (sym_val + addend) : 0;
        }
    }
}

static int ctb_ppc_streq(const char *a, const char *b) {
    uint32_t i = 0u;
    while (a[i] != '\0' && b[i] != '\0') {
        if (a[i] != b[i]) {
            return 0;
        }
        i++;
    }
    return a[i] == b[i];
}

static void ctb_ppc_resolve_imports_phase(int phase) {
    static void *s_raw_dlopen = 0;
    static void *s_raw_dlsym = 0;
    static void *s_raw_ns_add_img = 0;
    static void *s_raw_ns_lookup_img = 0;
    static void *s_raw_ns_add_lib = 0;
    static void *s_sys_handle = 0;
    static void *s_dylib_handles[64];

    if (__ctb_ppc_imports_va == 0 || __ctb_ppc_imports_count == 0) {
        return;
    }

    if (phase == 0) {
        /*
         * Phase 0 runs BEFORE `mach_init_routine()` and `_cthread_init_routine()`
         * have initialized `malloc`'s default zone and pthread locks on Darwin
         * 7/8 (10.3 Panther / 10.4 Tiger). Resolve `System.framework` symbols
         * strictly via the 7 dyld bootstrap primitives (`ctb_ppc_boot_ns_lookup`)
         * without invoking `dlopen` or `dlsym`.
         */
    } else {
        s_raw_dlopen = ctb_ppc_boot_ns_lookup("_dlopen");
        s_raw_dlsym = ctb_ppc_boot_ns_lookup("_dlsym");
        s_raw_ns_add_img = ctb_ppc_boot_ns_lookup("_NSAddImage");
        s_raw_ns_lookup_img = ctb_ppc_boot_ns_lookup("_NSLookupSymbolInImage");
        s_raw_ns_add_lib = ctb_ppc_boot_ns_lookup("_NSAddLibrary");
        if (s_raw_dlopen != 0 && s_raw_dlsym != 0) {
            s_sys_handle = CTB_DARWIN_CALL2(
                void *, s_raw_dlopen, "/usr/lib/libSystem.B.dylib", 9
            );
            if (s_sys_handle == 0) {
                s_sys_handle = CTB_DARWIN_CALL2(
                    void *,
                    s_raw_dlopen,
                    "/System/Library/Frameworks/System.framework/Versions/B/System",
                    9
                );
            }
        }
        uint32_t dcount = __ctb_ppc_dylibs_count;
        const uint32_t *dvas = (const uint32_t *)(uintptr_t)__ctb_ppc_dylibs_va;
        if (dvas != 0) {
            if (dcount > 64u) {
                dcount = 64u;
            }
            for (uint32_t d = 1u; d < dcount; d++) {
                const char *dpath = (const char *)(uintptr_t)dvas[d];
                s_dylib_handles[d] = ctb_ppc_open_dylib(
                    dpath, s_raw_dlopen, s_raw_ns_add_img, s_raw_ns_add_lib
                );
            }
        }
    }

    const uint32_t *imps = (const uint32_t *)(uintptr_t)__ctb_ppc_imports_va;
    uint32_t icount = __ctb_ppc_imports_count;
    for (uint32_t i = 0; i < icount; i++) {
        uint32_t slot_va = imps[i * 3u + 0u];
        uint32_t meta = imps[i * 3u + 1u];
        uint32_t sym_va = imps[i * 3u + 2u];
        uint32_t dylib_idx = meta >> 16;
        if (phase == 0 && dylib_idx != 0u) {
            continue;
        }
        if (phase != 0 && dylib_idx == 0u) {
            continue;
        }
        const char *macho_sym = (const char *)(uintptr_t)sym_va;
        const char *c_sym = (macho_sym[0] == '_') ? (macho_sym + 1) : macho_sym;
        void *resolved = 0;

        if (phase == 0) {
            resolved = ctb_ppc_boot_ns_lookup(macho_sym);
        } else if (s_raw_dlsym != 0) {
            void *h = (dylib_idx == 0u)
                ? s_sys_handle
                : ((dylib_idx < 64u) ? s_dylib_handles[dylib_idx] : 0);
            if (h != 0 && (intptr_t)h > 0) {
                resolved = CTB_DARWIN_CALL2(void *, s_raw_dlsym, h, c_sym);
            }
            if (resolved == 0 && s_sys_handle != 0 && (intptr_t)s_sys_handle > 0) {
                resolved = CTB_DARWIN_CALL2(void *, s_raw_dlsym, s_sys_handle, c_sym);
            }
            if (resolved == 0) {
                resolved = ctb_ppc_boot_ns_lookup(macho_sym);
            }
        } else {
            if (dylib_idx > 0u
                && dylib_idx < 64u
                && s_raw_ns_lookup_img != 0
                && s_dylib_handles[dylib_idx] != 0) {
                /* NSLOOKUPSYMBOLINIMAGE_OPTION_RETURN_ON_ERROR = 4 */
                void *nsym = CTB_DARWIN_CALL3(
                    void *,
                    s_raw_ns_lookup_img,
                    s_dylib_handles[dylib_idx],
                    macho_sym,
                    4u
                );
                if (nsym != 0) {
                    resolved = __ctb_boot_NSAddressOfSymbol(nsym);
                }
            }
            if (resolved == 0) {
                resolved = ctb_ppc_boot_ns_lookup(macho_sym);
            }
        }

        if (resolved == 0 && (meta & 3u) == 1u) {
            /*
             * Non-weak external data symbol (`kCFAllocatorDefault`,
             * `kCFTypeArrayCallBacks`, `kCFBoolean*`, `kSCPropNetProxies*`,
             * etc.) from a framework not present on this OS version:
             * - `CFBooleanRef` / `CFStringRef` constant globals (`_kCFBoolean*`,
             *   `_kSC*`, `_kSec*`, etc.) hold a non-NULL `CFTypeRef` pointer so
             *   Rust `core-foundation` wrappers (`wrap_under_get_rule` /
             *   `wrap_under_create_rule`) do not panic on `NULL`.
             * - Allocator defaults (`_kCFAllocatorDefault`) and callback /
             *   numeric structs (`*CallBacks`, etc.) read `0` / `NULL`.
             */
            struct ctb_boot_cf_stub {
                uint32_t          magic;
                uint32_t          type_id;
                volatile uint32_t refcount;
                uintptr_t         len;
                const char       *bytes;
            };
            static const char s_ppc_empty_cstr[4] = { 0, 0, 0, 0 };
            static struct ctb_boot_cf_stub s_ppc_dummy_cfstr = {
                0xC7BCF000u, 1u, 0x40000000u, 0u, s_ppc_empty_cstr
            };
            static struct ctb_boot_cf_stub s_ppc_cfbool_false = {
                0xC7BCF000u, 7u, 0x40000000u, 0u, s_ppc_empty_cstr
            };
            static struct ctb_boot_cf_stub s_ppc_cfbool_true = {
                0xC7BCF000u, 7u, 0x40000000u, 1u, s_ppc_empty_cstr
            };
            static const void *const s_ppc_dummy_cfstr_ref = &s_ppc_dummy_cfstr;
            static const void *const s_ppc_cfbool_false_ref = &s_ppc_cfbool_false;
            static const void *const s_ppc_cfbool_true_ref = &s_ppc_cfbool_true;
            static const uint64_t s_ppc_zero_global[8] = { 0 };

            if (ctb_ppc_streq(macho_sym, "_kCFBooleanTrue")) {
                resolved = (void *)(uintptr_t)&s_ppc_cfbool_true_ref;
            } else if (ctb_ppc_streq(macho_sym, "_kCFBooleanFalse")) {
                resolved = (void *)(uintptr_t)&s_ppc_cfbool_false_ref;
            } else if (ctb_ppc_streq(macho_sym, "_mach_task_self_")) {
                resolved = (void *)(uintptr_t)&s_ppc_mach_task_self_fallback;
            } else if (macho_sym[0] == '_' && macho_sym[1] == 'k' && (
                (macho_sym[2] == 'S' && (macho_sym[3] == 'C' || macho_sym[3] == 'e')) ||
                (macho_sym[2] == 'I' && macho_sym[3] == 'O') ||
                (macho_sym[2] == 'C' && macho_sym[3] == 'G') ||
                (macho_sym[2] == 'C' && macho_sym[3] == 'F'
                    && !ctb_ppc_streq(macho_sym, "_kCFAllocatorDefault")
                    && !(macho_sym[4] == 'A' && macho_sym[5] == 'b' && macho_sym[6] == 's'))
            )) {
                int has_callbacks = 0;
                for (uint32_t k = 4u; macho_sym[k] != '\0'; k++) {
                    if (macho_sym[k] == 'C'
                        && macho_sym[k + 1u] == 'a'
                        && macho_sym[k + 2u] == 'l'
                        && macho_sym[k + 3u] == 'l'
                        && macho_sym[k + 4u] == 'B') {
                        has_callbacks = 1;
                        break;
                    }
                }
                resolved = has_callbacks
                    ? (void *)(uintptr_t)s_ppc_zero_global
                    : (void *)(uintptr_t)&s_ppc_dummy_cfstr_ref;
            } else {
                resolved = (void *)(uintptr_t)s_ppc_zero_global;
            }
        }

        *(uint32_t *)(uintptr_t)slot_va = (uint32_t)(uintptr_t)resolved;
    }
}
#endif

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

#ifdef __ELF__
#define CTB_DYLD_SECTION_ATTR __attribute__((section(".dyld_data"), used))
#else
#define CTB_DYLD_SECTION_ATTR __attribute__((section("__DATA,__dyld"), used))
#endif

CTB_DYLD_SECTION_ATTR
static volatile struct __ctb_dyld_section s_ctb_dyld_section = {
    0, 0, { 0, 0, 0, 0, 0 }
};

int _dyld_func_lookup(const char *dyld_func_name, void **address);

int _dyld_func_lookup(const char *dyld_func_name, void **address) {
    int (*lookup_fn)(const char *, void **) = s_ctb_dyld_section.func_lookup;
    if (lookup_fn != 0) {
        return CTB_DARWIN_CALL2(int, lookup_fn, dyld_func_name, address);
    }
    if (address != 0) {
        *address = 0;
    }
    return 0;
}

#ifdef __ELF__
#define CTB_WEAK_IMPORT __attribute__((weak))
#else
#define CTB_WEAK_IMPORT __attribute__((weak_import))
#endif

extern int *_NSGetArgc(void);
extern char ***_NSGetArgv(void);
extern char ***_NSGetEnviron(void);
extern char **_NSGetProgname(void);
extern void (*mach_init_routine)(void) CTB_WEAK_IMPORT;
extern int (*_cthread_init_routine)(void) CTB_WEAK_IMPORT;
#ifndef __ELF__
extern void __keymgr_dwarf2_register_sections(void) CTB_WEAK_IMPORT;
#endif
#ifdef __ELF__
typedef void (*ctb_init_fn_t)(void);
extern ctb_init_fn_t __init_array_start[] __attribute__((visibility("hidden")));
extern ctb_init_fn_t __init_array_end[] __attribute__((visibility("hidden")));
#endif
extern int ctb_user_main(int argc, char **argv, char **envp, char **apple)
    CTB_ASM_SYM("main");
extern void exit(int status) __attribute__((noreturn));

void __ctb_darwin_start(uintptr_t *initial_sp) __attribute__((noreturn));

void __ctb_darwin_start(uintptr_t *initial_sp) {
#if defined(__powerpc__) || defined(__ppc__) || defined(__POWERPC__)
    ctb_ppc_resolve_imports_phase(0);
    ctb_ppc_apply_data_fixups();
    if (initial_sp[0] == 0 && initial_sp[1] != 0 && initial_sp[1] < 0x100000u) {
        initial_sp++;
    }
#endif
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
        CTB_DARWIN_CALL0_VOID(mach_init_routine);
    }
    if (&_cthread_init_routine != 0 && _cthread_init_routine != 0) {
        (void)CTB_DARWIN_CALL0(int, _cthread_init_routine);
    }
#if defined(__powerpc__) || defined(__ppc__) || defined(__POWERPC__)
    {
        void *mts_fn = ctb_ppc_boot_ns_lookup("_mach_task_self");
        if (mts_fn != 0) {
            s_ppc_mach_task_self_fallback = CTB_DARWIN_CALL0(uint32_t, mts_fn);
        }
    }
#endif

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

#if defined(__powerpc__) || defined(__ppc__) || defined(__POWERPC__)
    /*
     * Now that `mach_init_routine`, `_cthread_init_routine`, and `_NSGet*`
     * process state are initialized, load non-System frameworks/dylibs and
     * apply their external data fixups (`kCFAllocatorDefault`, etc.).
     */
    ctb_ppc_resolve_imports_phase(1);
    ctb_ppc_apply_data_fixups();
#endif

#ifndef __ELF__
    /*
     * Register (__TEXT, __eh_frame) unwind sections across loaded images with
     * Darwin 8/9's keymgr list so libgcc_s.1.dylib can unwind frames.
     */
    if (&__keymgr_dwarf2_register_sections != 0) {
        __keymgr_dwarf2_register_sections();
    }
#endif

    int (*lookup_fn)(const char *, void **) = s_ctb_dyld_section.func_lookup;
    if (lookup_fn != 0) {
        void (*run_delayed_inits)(void) = 0;
        (void)CTB_DARWIN_CALL2(
            int,
            lookup_fn,
            "__dyld_make_delayed_module_initializer_calls",
            (void **)&run_delayed_inits
        );
        if (run_delayed_inits != 0) {
            CTB_DARWIN_CALL0_VOID(run_delayed_inits);
        }
    }

#ifdef __ELF__
    for (ctb_init_fn_t *fn = __init_array_start; fn < __init_array_end; fn++) {
        if (*fn != 0 && *fn != (ctb_init_fn_t)(uintptr_t)-1) {
            (*fn)();
        }
    }
#endif

    int rc = ctb_user_main(argc, argv, envp, apple);
    exit(rc);
}
