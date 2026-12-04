// SPDX-License-Identifier: AGPL-3.0-or-later
/*
This file is part of Collective Toolbox, a database and document workspace and utilities.
Copyright (C) 2026 Collective Toolbox Developers
Contact: info@collectivetoolbox.com

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version.

This program is distributed in the hope that it will be useful, but WITHOUT ANY
WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR
A PARTICULAR PURPOSE.  See the GNU Affero General Public License for more details.

You should have received a copy of the GNU Affero General Public License along
with this program.  If not, see <https://www.gnu.org/licenses/>.
*/

//! Fail-closed Darwin 32-bit PowerPC external symbol signature registry and
//! SVR4-to-PowerOpen assembly thunk generator.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::fmt::Write as _;

/// Parameter classification for SVR4-to-PowerOpen 32-bit PowerPC calls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PpcArgKind {
    /// 32-bit integer, enum, boolean, or pointer (`r3..r10` in both ABIs).
    Gpr32,
    /// 64-bit integer (`long long`, `off_t`, `uint64_t`).
    /// SVR4 aligns to even-odd GPR pairs; PowerOpen packs into consecutive
    /// GPRs/words without skipping an odd register.
    I64,
    /// 32-bit IEEE float (`f1..f8` in SVR4; `f1..f13` + 1 shadow GPR word in
    /// PowerOpen).
    F32,
    /// 64-bit IEEE double (`f1..f8` in SVR4; `f1..f13` + 2 shadow GPR words in
    /// PowerOpen).
    F64,
    /// Small C struct passed by pointer in SVR4 (`1` GPR) and by value in `n`
    /// consecutive 32-bit words in PowerOpen (e.g., `CFRange`,
    /// `mach_timespec_t`).
    StructWords(u8),
}

/// Return value classification for 32-bit PowerPC calls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PpcRetKind {
    /// `void`.
    Void,
    /// 32-bit integer or pointer (`r3` in both ABIs).
    Gpr32,
    /// 64-bit integer (`r3:r4` in both ABIs).
    I64,
    /// 32-bit float (`f1` in both ABIs).
    F32,
    /// 64-bit double (`f1` in both ABIs).
    F64,
}

/// Complete ABI signature of an imported PowerOpen Darwin function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PpcFnSig {
    /// Ordered parameter classifications.
    pub params: &'static [PpcArgKind],
    /// Return type classification.
    pub ret: PpcRetKind,
}

/// Classification of an external Mach-O symbol imported from a Darwin dylib.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PpcSymbolSpec {
    /// External global variable (`STT_OBJECT`, bound via `PPC_RELOC_VANILLA`).
    Data,
    /// External PowerOpen C function requiring an SVR4-to-PowerOpen call thunk.
    Func(PpcFnSig),
}

const GPR0: &[PpcArgKind] = &[];
const GPR1: &[PpcArgKind] = &[PpcArgKind::Gpr32];
const GPR2: &[PpcArgKind] = &[PpcArgKind::Gpr32; 2];
const GPR3: &[PpcArgKind] = &[PpcArgKind::Gpr32; 3];
const GPR4: &[PpcArgKind] = &[PpcArgKind::Gpr32; 4];
const GPR5: &[PpcArgKind] = &[PpcArgKind::Gpr32; 5];
const GPR6: &[PpcArgKind] = &[PpcArgKind::Gpr32; 6];
const GPR7: &[PpcArgKind] = &[PpcArgKind::Gpr32; 7];
const GPR8: &[PpcArgKind] = &[PpcArgKind::Gpr32; 8];

const fn fn_gpr(params: &'static [PpcArgKind]) -> PpcSymbolSpec {
    PpcSymbolSpec::Func(PpcFnSig {
        params,
        ret: PpcRetKind::Gpr32,
    })
}

const fn fn_void(params: &'static [PpcArgKind]) -> PpcSymbolSpec {
    PpcSymbolSpec::Func(PpcFnSig {
        params,
        ret: PpcRetKind::Void,
    })
}

/// Looks up the audited PowerOpen ABI specification for a canonical Mach-O
/// symbol name (with leading `_`, after stripping `$UNIX2003` / `$1050` /
/// `$NOCANCEL` / `$DARWIN_EXTSN` compatibility suffixes).
///
/// Returns `None` for any un-audited symbol so the linker fails closed with an
/// explicit diagnostic rather than emitting a potentially wrong ABI thunk.
#[must_use]
#[allow(
    clippy::too_many_lines,
    reason = "Exhaustive fail-closed Darwin symbol signature table"
)]
pub fn lookup_ppc_darwin_symbol(canonical_sym: &[u8]) -> Option<PpcSymbolSpec> {
    // 1. External data globals (`const CFStringRef kCF*`, `FILE *__std*p`, etc.)
    if canonical_sym.starts_with(b"_kCF")
        || canonical_sym.starts_with(b"_kSC")
        || canonical_sym.starts_with(b"_kIO")
        || canonical_sym.starts_with(b"_kCG")
        || canonical_sym.starts_with(b"_kSec")
        || canonical_sym.starts_with(b"_errSec")
        || canonical_sym.starts_with(b"_CSSMOID_")
    {
        return Some(PpcSymbolSpec::Data);
    }

    match canonical_sym {
        b"___stdinp"
        | b"___stdoutp"
        | b"___stderrp"
        | b"__FE_DFL_ENV"
        | b"__FE_DFL_DISABLE_DENORMS_ENV"
        | b"_environ"
        | b"_daylight"
        | b"_timezone"
        | b"_tzname"
        | b"_h_errno"
        | b"_optarg"
        | b"_optind"
        | b"_opterr"
        | b"_optopt"
        | b"_optreset"
        | b"_suboptarg"
        | b"_mach_init_routine"
        | b"__cthread_init_routine"
        | b"_mach_task_self_"
        | b"_vm_page_size"
        | b"_vm_page_mask"
        | b"_vm_page_shift" => return Some(PpcSymbolSpec::Data),
        _ => {}
    }

    // 2. Functions with 64-bit integer (`off_t` / `uint64_t`) parameters or returns.
    match canonical_sym {
        b"_lseek" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: &[
                    PpcArgKind::Gpr32,
                    PpcArgKind::I64,
                    PpcArgKind::Gpr32,
                ],
                ret: PpcRetKind::I64,
            }));
        }
        b"_fseeko" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: &[
                    PpcArgKind::Gpr32,
                    PpcArgKind::I64,
                    PpcArgKind::Gpr32,
                ],
                ret: PpcRetKind::Gpr32,
            }));
        }
        b"_ftello" | b"_atoll" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: GPR1,
                ret: PpcRetKind::I64,
            }));
        }
        b"_strtoll" | b"_strtoull" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: GPR3,
                ret: PpcRetKind::I64,
            }));
        }
        b"_pread" | b"_pwrite" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: &[
                    PpcArgKind::Gpr32,
                    PpcArgKind::Gpr32,
                    PpcArgKind::Gpr32,
                    PpcArgKind::I64,
                ],
                ret: PpcRetKind::Gpr32,
            }));
        }
        b"_mmap" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: &[
                    PpcArgKind::Gpr32,
                    PpcArgKind::Gpr32,
                    PpcArgKind::Gpr32,
                    PpcArgKind::Gpr32,
                    PpcArgKind::Gpr32,
                    PpcArgKind::I64,
                ],
                ret: PpcRetKind::Gpr32,
            }));
        }
        b"_ftruncate" | b"_truncate" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: &[PpcArgKind::Gpr32, PpcArgKind::I64],
                ret: PpcRetKind::Gpr32,
            }));
        }
        b"_sendfile" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: &[
                    PpcArgKind::Gpr32,
                    PpcArgKind::Gpr32,
                    PpcArgKind::I64,
                    PpcArgKind::Gpr32,
                    PpcArgKind::Gpr32,
                    PpcArgKind::Gpr32,
                ],
                ret: PpcRetKind::Gpr32,
            }));
        }
        b"_mach_absolute_time" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: GPR0,
                ret: PpcRetKind::I64,
            }));
        }
        b"___udivdi3" | b"___umoddi3" | b"___divdi3" | b"___moddi3"
        | b"___muldi3" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: &[PpcArgKind::I64, PpcArgKind::I64],
                ret: PpcRetKind::I64,
            }));
        }
        _ => {}
    }

    // 3. Functions taking small C structs by value (`CFRange`, `mach_timespec_t`).
    match canonical_sym {
        b"_semaphore_timedwait" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: &[PpcArgKind::Gpr32, PpcArgKind::StructWords(2)],
                ret: PpcRetKind::Gpr32,
            }));
        }
        b"_CFDataGetBytes" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: &[
                    PpcArgKind::Gpr32,
                    PpcArgKind::StructWords(2),
                    PpcArgKind::Gpr32,
                ],
                ret: PpcRetKind::Void,
            }));
        }
        b"_CFStringGetBytes" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: &[
                    PpcArgKind::Gpr32,
                    PpcArgKind::StructWords(2),
                    PpcArgKind::Gpr32,
                    PpcArgKind::Gpr32,
                    PpcArgKind::Gpr32,
                    PpcArgKind::Gpr32,
                    PpcArgKind::Gpr32,
                    PpcArgKind::Gpr32,
                ],
                ret: PpcRetKind::Gpr32,
            }));
        }
        b"_CFStringCreateWithSubstring" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: &[
                    PpcArgKind::Gpr32,
                    PpcArgKind::Gpr32,
                    PpcArgKind::StructWords(2),
                ],
                ret: PpcRetKind::Gpr32,
            }));
        }
        _ => {}
    }

    // 4. Floating-point (`libm` and `CFDate`) functions.
    match canonical_sym {
        b"_CFDateCreate" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: &[PpcArgKind::Gpr32, PpcArgKind::F64],
                ret: PpcRetKind::Gpr32,
            }));
        }
        b"_CFDateGetAbsoluteTime" | b"_atof" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: GPR1,
                ret: PpcRetKind::F64,
            }));
        }
        b"_CFDateGetTimeIntervalSinceDate" | b"_difftime" | b"_strtod" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: GPR2,
                ret: PpcRetKind::F64,
            }));
        }
        b"_strtof" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: GPR2,
                ret: PpcRetKind::F32,
            }));
        }
        b"_acos" | b"_acosh" | b"_asin" | b"_asinh" | b"_atan" | b"_atanh"
        | b"_cbrt" | b"_ceil" | b"_cos" | b"_cosh" | b"_erf" | b"_erfc"
        | b"_exp" | b"_exp2" | b"_expm1" | b"___exp10" | b"_fabs"
        | b"_floor" | b"_j0" | b"_j1" | b"_lgamma" | b"_log" | b"_log10"
        | b"_log1p" | b"_log2" | b"_nearbyint" | b"_rint" | b"_round"
        | b"_sin" | b"_sinh" | b"_sqrt" | b"_tan" | b"_tanh" | b"_tgamma"
        | b"_trunc" | b"_y0" | b"_y1" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: &[PpcArgKind::F64],
                ret: PpcRetKind::F64,
            }));
        }
        b"_atan2" | b"_copysign" | b"_fdim" | b"_fmax" | b"_fmin"
        | b"_fmod" | b"_hypot" | b"_nextafter" | b"_pow" | b"_remainder" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: &[PpcArgKind::F64, PpcArgKind::F64],
                ret: PpcRetKind::F64,
            }));
        }
        b"_fma" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: &[PpcArgKind::F64, PpcArgKind::F64, PpcArgKind::F64],
                ret: PpcRetKind::F64,
            }));
        }
        b"_frexp" | b"_ldexp" | b"_modf" | b"_scalbn" | b"_scalbln"
        | b"_lgamma_r" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: &[PpcArgKind::F64, PpcArgKind::Gpr32],
                ret: PpcRetKind::F64,
            }));
        }
        b"_jn" | b"_yn" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: &[PpcArgKind::Gpr32, PpcArgKind::F64],
                ret: PpcRetKind::F64,
            }));
        }
        b"_remquo" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: &[PpcArgKind::F64, PpcArgKind::F64, PpcArgKind::Gpr32],
                ret: PpcRetKind::F64,
            }));
        }
        b"_ilogb" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: &[PpcArgKind::F64],
                ret: PpcRetKind::Gpr32,
            }));
        }
        b"_acosf" | b"_acoshf" | b"_asinf" | b"_asinhf" | b"_atanf"
        | b"_atanhf" | b"_cbrtf" | b"_ceilf" | b"_cosf" | b"_coshf"
        | b"_erff" | b"_erfcf" | b"_expf" | b"_exp2f" | b"_expm1f"
        | b"___exp10f" | b"_fabsf" | b"_floorf" | b"_lgammaf" | b"_logf"
        | b"_log10f" | b"_log1pf" | b"_log2f" | b"_nearbyintf" | b"_rintf"
        | b"_roundf" | b"_sinf" | b"_sinhf" | b"_sqrtf" | b"_tanf"
        | b"_tanhf" | b"_tgammaf" | b"_truncf" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: &[PpcArgKind::F32],
                ret: PpcRetKind::F32,
            }));
        }
        b"_atan2f" | b"_copysignf" | b"_fdimf" | b"_fmaxf" | b"_fminf"
        | b"_fmodf" | b"_hypotf" | b"_nextafterf" | b"_powf"
        | b"_remainderf" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: &[PpcArgKind::F32, PpcArgKind::F32],
                ret: PpcRetKind::F32,
            }));
        }
        b"_fmaf" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: &[PpcArgKind::F32, PpcArgKind::F32, PpcArgKind::F32],
                ret: PpcRetKind::F32,
            }));
        }
        b"_frexpf" | b"_ldexpf" | b"_modff" | b"_scalbnf" | b"_scalblnf"
        | b"_lgammaf_r" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: &[PpcArgKind::F32, PpcArgKind::Gpr32],
                ret: PpcRetKind::F32,
            }));
        }
        b"_remquof" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: &[PpcArgKind::F32, PpcArgKind::F32, PpcArgKind::Gpr32],
                ret: PpcRetKind::F32,
            }));
        }
        b"_ilogbf" => {
            return Some(PpcSymbolSpec::Func(PpcFnSig {
                params: &[PpcArgKind::F32],
                ret: PpcRetKind::Gpr32,
            }));
        }
        _ => {}
    }

    // 5. Pure 32-bit GPR/pointer Darwin functions (`<= 8` GPR args, `void` or `Gpr32` return).
    match canonical_sym {
        // 0-arg void
        b"_abort" | b"_closelog" | b"_endgrent" | b"_endpwent" | b"_pause"
        | b"_sched_yield" | b"_setgrent" | b"_setpwent" | b"_sync"
        | b"_tzset" | b"_CFTimeZoneResetSystem" => Some(fn_void(GPR0)),

        // 0-arg GPR32
        b"_arc4random"
        | b"_dlerror"
        | b"__dyld_image_count"
        | b"___error"
        | b"_fork"
        | b"_getegid"
        | b"_geteuid"
        | b"_getgid"
        | b"_getgrent"
        | b"_getlogin"
        | b"_getpgrp"
        | b"_getpid"
        | b"_getppid"
        | b"_getpwent"
        | b"_getuid"
        | b"_if_nameindex"
        | b"_kqueue"
        | b"_localeconv"
        | b"_mach_host_self"
        | b"_mach_task_self"
        | b"_mach_thread_self"
        | b"__NSGetArgc"
        | b"__NSGetArgv"
        | b"__NSGetEnviron"
        | b"__NSGetProgname"
        | b"_clock"
        | b"_pthread_self"
        | b"_setsid"
        | b"_CFArrayGetTypeID"
        | b"_CFBooleanGetTypeID"
        | b"_CFDataGetTypeID"
        | b"_CFDateGetTypeID"
        | b"_CFDictionaryGetTypeID"
        | b"_CFErrorGetTypeID"
        | b"_CFNullGetTypeID"
        | b"_CFNumberGetTypeID"
        | b"_CFStringGetSystemEncoding"
        | b"_CFStringGetTypeID"
        | b"_CFTimeZoneCopyDefault"
        | b"_CFTimeZoneCopySystem"
        | b"_CFURLGetTypeID"
        | b"_CGMainDisplayID"
        | b"_NSApplicationLoad"
        | b"_NSGetUncaughtExceptionHandler" => Some(fn_gpr(GPR0)),

        // 1-arg void
        b"__exit"
        | b"_exit"
        | b"_clearerr"
        | b"_free"
        | b"_freeaddrinfo"
        | b"_freeifaddrs"
        | b"_if_freenameindex"
        | b"_perror"
        | b"_rewind"
        | b"_rewinddir"
        | b"_srandom"
        | b"_CFRelease" => Some(fn_void(GPR1)),

        // 1-arg GPR32
        b"_abs"
        | b"_NSAddLibrary"
        | b"_acl_free"
        | b"_acl_from_text"
        | b"_acl_size"
        | b"_acl_valid"
        | b"_alarm"
        | b"_atoi"
        | b"_atol"
        | b"_cfgetispeed"
        | b"_cfgetospeed"
        | b"_cfmakeraw"
        | b"_chdir"
        | b"_chroot"
        | b"_close"
        | b"_closedir"
        | b"_dlclose"
        | b"_dup"
        | b"__dyld_get_image_header"
        | b"__dyld_get_image_name"
        | b"__dyld_get_image_vmaddr_slide"
        | b"_fchdir"
        | b"_fclose"
        | b"_feof"
        | b"_ferror"
        | b"_fflush"
        | b"_fgetc"
        | b"_fileno"
        | b"_fsync"
        | b"_ftell"
        | b"_gai_strerror"
        | b"_getc"
        | b"_getenv"
        | b"_getpgid"
        | b"_getsid"
        | b"_hstrerror"
        | b"_if_nametoindex"
        | b"_isalnum"
        | b"_isalpha"
        | b"_isatty"
        | b"_iscntrl"
        | b"_isdigit"
        | b"_islower"
        | b"_isprint"
        | b"_ispunct"
        | b"_isspace"
        | b"_isupper"
        | b"_isxdigit"
        | b"_labs"
        | b"_mach_error_string"
        | b"_malloc"
        | b"_mktime"
        | b"_mlockall"
        | b"_nice"
        | b"_nl_langinfo"
        | b"_opendir"
        | b"_pipe"
        | b"_pthread_attr_destroy"
        | b"_pthread_attr_init"
        | b"_pthread_cond_broadcast"
        | b"_pthread_cond_destroy"
        | b"_pthread_cond_signal"
        | b"_pthread_detach"
        | b"_pthread_get_stackaddr_np"
        | b"_pthread_get_stacksize_np"
        | b"_pthread_getspecific"
        | b"_pthread_mach_thread_np"
        | b"_pthread_mutex_destroy"
        | b"_pthread_mutex_lock"
        | b"_pthread_mutex_trylock"
        | b"_pthread_mutex_unlock"
        | b"_pthread_mutexattr_destroy"
        | b"_pthread_mutexattr_init"
        | b"_pthread_rwlock_destroy"
        | b"_pthread_rwlock_rdlock"
        | b"_pthread_rwlock_tryrdlock"
        | b"_NSAddressOfSymbol"
        | b"_NSIsSymbolNameDefined"
        | b"_NSLookupAndBindSymbol"
        | b"_pthread_rwlock_trywrlock"
        | b"_pthread_rwlock_unlock"
        | b"_pthread_rwlock_wrlock"
        | b"_putchar"
        | b"_putenv"
        | b"_puts"
        | b"_raise"
        | b"_readdir"
        | b"_remove"
        | b"_rmdir"
        | b"_sched_get_priority_max"
        | b"_sched_get_priority_min"
        | b"_sem_close"
        | b"_sem_post"
        | b"_sem_trywait"
        | b"_sem_unlink"
        | b"_sem_wait"
        | b"_semaphore_signal"
        | b"_semaphore_wait"
        | b"_setegid"
        | b"_seteuid"
        | b"_setgid"
        | b"_setlogmask"
        | b"_setuid"
        | b"_shm_unlink"
        | b"_sigemptyset"
        | b"_sigfillset"
        | b"_sleep"
        | b"_strdup"
        | b"_strerror"
        | b"_strlen"
        | b"_strsignal"
        | b"_sysconf"
        | b"_system"
        | b"_tcdrain"
        | b"_tcgetpgrp"
        | b"_telldir"
        | b"_time"
        | b"_times"
        | b"_tolower"
        | b"_toupper"
        | b"_umask"
        | b"_uname"
        | b"_unlink"
        | b"_unsetenv"
        | b"_usleep"
        | b"_valloc"
        | b"_CFArrayGetCount"
        | b"_CFBooleanGetValue"
        | b"_CFDataGetBytePtr"
        | b"_CFDataGetLength"
        | b"_CFDictionaryGetCount"
        | b"_CFErrorCopyDescription"
        | b"_CFErrorGetCode"
        | b"_CFGetTypeID"
        | b"_CFRetain"
        | b"_CFStringGetLength"
        | b"_ffs"
        | b"_fls"
        | b"_CFTimeZoneGetName"
        | b"_IOIteratorNext"
        | b"_IOObjectRelease"
        | b"_IOServiceMatching"
        | b"_SCDynamicStoreCopyProxies"
        | b"_GetCurrentProcess"
        | b"_SetFrontProcess"
        | b"_CGDisplayPixelsHigh"
        | b"_objc_getClass"
        | b"_sel_registerName" => Some(fn_gpr(GPR1)),

        // 2-arg void
        b"_arc4random_buf"
        | b"___bzero"
        | b"_bzero"
        | b"_openlog"
        | b"_seekdir"
        | b"_setbuf" => Some(fn_void(GPR2)),

        // 3-arg void
        b"_bcopy" => Some(fn_void(GPR3)),

        // 2-arg GPR32
        b"_access"
        | b"_putc"
        | b"_ungetc"
        | b"_acl_copy_int"
        | b"_acl_delete_def_file"
        | b"_acl_get_file"
        | b"_acl_to_text"
        | b"_calloc"
        | b"_cfsetispeed"
        | b"_cfsetospeed"
        | b"_chflags"
        | b"_chmod"
        | b"_creat"
        | b"_dladdr"
        | b"_dlopen"
        | b"_dlsym"
        | b"_dup2"
        | b"_execv"
        | b"_execvp"
        | b"_fchmod"
        | b"_flock"
        | b"_fopen"
        | b"_fpathconf"
        | b"_fputc"
        | b"_fputs"
        | b"_fstat"
        | b"_fstat$INODE64"
        | b"_fstatfs"
        | b"_fstatfs$INODE64"
        | b"_fstatvfs"
        | b"_futimes"
        | b"_getcwd"
        | b"_getgroups"
        | b"_getifaddrs"
        | b"_getitimer"
        | b"_getloadavg"
        | b"_getmntinfo"
        | b"_getmntinfo$INODE64"
        | b"_getpriority"
        | b"_getprotobyname"
        | b"_getrlimit"
        | b"_getrusage"
        | b"_getservbyname"
        | b"_getservbyport"
        | b"_gettimeofday"
        | b"_gmtime_r"
        | b"_if_indextoname"
        | b"_kill"
        | b"_killpg"
        | b"_link"
        | b"_listen"
        | b"_localtime_r"
        | b"_lstat"
        | b"_lstat$INODE64"
        | b"_mach_port_deallocate"
        | b"_mach_timebase_info"
        | b"_mkdir"
        | b"_mkfifo"
        | b"_munmap"
        | b"_nanosleep"
        | b"__NSGetExecutablePath"
        | b"_pathconf"
        | b"_pthread_attr_setstacksize"
        | b"_pthread_cond_wait"
        | b"_pthread_join"
        | b"_pthread_mutex_init"
        | b"_pthread_mutexattr_settype"
        | b"_pthread_rwlock_init"
        | b"_pthread_setspecific"
        | b"_realloc"
        | b"_rename"
        | b"_semaphore_destroy"
        | b"_setgroups"
        | b"_sethostname"
        | b"_setlocale"
        | b"_setpgid"
        | b"_setregid"
        | b"_setreuid"
        | b"_setrlimit"
        | b"_settimeofday"
        | b"_shutdown"
        | b"_sigaddset"
        | b"_sigaltstack"
        | b"_sigdelset"
        | b"_siginterrupt"
        | b"_sigismember"
        | b"_socketpair" // wait: socketpair is 4 args, handled below!
        if canonical_sym != b"_socketpair" => Some(fn_gpr(GPR2)),

        b"_stat"
        | b"_stat$INODE64"
        | b"_statfs"
        | b"_statfs$INODE64"
        | b"_statvfs"
        | b"_index"
        | b"_rindex"
        | b"_stpcpy"
        | b"_strcasecmp"
        | b"_strcasestr"
        | b"_strchr"
        | b"_strcmp"
        | b"_strcoll"
        | b"_strnlen"
        | b"_strrchr"
        | b"_strsep"
        | b"_strstr"
        | b"_symlink"
        | b"_tcflow"
        | b"_tcflush"
        | b"_tcgetattr"
        | b"_tcsendbreak"
        | b"_tcsetpgrp"
        | b"_utimes"
        | b"_CFArrayGetValueAtIndex"
        | b"_CFDictionaryContainsKey"
        | b"_CFDictionaryGetValue"
        | b"_CFEqual"
        | b"_CFPreferencesCopyAppValue"
        | b"_CFStringGetCStringPtr"
        | b"_IORegistryEntryGetName"
        | b"_SecCopyErrorMessageString"
        | b"_SecTrustSetAnchorCertificates"
        | b"_SecTrustSetVerifyDate"
        | b"_TransformProcessType" => Some(fn_gpr(GPR2)),

        // 3-arg GPR32
        b"_accept"
        | b"_acl_copy_ext"
        | b"_acl_set_file"
        | b"_bcmp"
        | b"_bind"
        | b"_chown"
        | b"_confstr"
        | b"_connect"
        | b"_exchangedata"
        | b"_execve"
        | b"_fchown"
        | b"_fgets"
        | b"_fseek"
        | b"_getfsstat"
        | b"_getfsstat$INODE64"
        | b"_getpeername"
        | b"_getsockname"
        | b"_lchown"
        | b"_madvise"
        | b"_memchr"
        | b"_memcmp"
        | b"_memcpy"
        | b"_memmove"
        | b"_memset"
        | b"_mknod"
        | b"_mprotect"
        | b"_msync"
        | b"_poll"
        | b"_pthread_cond_timedwait"
        | b"_pthread_cond_timedwait_relative_np"
        | b"_pthread_sigmask"
        | b"_read"
        | b"_readdir_r"
        | b"_readlink"
        | b"_readv"
        | b"_recvmsg"
        | b"_removexattr"
        | b"_sendmsg"
        | b"_setenv"
        | b"_setitimer"
        | b"_setpriority"
        | b"_sigprocmask"
        | b"_socket"
        | b"_strerror_r"
        | b"_stpncpy"
        | b"_strlcat"
        | b"_strlcpy"
        | b"_strncasecmp"
        | b"_strncmp"
        | b"_strtol"
        | b"_strtoul"
        | b"_strxfrm"
        | b"_timingsafe_bcmp"
        | b"_tcsetattr"
        | b"_task_for_pid"
        | b"_task_threads"
        | b"_ttyname_r"
        | b"_vm_deallocate"
        | b"_waitpid"
        | b"_write"
        | b"_writev"
        | b"_CFDataCreate"
        | b"_CFDictionaryGetValueIfPresent"
        | b"_CFNumberCreate"
        | b"_CFNumberGetValue"
        | b"_CFStringCreateWithCString"
        | b"_IOServiceGetMatchingServices"
        | b"_SecTrustCreateWithCertificates" => Some(fn_gpr(GPR3)),

        // 4-arg void
        b"___assert_rtn" => Some(fn_void(GPR4)),

        // 4-arg GPR32
        b"_flistxattr"
        | b"_fread"
        | b"_fwrite"
        | b"_getaddrinfo"
        | b"_host_statistics"
        | b"_listxattr"
        | b"_memmem"
        | b"_recv"
        | b"_semaphore_create"
        | b"_send"
        | b"_setvbuf"
        | b"_socketpair"
        | b"_strftime"
        | b"_sysctlbyname"
        | b"_thread_get_state"
        | b"_CFArrayCreate"
        | b"_CFStringGetCString"
        | b"_CFURLCreateFromFileSystemRepresentation"
        | b"_IORegistryEntryCreateCFProperty" => Some(fn_gpr(GPR4)),

        // 5-arg GPR32
        b"_getattrlist"
        | b"_getgrgid_r"
        | b"_getgrnam_r"
        | b"_getpwnam_r"
        | b"_getpwuid_r"
        | b"_getsockopt"
        | b"_host_processor_info"
        | b"_openpty"
        | b"_select"
        | b"_setattrlist"
        | b"_setsockopt"
        | b"_CFStringCreateWithBytes"
        | b"_SCDynamicStoreCreateWithOptions" => Some(fn_gpr(GPR5)),

        // 6-arg GPR32 (also fast-path for `<= 8` GPR-only `objc_msgSend` dispatches)
        b"_fgetxattr"
        | b"_fsetxattr"
        | b"_getxattr"
        | b"_kevent"
        | b"_objc_msgSend"
        | b"_recvfrom"
        | b"_sendto"
        | b"_setxattr"
        | b"_sysctl"
        | b"_CFDictionaryCreate"
        | b"_CFStringCreateWithBytesNoCopy"
        | b"_CFURLGetFileSystemRepresentation" => Some(fn_gpr(GPR6)),

        // 7-arg GPR32
        b"_getnameinfo" => Some(fn_gpr(GPR7)),

        // Unused or empty-8-arg slot
        b"__ctb_unused_gpr8_placeholder" => Some(fn_gpr(GPR8)),

        _ => None,
    }
}

/// Returns `true` if `sig` requires explicit register/stack remapping between
/// SVR4 and PowerOpen (rather than passing `r3..r10` and `f1..f8` unchanged).
#[must_use]
pub fn sig_needs_arg_shuffle(sig: &PpcFnSig) -> bool {
    let mut gpr_count: usize = 0;
    let mut fpr_count: usize = 0;
    let mut seen_fp = false;

    for param in sig.params {
        match param {
            PpcArgKind::Gpr32 => {
                if seen_fp {
                    // Any GPR after an FP param shifts GPR indices in PowerOpen!
                    return true;
                }
                gpr_count = gpr_count.saturating_add(1);
                if gpr_count > 8 {
                    return true;
                }
            }
            PpcArgKind::F32 | PpcArgKind::F64 => {
                seen_fp = true;
                if gpr_count > 0 {
                    // FP after GPR: e.g. `(Gpr32, F64)` (`CFDateCreate`) passes
                    // `r3` + `f1` in both ABIs ONLY if no subsequent GPR exists
                    // and `po_word_idx` stays <= 8; keep general path for clarity!
                    return true;
                }
                fpr_count = fpr_count.saturating_add(1);
                if fpr_count > 8 {
                    return true;
                }
            }
            PpcArgKind::I64 | PpcArgKind::StructWords(_) => {
                return true;
            }
        }
    }
    false
}

fn align_up_usize(val: usize, align: usize) -> Result<usize> {
    let mask = align.checked_sub(1).context("align must be non-zero")?;
    let added = val.checked_add(mask).context("alignment overflow")?;
    Ok(added & !mask)
}

/// Emits big-endian 32-bit PowerPC assembly for an SVR4-callable function
/// `elf_sym` that loads a Mach-O symbol pointer `nl_ptr_label` and invokes the
/// target PowerOpen Darwin function with translated arguments and a compliant
/// PowerOpen stack frame.
///
/// When `unres_trap` is `Some((trap_label, msg_label))`, emits a predicted-not-taken
/// NULL guard (`cmpwi 12, 0; beq- {trap_label}`) that invokes
/// `__ctb_ppc_missing_symbol_abort` with `msg_label` instead of branching to `0`.
///
/// # Errors
/// Returns an error if frame offset calculations overflow.
pub fn emit_svr4_to_poweropen_thunk_asm(
    elf_sym: &str,
    nl_ptr_label: &str,
    sig: &PpcFnSig,
) -> Result<String> {
    emit_svr4_to_poweropen_thunk_asm_ext(elf_sym, nl_ptr_label, sig, None)
}

/// Extended variant of [`emit_svr4_to_poweropen_thunk_asm`] supporting an
/// optional out-of-line unresolved-symbol diagnostic trap.
///
/// # Errors
/// Returns an error if frame offset calculations overflow.
pub fn emit_svr4_to_poweropen_thunk_asm_ext(
    elf_sym: &str,
    nl_ptr_label: &str,
    sig: &PpcFnSig,
    unres_trap: Option<(&str, &str)>,
) -> Result<String> {
    let mut asm = String::with_capacity(512);
    writeln!(asm, ".globl \"{elf_sym}\"")?;
    writeln!(asm, ".type \"{elf_sym}\", @function")?;
    writeln!(asm, ".p2align 2")?;
    writeln!(asm, "\"{elf_sym}\":")?;

    if !sig_needs_arg_shuffle(sig) {
        // Fast path: incoming `r3..r10` and `f1..f8` already match PowerOpen.
        // Allocate a 64-byte PowerOpen frame (24 linkage + 32 param save + 8 local).
        writeln!(asm, "    mflr 0")?;
        writeln!(asm, "    stw 0, 4(1)")?;
        writeln!(asm, "    stwu 1, -64(1)")?;
        writeln!(asm, "    stw 2, 56(1)")?;
        writeln!(asm, "    lis 12, {nl_ptr_label}@ha")?;
        writeln!(asm, "    lwz 12, {nl_ptr_label}@l(12)")?;
        if let Some((trap_lbl, _)) = unres_trap {
            writeln!(asm, "    cmpwi 12, 0")?;
            writeln!(asm, "    beq- {trap_lbl}")?;
        }
        writeln!(asm, "    mtctr 12")?;
        writeln!(asm, "    bctrl")?;
        writeln!(asm, "    lwz 2, 56(1)")?;
        writeln!(asm, "    addi 1, 1, 64")?;
        writeln!(asm, "    lwz 0, 4(1)")?;
        writeln!(asm, "    mtlr 0")?;
        writeln!(asm, "    blr")?;
        if let Some((trap_lbl, msg_lbl)) = unres_trap {
            writeln!(asm, "{trap_lbl}:")?;
            writeln!(asm, "    lwz 2, 56(1)")?;
            writeln!(asm, "    lis 3, {msg_lbl}@ha")?;
            writeln!(asm, "    addi 3, 3, {msg_lbl}@l")?;
            writeln!(asm, "    bl __ctb_ppc_missing_symbol_abort@PLT")?;
            writeln!(asm, "    trap")?;
        }
        return Ok(asm);
    }

    // Compute total PowerOpen parameter words (`min 8` = 32 bytes).
    let mut po_total_words: usize = 0;
    for param in sig.params {
        let words: usize = match param {
            PpcArgKind::Gpr32 | PpcArgKind::F32 => 1,
            PpcArgKind::I64 | PpcArgKind::F64 => 2,
            PpcArgKind::StructWords(n) => usize::from(*n),
        };
        po_total_words = po_total_words
            .checked_add(words)
            .context("PowerOpen word count overflow")?;
    }
    let param_area_bytes = po_total_words
        .max(8)
        .checked_mul(4)
        .context("param area size overflow")?;
    // Frame layout:
    //   0..24: PowerOpen linkage area
    //   24..(24 + param_area_bytes): PowerOpen parameter save area
    //   r2_save_off (4 bytes): saved SVR4 r2
    //   spill_off..+32: spilled SVR4 incoming r3..r10 (8 * 4 bytes)
    let r2_save_off = 24usize
        .checked_add(param_area_bytes)
        .context("r2_save_off overflow")?;
    let spill_off = r2_save_off.checked_add(4).context("spill_off overflow")?;
    let raw_frame = spill_off.checked_add(32).context("frame size overflow")?;
    let frame_size = align_up_usize(raw_frame, 16)?;
    let neg_frame = i32::try_from(frame_size)
        .context("frame_size exceeds i16")?
        .checked_neg()
        .context("neg_frame overflow")?;

    writeln!(asm, "    mflr 0")?;
    writeln!(asm, "    stw 0, 4(1)")?;
    writeln!(asm, "    stwu 1, {neg_frame}(1)")?;
    writeln!(asm, "    stw 2, {r2_save_off}(1)")?;

    // Spill incoming SVR4 r3..r10 so parameter remapping is order-independent.
    for g in 0usize..8usize {
        let reg = g.checked_add(3).context("reg overflow")?;
        let off = spill_off
            .checked_add(g.checked_mul(4).context("spill mul")?)
            .context("spill add")?;
        writeln!(asm, "    stw {reg}, {off}(1)")?;
    }

    let mut svr4_gpr: usize = 0;
    let mut svr4_fpr: usize = 0;
    let mut svr4_stack_off: usize = 8; // relative to caller's r1 (= r1 + frame_size)

    let mut po_word_idx: usize = 0;
    let mut po_fpr_idx: usize = 0;

    for param in sig.params {
        match *param {
            PpcArgKind::Gpr32 => {
                let src_off = if svr4_gpr < 8 {
                    let off = spill_off
                        .checked_add(svr4_gpr.checked_mul(4).context("mul")?)
                        .context("add")?;
                    svr4_gpr = svr4_gpr.checked_add(1).context("gpr inc")?;
                    off
                } else {
                    let off = frame_size
                        .checked_add(svr4_stack_off)
                        .context("caller stack off")?;
                    svr4_stack_off =
                        svr4_stack_off.checked_add(4).context("stack inc")?;
                    off
                };
                emit_place_po_word(&mut asm, src_off, po_word_idx)?;
                po_word_idx = po_word_idx.checked_add(1).context("po inc")?;
            }
            PpcArgKind::I64 => {
                if (svr4_gpr & 1) == 1 {
                    svr4_gpr = svr4_gpr.checked_add(1).context("gpr align")?;
                }
                let (hi_off, lo_off) = if svr4_gpr <= 6 {
                    let hi = spill_off
                        .checked_add(svr4_gpr.checked_mul(4).context("mul")?)
                        .context("hi")?;
                    let lo = hi.checked_add(4).context("lo")?;
                    svr4_gpr = svr4_gpr.checked_add(2).context("gpr +2")?;
                    (hi, lo)
                } else {
                    svr4_gpr = 8;
                    svr4_stack_off = align_up_usize(svr4_stack_off, 8)?;
                    let hi = frame_size
                        .checked_add(svr4_stack_off)
                        .context("i64 stack hi")?;
                    let lo = hi.checked_add(4).context("i64 stack lo")?;
                    svr4_stack_off =
                        svr4_stack_off.checked_add(8).context("stack +8")?;
                    (hi, lo)
                };
                emit_place_po_word(&mut asm, hi_off, po_word_idx)?;
                let next_word =
                    po_word_idx.checked_add(1).context("po i64 +1")?;
                emit_place_po_word(&mut asm, lo_off, next_word)?;
                po_word_idx =
                    po_word_idx.checked_add(2).context("po i64 +2")?;
            }
            PpcArgKind::F32 => {
                if svr4_fpr < 8 {
                    // Already in f(1 + svr4_fpr) == f(1 + po_fpr_idx) since both
                    // ABIs assign FP args sequentially from f1.
                    let fpr_reg = svr4_fpr.checked_add(1).context("fpr reg")?;
                    svr4_fpr = svr4_fpr.checked_add(1).context("svr4_fpr")?;
                    if po_word_idx >= 8 {
                        let dst_off = 24usize
                            .checked_add(
                                po_word_idx.checked_mul(4).context("mul")?,
                            )
                            .context("f32 stack off")?;
                        writeln!(asm, "    stfs {fpr_reg}, {dst_off}(1)")?;
                    }
                } else {
                    let src_off = frame_size
                        .checked_add(svr4_stack_off)
                        .context("f32 src")?;
                    svr4_stack_off =
                        svr4_stack_off.checked_add(4).context("f32 +4")?;
                    if po_fpr_idx < 13 {
                        let dst_fpr =
                            po_fpr_idx.checked_add(1).context("dst_fpr")?;
                        writeln!(asm, "    lfs {dst_fpr}, {src_off}(1)")?;
                    }
                    if po_word_idx >= 8 {
                        emit_place_po_word(&mut asm, src_off, po_word_idx)?;
                    }
                }
                po_fpr_idx = po_fpr_idx.checked_add(1).context("po_fpr")?;
                po_word_idx = po_word_idx.checked_add(1).context("po_word")?;
            }
            PpcArgKind::F64 => {
                if svr4_fpr < 8 {
                    let fpr_reg = svr4_fpr.checked_add(1).context("fpr reg")?;
                    svr4_fpr = svr4_fpr.checked_add(1).context("svr4_fpr")?;
                    if po_word_idx >= 7 {
                        let dst_off = 24usize
                            .checked_add(
                                po_word_idx.checked_mul(4).context("mul")?,
                            )
                            .context("f64 stack off")?;
                        writeln!(asm, "    stfd {fpr_reg}, {dst_off}(1)")?;
                    }
                } else {
                    svr4_stack_off = align_up_usize(svr4_stack_off, 8)?;
                    let src_off = frame_size
                        .checked_add(svr4_stack_off)
                        .context("f64 src")?;
                    svr4_stack_off =
                        svr4_stack_off.checked_add(8).context("f64 +8")?;
                    if po_fpr_idx < 13 {
                        let dst_fpr =
                            po_fpr_idx.checked_add(1).context("dst_fpr")?;
                        writeln!(asm, "    lfd {dst_fpr}, {src_off}(1)")?;
                    }
                    if po_word_idx >= 7 {
                        let lo_src = src_off.checked_add(4).context("lo")?;
                        let next_w =
                            po_word_idx.checked_add(1).context("next_w")?;
                        emit_place_po_word(&mut asm, src_off, po_word_idx)?;
                        emit_place_po_word(&mut asm, lo_src, next_w)?;
                    }
                }
                po_fpr_idx = po_fpr_idx.checked_add(1).context("po_fpr")?;
                po_word_idx = po_word_idx.checked_add(2).context("po_word")?;
            }
            PpcArgKind::StructWords(n_words) => {
                // SVR4 passes a pointer to the struct in one GPR/stack word.
                let ptr_off = if svr4_gpr < 8 {
                    let off = spill_off
                        .checked_add(svr4_gpr.checked_mul(4).context("mul")?)
                        .context("struct ptr spill")?;
                    svr4_gpr = svr4_gpr.checked_add(1).context("gpr inc")?;
                    off
                } else {
                    let off = frame_size
                        .checked_add(svr4_stack_off)
                        .context("struct ptr stack")?;
                    svr4_stack_off =
                        svr4_stack_off.checked_add(4).context("stack +4")?;
                    off
                };
                writeln!(asm, "    lwz 11, {ptr_off}(1)")?;
                for w in 0..usize::from(n_words) {
                    let field_off = w.checked_mul(4).context("field_off")?;
                    let target_slot =
                        po_word_idx.checked_add(w).context("target_slot")?;
                    if target_slot < 8 {
                        let dst_reg =
                            target_slot.checked_add(3).context("dst_reg")?;
                        writeln!(asm, "    lwz {dst_reg}, {field_off}(11)")?;
                    } else {
                        let dst_off = 24usize
                            .checked_add(
                                target_slot.checked_mul(4).context("mul")?,
                            )
                            .context("dst_off")?;
                        writeln!(asm, "    lwz 0, {field_off}(11)")?;
                        writeln!(asm, "    stw 0, {dst_off}(1)")?;
                    }
                }
                po_word_idx = po_word_idx
                    .checked_add(usize::from(n_words))
                    .context("po struct words")?;
            }
        }
    }

    writeln!(asm, "    lis 12, {nl_ptr_label}@ha")?;
    writeln!(asm, "    lwz 12, {nl_ptr_label}@l(12)")?;
    if let Some((trap_lbl, _)) = unres_trap {
        writeln!(asm, "    cmpwi 12, 0")?;
        writeln!(asm, "    beq- {trap_lbl}")?;
    }
    writeln!(asm, "    mtctr 12")?;
    writeln!(asm, "    bctrl")?;
    writeln!(asm, "    lwz 2, {r2_save_off}(1)")?;
    writeln!(asm, "    addi 1, 1, {frame_size}")?;
    writeln!(asm, "    lwz 0, 4(1)")?;
    writeln!(asm, "    mtlr 0")?;
    writeln!(asm, "    blr")?;
    if let Some((trap_lbl, msg_lbl)) = unres_trap {
        writeln!(asm, "{trap_lbl}:")?;
        writeln!(asm, "    lwz 2, {r2_save_off}(1)")?;
        writeln!(asm, "    lis 3, {msg_lbl}@ha")?;
        writeln!(asm, "    addi 3, 3, {msg_lbl}@l")?;
        writeln!(asm, "    bl __ctb_ppc_missing_symbol_abort@PLT")?;
        writeln!(asm, "    trap")?;
    }

    Ok(asm)
}

fn emit_place_po_word(
    asm: &mut String,
    src_sp_off: usize,
    po_word_idx: usize,
) -> Result<()> {
    if po_word_idx < 8 {
        let dst_reg = po_word_idx.checked_add(3).context("dst_reg")?;
        writeln!(asm, "    lwz {dst_reg}, {src_sp_off}(1)")?;
    } else {
        let dst_off = 24usize
            .checked_add(po_word_idx.checked_mul(4).context("mul")?)
            .context("dst_off")?;
        writeln!(asm, "    lwz 0, {src_sp_off}(1)")?;
        writeln!(asm, "    stw 0, {dst_off}(1)")?;
    }
    Ok(())
}

#[cfg(test)]
#[allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::unwrap_in_result,
    clippy::panic_in_result_fn,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "Standard repository test boilerplate"
)]
mod tests {
    use super::*;

    #[test]
    fn test_fail_closed_unknown_symbol_returns_none() {
        assert_eq!(lookup_ppc_darwin_symbol(b"_completely_unknown_fn"), None);
        assert_eq!(
            lookup_ppc_darwin_symbol(b"_kCFAllocatorDefault"),
            Some(PpcSymbolSpec::Data)
        );
        assert_eq!(
            lookup_ppc_darwin_symbol(b"___stderrp"),
            Some(PpcSymbolSpec::Data)
        );
    }

    #[test]
    fn test_lseek_thunk_packs_odd_even_i64_and_whence() {
        let Some(PpcSymbolSpec::Func(sig)) =
            lookup_ppc_darwin_symbol(b"_lseek")
        else {
            panic!("missing _lseek");
        };
        assert!(sig_needs_arg_shuffle(&sig));
        let asm = emit_svr4_to_poweropen_thunk_asm("lseek", ".Lnl_lseek", &sig)
            .unwrap();
        // SVR4: fd=r3 (spill+0), r4 skipped, off=(r5,r6) (spill+8, spill+12), whence=r7 (spill+16)
        // PowerOpen: r3=fd, r4=off_hi, r5=off_lo, r6=whence!
        assert!(asm.contains("lwz 3, 60(1)"), "{asm}");
        assert!(asm.contains("lwz 4, 68(1)"), "{asm}");
        assert!(asm.contains("lwz 5, 72(1)"), "{asm}");
        assert!(asm.contains("lwz 6, 76(1)"), "{asm}");
    }

    #[test]
    fn test_ldexp_and_scalbnf_fp_gpr_shadow_slots() {
        let Some(PpcSymbolSpec::Func(ldexp_sig)) =
            lookup_ppc_darwin_symbol(b"_ldexp")
        else {
            panic!("missing _ldexp");
        };
        let ldexp_asm =
            emit_svr4_to_poweropen_thunk_asm("ldexp", ".Lnl_ldexp", &ldexp_sig)
                .unwrap();
        // double in f1 shadows r3,r4 -> SVR4 int in r3 (spill 60(1)) moves to PowerOpen r5!
        assert!(ldexp_asm.contains("lwz 5, 60(1)"), "{ldexp_asm}");

        let Some(PpcSymbolSpec::Func(scalbnf_sig)) =
            lookup_ppc_darwin_symbol(b"_scalbnf")
        else {
            panic!("missing _scalbnf");
        };
        let scalbnf_asm = emit_svr4_to_poweropen_thunk_asm(
            "scalbnf",
            ".Lnl_scalbnf",
            &scalbnf_sig,
        )
        .unwrap();
        // float in f1 shadows r3 -> SVR4 int in r3 (spill 60(1)) moves to PowerOpen r4!
        assert!(scalbnf_asm.contains("lwz 4, 60(1)"), "{scalbnf_asm}");
    }

    #[test]
    fn test_cfstring_get_bytes_struct_deref_and_9th_word_spill() {
        let Some(PpcSymbolSpec::Func(sig)) =
            lookup_ppc_darwin_symbol(b"_CFStringGetBytes")
        else {
            panic!("missing _CFStringGetBytes");
        };
        let asm = emit_svr4_to_poweropen_thunk_asm(
            "CFStringGetBytes",
            ".Lnl_cf",
            &sig,
        )
        .unwrap();
        // CFRange pointer in SVR4 r4 -> dereferenced into PowerOpen r4 (0(11)) and r5 (4(11)),
        // pushing 8th C parameter (`usedBufLen`, SVR4 r10) to PowerOpen stack word 8 (`24 + 32 = 56(1)`).
        assert!(asm.contains("lwz 4, 0(11)"), "{asm}");
        assert!(asm.contains("lwz 5, 4(11)"), "{asm}");
        assert!(asm.contains("stw 0, 56(1)"), "{asm}");
    }
}
