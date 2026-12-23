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

/* ========================================================================== *
 * 5. Progressive Framework Fallbacks (`CoreFoundation`, `SystemConfig`, etc.)*
 * ========================================================================== */

#define CTB_CF_PATH "/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation"
#define CTB_SEC_PATH "/System/Library/Frameworks/Security.framework/Security"
#define CTB_IOKIT_PATH "/System/Library/Frameworks/IOKit.framework/IOKit"
#define CTB_RHAP_CF_MAGIC 0xC7BCF000u

enum {
    CTB_RHAP_CF_STRING = 1,
    CTB_RHAP_CF_DATA   = 2,
    CTB_RHAP_CF_ARRAY  = 3,
    CTB_RHAP_CF_DICT   = 4,
    CTB_RHAP_CF_DATE   = 5,
    CTB_RHAP_CF_NUMBER = 6,
    CTB_RHAP_CF_URL    = 8
};

struct ctb_rhap_cf_obj {
    uint32_t          magic;
    uint32_t          type_id;
    volatile uint32_t refcount;
    size_t            len;
    uint8_t          *bytes;
};

struct ctb_cf_range {
    int32_t location;
    int32_t length;
};

static struct ctb_rhap_cf_obj *ctb_rhap_cf_alloc(
    uint32_t type_id,
    const uint8_t *src,
    size_t len
) {
    struct ctb_rhap_cf_obj *o =
        (struct ctb_rhap_cf_obj *)calloc(1, sizeof(*o) + len + 1u);
    if (o == 0) {
        return 0;
    }
    o->magic = CTB_RHAP_CF_MAGIC;
    o->type_id = type_id;
    o->refcount = 1u;
    o->len = len;
    o->bytes = (uint8_t *)(o + 1);
    if (src != 0 && len > 0u) {
        memcpy(o->bytes, src, len);
    }
    o->bytes[len] = 0;
    return o;
}

static int ctb_is_rhap_cf(const void *cf) {
    return cf != 0
        && ((const struct ctb_rhap_cf_obj *)cf)->magic == CTB_RHAP_CF_MAGIC;
}

void *SCDynamicStoreCopyProxies(const void *store);
void *SCDynamicStoreCopyProxies(const void *store) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_sc_handle,
        "/System/Library/Frameworks/SystemConfiguration.framework/SystemConfiguration",
        &s_fn,
        "SCDynamicStoreCopyProxies"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL1(void *, native, store);
    }
    return 0;
}

void *CFTimeZoneCopySystem(void);
void *CFTimeZoneCopySystem(void) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFTimeZoneCopySystem"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL0(void *, native);
    }
    return 0;
}

void *CFTimeZoneCopyDefault(void);
void *CFTimeZoneCopyDefault(void) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFTimeZoneCopyDefault"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL0(void *, native);
    }
    return 0;
}

void CFTimeZoneResetSystem(void);
void CFTimeZoneResetSystem(void) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFTimeZoneResetSystem"
    );
    if (native != 0) {
        CTB_DARWIN_CALL0_VOID(native);
    }
}

const void *CFTimeZoneGetName(const void *tz);
const void *CFTimeZoneGetName(const void *tz) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFTimeZoneGetName"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL1(const void *, native, tz);
    }
    return 0;
}

void CFRelease(const void *cf);
void CFRelease(const void *cf) {
    if (cf == 0) {
        return;
    }
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFRelease"
    );
    if (native != 0) {
        CTB_DARWIN_CALL1_VOID(native, cf);
        return;
    }
    if (ctb_is_rhap_cf(cf)) {
        struct ctb_rhap_cf_obj *o = (struct ctb_rhap_cf_obj *)(uintptr_t)cf;
        if (__atomic_sub_fetch(&o->refcount, 1u, __ATOMIC_ACQ_REL) == 0u) {
            o->magic = 0;
            free(o);
        }
    }
}

const void *CFRetain(const void *cf);
const void *CFRetain(const void *cf) {
    if (cf == 0) {
        return 0;
    }
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFRetain"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL1(const void *, native, cf);
    }
    if (ctb_is_rhap_cf(cf)) {
        struct ctb_rhap_cf_obj *o = (struct ctb_rhap_cf_obj *)(uintptr_t)cf;
        (void)__atomic_add_fetch(&o->refcount, 1u, __ATOMIC_RELAXED);
    }
    return cf;
}

unsigned long CFGetTypeID(const void *cf);
unsigned long CFGetTypeID(const void *cf) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFGetTypeID"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL1(unsigned long, native, cf);
    }
    if (ctb_is_rhap_cf(cf)) {
        return (unsigned long)((const struct ctb_rhap_cf_obj *)cf)->type_id;
    }
    return 0UL;
}

unsigned long CFStringGetTypeID(void);
unsigned long CFStringGetTypeID(void) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFStringGetTypeID"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL0(unsigned long, native);
    }
    return (unsigned long)CTB_RHAP_CF_STRING;
}

unsigned long CFNumberGetTypeID(void);
unsigned long CFNumberGetTypeID(void) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFNumberGetTypeID"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL0(unsigned long, native);
    }
    return (unsigned long)CTB_RHAP_CF_NUMBER;
}

unsigned long CFBooleanGetTypeID(void);
unsigned long CFBooleanGetTypeID(void) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFBooleanGetTypeID"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL0(unsigned long, native);
    }
    return 7UL;
}

uint8_t CFBooleanGetValue(const void *boolean);
uint8_t CFBooleanGetValue(const void *boolean) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFBooleanGetValue"
    );
    if (native != 0) {
        return (uint8_t)CTB_DARWIN_CALL1(uint32_t, native, boolean);
    }
    if (ctb_is_rhap_cf(boolean)) {
        return ((const struct ctb_rhap_cf_obj *)boolean)->len != 0u ? 1u : 0u;
    }
    return 0u;
}

uint8_t CFNumberGetValue(const void *number, long theType, void *valuePtr);
uint8_t CFNumberGetValue(const void *number, long theType, void *valuePtr) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFNumberGetValue"
    );
    if (native != 0) {
        return (uint8_t)CTB_DARWIN_CALL3(uint32_t, native, number, theType, valuePtr);
    }
    return 0;
}

const void *CFStringCreateWithBytes(
    const void *alloc,
    const uint8_t *bytes,
    long numBytes,
    uint32_t encoding,
    uint8_t isExternalRepresentation
);
const void *CFStringCreateWithBytes(
    const void *alloc,
    const uint8_t *bytes,
    long numBytes,
    uint32_t encoding,
    uint8_t isExternalRepresentation
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFStringCreateWithBytes"
    );
    if (native != 0) {
        return (const void *)ctb_darwin_call5(
            native,
            (uintptr_t)alloc,
            (uintptr_t)bytes,
            (uintptr_t)numBytes,
            (uintptr_t)encoding,
            (uintptr_t)isExternalRepresentation
        );
    }
    if (numBytes < 0) {
        return 0;
    }
    return ctb_rhap_cf_alloc(CTB_RHAP_CF_STRING, bytes, (size_t)numBytes);
}

long CFStringGetLength(const void *theString);
long CFStringGetLength(const void *theString) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFStringGetLength"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL1(long, native, theString);
    }
    if (ctb_is_rhap_cf(theString)) {
        return (long)((const struct ctb_rhap_cf_obj *)theString)->len;
    }
    return 0;
}

const char *CFStringGetCStringPtr(const void *theString, uint32_t encoding);
const char *CFStringGetCStringPtr(const void *theString, uint32_t encoding) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFStringGetCStringPtr"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL2(const char *, native, theString, encoding);
    }
    if (ctb_is_rhap_cf(theString)) {
        return (const char *)((const struct ctb_rhap_cf_obj *)theString)->bytes;
    }
    return 0;
}

long CFStringGetBytes(
    const void *theString,
    struct ctb_cf_range range,
    uint32_t encoding,
    uint8_t lossByte,
    uint8_t isExternalRepresentation,
    uint8_t *buffer,
    long maxBufLen,
    long *usedBufLen
);
long CFStringGetBytes(
    const void *theString,
    struct ctb_cf_range range,
    uint32_t encoding,
    uint8_t lossByte,
    uint8_t isExternalRepresentation,
    uint8_t *buffer,
    long maxBufLen,
    long *usedBufLen
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFStringGetBytes"
    );
    if (native != 0) {
        /*
         * PowerOpen: 9 parameter words -> `r3..r10` = `theString`,
         * `range.location`, `range.length`, `encoding`, `lossByte`,
         * `isExternalRepresentation`, `buffer`, `maxBufLen`; word 8
         * (`usedBufLen`) at `56(r1)`.
         */
        register uintptr_t r3 __asm__("r3") = (uintptr_t)theString;
        register uintptr_t r4 __asm__("r4") = (uintptr_t)range.location;
        register uintptr_t r5 __asm__("r5") = (uintptr_t)range.length;
        register uintptr_t r6 __asm__("r6") = (uintptr_t)encoding;
        register uintptr_t r7 __asm__("r7") = (uintptr_t)lossByte;
        register uintptr_t r8 __asm__("r8") = (uintptr_t)isExternalRepresentation;
        register uintptr_t r9 __asm__("r9") = (uintptr_t)buffer;
        register uintptr_t r10 __asm__("r10") = (uintptr_t)maxBufLen;
        register uintptr_t r11 __asm__("r11") = (uintptr_t)usedBufLen;
        register const void *r12 __asm__("r12") = native;
        __asm__ volatile(
            "stwu 1, -80(1)\n\t"
            "stw 11, 56(1)\n\t"
            "stw 2, 76(1)\n\t"
            "mtctr 12\n\t"
            "bctrl\n\t"
            "lwz 2, 76(1)\n\t"
            "addi 1, 1, 80"
            : "+r"(r3), "+r"(r4), "+r"(r5), "+r"(r6), "+r"(r7), "+r"(r8),
              "+r"(r9), "+r"(r10), "+r"(r11), "+r"(r12)
            :
            : "r0",
              "f0", "f1", "f2", "f3", "f4", "f5", "f6", "f7",
              "f8", "f9", "f10", "f11", "f12", "f13",
              "lr", "ctr", "cr0", "cr1", "cr5", "cr6", "cr7", "memory"
        );
        return (long)r3;
    }
    if (!ctb_is_rhap_cf(theString) || range.location < 0 || range.length < 0) {
        return 0;
    }
    const struct ctb_rhap_cf_obj *o = (const struct ctb_rhap_cf_obj *)theString;
    size_t start = (size_t)range.location;
    if (start > o->len) {
        start = o->len;
    }
    size_t avail = o->len - start;
    size_t want = (size_t)range.length;
    if (want > avail) {
        want = avail;
    }
    if (buffer != 0 && maxBufLen >= 0 && want > (size_t)maxBufLen) {
        want = (size_t)maxBufLen;
    }
    if (buffer != 0 && want > 0u) {
        memcpy(buffer, o->bytes + start, want);
    }
    if (usedBufLen != 0) {
        *usedBufLen = (long)want;
    }
    return (long)want;
}

const void *CFDataCreate(
    const void *allocator,
    const uint8_t *bytes,
    long length
);
const void *CFDataCreate(
    const void *allocator,
    const uint8_t *bytes,
    long length
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFDataCreate"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL3(const void *, native, allocator, bytes, length);
    }
    if (length < 0) {
        return 0;
    }
    return ctb_rhap_cf_alloc(CTB_RHAP_CF_DATA, bytes, (size_t)length);
}

const void *CFDateCreate(const void *allocator, double at);
const void *CFDateCreate(const void *allocator, double at) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFDateCreate"
    );
    if (native != 0) {
        union {
            double   d;
            uint64_t u;
        } bits;
        bits.d = at;
        register uintptr_t r3 __asm__("r3") = (uintptr_t)allocator;
        register uintptr_t r4 __asm__("r4") = (uintptr_t)(bits.u >> 32);
        register uintptr_t r5 __asm__("r5") = (uintptr_t)bits.u;
        register double f1 __asm__("f1") = at;
        register const void *r12 __asm__("r12") = native;
        __asm__ volatile(
            "stwu 1, -64(1)\n\t"
            "stw 2, 60(1)\n\t"
            "mtctr 12\n\t"
            "bctrl\n\t"
            "lwz 2, 60(1)\n\t"
            "addi 1, 1, 64"
            : "+r"(r3), "+r"(r4), "+r"(r5), "+d"(f1), "+r"(r12)
            :
            : "r6", "r7", "r8", "r9", "r10",
              CTB_PPC_DARWIN_CLOBBERS_BASE
        );
        return (const void *)r3;
    }
    return ctb_rhap_cf_alloc(
        CTB_RHAP_CF_DATE, (const uint8_t *)&at, sizeof(at)
    );
}

const void *CFArrayCreate(
    const void *allocator,
    const void **values,
    long numValues,
    const void *callBacks
);
const void *CFArrayCreate(
    const void *allocator,
    const void **values,
    long numValues,
    const void *callBacks
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFArrayCreate"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL4(
            const void *, native, allocator, values, numValues, callBacks
        );
    }
    if (numValues < 0) {
        return 0;
    }
    return ctb_rhap_cf_alloc(
        CTB_RHAP_CF_ARRAY,
        (const uint8_t *)values,
        (size_t)numValues * sizeof(void *)
    );
}

const void *CFDictionaryCreate(
    const void *allocator,
    const void **keys,
    const void **values,
    long numValues,
    const void *keyCallBacks,
    const void *valueCallBacks
);
const void *CFDictionaryCreate(
    const void *allocator,
    const void **keys,
    const void **values,
    long numValues,
    const void *keyCallBacks,
    const void *valueCallBacks
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFDictionaryCreate"
    );
    if (native != 0) {
        return (const void *)ctb_darwin_call6(
            native,
            (uintptr_t)allocator,
            (uintptr_t)keys,
            (uintptr_t)values,
            (uintptr_t)numValues,
            (uintptr_t)keyCallBacks,
            (uintptr_t)valueCallBacks
        );
    }
    return ctb_rhap_cf_alloc(CTB_RHAP_CF_DICT, 0, 0);
}

uint8_t CFDictionaryGetValueIfPresent(
    const void *theDict,
    const void *key,
    const void **value
);
uint8_t CFDictionaryGetValueIfPresent(
    const void *theDict,
    const void *key,
    const void **value
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFDictionaryGetValueIfPresent"
    );
    if (native != 0) {
        return (uint8_t)CTB_DARWIN_CALL3(
            uint32_t, native, theDict, key, value
        );
    }
    if (value != 0) {
        *value = 0;
    }
    return 0;
}

const void *SecCopyErrorMessageString(int32_t status, void *reserved);
const void *SecCopyErrorMessageString(int32_t status, void *reserved) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_sec_handle, CTB_SEC_PATH, &s_fn, "SecCopyErrorMessageString"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL2(const void *, native, status, reserved);
    }
    return 0;
}

int32_t SecTrustCreateWithCertificates(
    const void *certificates,
    const void *policies,
    void **trust
);
int32_t SecTrustCreateWithCertificates(
    const void *certificates,
    const void *policies,
    void **trust
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_sec_handle, CTB_SEC_PATH, &s_fn, "SecTrustCreateWithCertificates"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL3(int32_t, native, certificates, policies, trust);
    }
    if (trust != 0) {
        *trust = 0;
    }
    return -4; /* errSecUnimplemented */
}

int32_t SecTrustSetAnchorCertificates(
    void *trust,
    const void *anchorCertificates
);
int32_t SecTrustSetAnchorCertificates(
    void *trust,
    const void *anchorCertificates
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_sec_handle, CTB_SEC_PATH, &s_fn, "SecTrustSetAnchorCertificates"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL2(int32_t, native, trust, anchorCertificates);
    }
    return -4;
}

int32_t SecTrustSetVerifyDate(void *trust, const void *verifyDate);
int32_t SecTrustSetVerifyDate(void *trust, const void *verifyDate) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_sec_handle, CTB_SEC_PATH, &s_fn, "SecTrustSetVerifyDate"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL2(int32_t, native, trust, verifyDate);
    }
    return -4;
}

unsigned long CFDataGetTypeID(void);
unsigned long CFDataGetTypeID(void) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFDataGetTypeID"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL0(unsigned long, native);
    }
    return (unsigned long)CTB_RHAP_CF_DATA;
}

long CFDataGetLength(const void *theData);
long CFDataGetLength(const void *theData) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFDataGetLength"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL1(long, native, theData);
    }
    if (ctb_is_rhap_cf(theData)) {
        return (long)((const struct ctb_rhap_cf_obj *)theData)->len;
    }
    return 0;
}

const uint8_t *CFDataGetBytePtr(const void *theData);
const uint8_t *CFDataGetBytePtr(const void *theData) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFDataGetBytePtr"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL1(const uint8_t *, native, theData);
    }
    if (ctb_is_rhap_cf(theData)) {
        return ((const struct ctb_rhap_cf_obj *)theData)->bytes;
    }
    return 0;
}

void CFDataGetBytes(
    const void *theData,
    struct ctb_cf_range range,
    uint8_t *buffer
);
void CFDataGetBytes(
    const void *theData,
    struct ctb_cf_range range,
    uint8_t *buffer
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFDataGetBytes"
    );
    if (native != 0) {
        /* PowerOpen: `r3 = theData, r4 = range.location, r5 = range.length, r6 = buffer`. */
        (void)CTB_DARWIN_CALL4(uintptr_t, native, theData, range.location, range.length, buffer);
        return;
    }
    if (!ctb_is_rhap_cf(theData) || buffer == 0 || range.location < 0 || range.length <= 0) {
        return;
    }
    const struct ctb_rhap_cf_obj *o = (const struct ctb_rhap_cf_obj *)theData;
    size_t start = (size_t)range.location;
    size_t want = (size_t)range.length;
    if (start >= o->len) {
        return;
    }
    if (want > o->len - start) {
        want = o->len - start;
    }
    memcpy(buffer, o->bytes + start, want);
}

unsigned long CFArrayGetTypeID(void);
unsigned long CFArrayGetTypeID(void) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFArrayGetTypeID"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL0(unsigned long, native);
    }
    return (unsigned long)CTB_RHAP_CF_ARRAY;
}

long CFArrayGetCount(const void *theArray);
long CFArrayGetCount(const void *theArray) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFArrayGetCount"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL1(long, native, theArray);
    }
    if (ctb_is_rhap_cf(theArray)) {
        const struct ctb_rhap_cf_obj *o = (const struct ctb_rhap_cf_obj *)theArray;
        return (long)(o->len / sizeof(void *));
    }
    return 0;
}

const void *CFArrayGetValueAtIndex(const void *theArray, long idx);
const void *CFArrayGetValueAtIndex(const void *theArray, long idx) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFArrayGetValueAtIndex"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL2(const void *, native, theArray, idx);
    }
    if (ctb_is_rhap_cf(theArray) && idx >= 0) {
        const struct ctb_rhap_cf_obj *o = (const struct ctb_rhap_cf_obj *)theArray;
        size_t count = o->len / sizeof(void *);
        if ((size_t)idx < count) {
            const void *val = 0;
            memcpy(&val, o->bytes + ((size_t)idx * sizeof(void *)), sizeof(void *));
            return val;
        }
    }
    return 0;
}

uint8_t CFEqual(const void *cf1, const void *cf2);
uint8_t CFEqual(const void *cf1, const void *cf2) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFEqual"
    );
    if (native != 0) {
        return (uint8_t)CTB_DARWIN_CALL2(uint32_t, native, cf1, cf2);
    }
    if (cf1 == cf2) {
        return cf1 != 0 ? 1u : 0u;
    }
    if (ctb_is_rhap_cf(cf1) && ctb_is_rhap_cf(cf2)) {
        const struct ctb_rhap_cf_obj *a = (const struct ctb_rhap_cf_obj *)cf1;
        const struct ctb_rhap_cf_obj *b = (const struct ctb_rhap_cf_obj *)cf2;
        if (a->type_id == b->type_id && a->len == b->len) {
            return (a->len == 0u || memcmp(a->bytes, b->bytes, a->len) == 0) ? 1u : 0u;
        }
    }
    return 0u;
}

uint8_t CFStringGetCString(
    const void *theString,
    char *buffer,
    long bufferSize,
    uint32_t encoding
);
uint8_t CFStringGetCString(
    const void *theString,
    char *buffer,
    long bufferSize,
    uint32_t encoding
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFStringGetCString"
    );
    if (native != 0) {
        return (uint8_t)CTB_DARWIN_CALL4(
            uint32_t, native, theString, buffer, bufferSize, encoding
        );
    }
    if (!ctb_is_rhap_cf(theString) || buffer == 0 || bufferSize <= 0) {
        return 0u;
    }
    const struct ctb_rhap_cf_obj *o = (const struct ctb_rhap_cf_obj *)theString;
    if ((size_t)bufferSize <= o->len) {
        return 0u;
    }
    if (o->len > 0u) {
        memcpy(buffer, o->bytes, o->len);
    }
    buffer[o->len] = '\0';
    return 1u;
}

const void *CFPreferencesCopyAppValue(
    const void *key,
    const void *applicationID
);
const void *CFPreferencesCopyAppValue(
    const void *key,
    const void *applicationID
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle, CTB_CF_PATH, &s_fn, "CFPreferencesCopyAppValue"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL2(const void *, native, key, applicationID);
    }
    return 0;
}

const void *CFURLCreateFromFileSystemRepresentation(
    const void *allocator,
    const uint8_t *buffer,
    long bufLen,
    uint8_t isDirectory
);
const void *CFURLCreateFromFileSystemRepresentation(
    const void *allocator,
    const uint8_t *buffer,
    long bufLen,
    uint8_t isDirectory
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_cf_handle,
        CTB_CF_PATH,
        &s_fn,
        "CFURLCreateFromFileSystemRepresentation"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL4(
            const void *, native, allocator, buffer, bufLen, isDirectory
        );
    }
    if (buffer == 0 || bufLen <= 0) {
        return 0;
    }
    return ctb_rhap_cf_alloc(CTB_RHAP_CF_URL, buffer, (size_t)bufLen);
}

void *IOServiceMatching(const char *name);
void *IOServiceMatching(const char *name) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_iokit_handle, CTB_IOKIT_PATH, &s_fn, "IOServiceMatching"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL1(void *, native, name);
    }
    return 0;
}

int32_t IOServiceGetMatchingServices(
    uint32_t mainPort,
    const void *matching,
    uint32_t *existing
);
int32_t IOServiceGetMatchingServices(
    uint32_t mainPort,
    const void *matching,
    uint32_t *existing
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_iokit_handle,
        CTB_IOKIT_PATH,
        &s_fn,
        "IOServiceGetMatchingServices"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL3(int32_t, native, mainPort, matching, existing);
    }
    if (matching != 0) {
        CFRelease(matching);
    }
    if (existing != 0) {
        *existing = 0u;
    }
    return -536870201; /* kIOReturnUnsupported */
}

uint32_t IOIteratorNext(uint32_t iterator);
uint32_t IOIteratorNext(uint32_t iterator) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_iokit_handle, CTB_IOKIT_PATH, &s_fn, "IOIteratorNext"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL1(uint32_t, native, iterator);
    }
    return 0u;
}

int32_t IOObjectRelease(uint32_t object);
int32_t IOObjectRelease(uint32_t object) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_iokit_handle, CTB_IOKIT_PATH, &s_fn, "IOObjectRelease"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL1(int32_t, native, object);
    }
    return 0;
}

int32_t IORegistryEntryGetName(uint32_t entry, char *name);
int32_t IORegistryEntryGetName(uint32_t entry, char *name) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_iokit_handle, CTB_IOKIT_PATH, &s_fn, "IORegistryEntryGetName"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL2(int32_t, native, entry, name);
    }
    if (name != 0) {
        name[0] = '\0';
    }
    return -536870201;
}

const void *IORegistryEntryCreateCFProperty(
    uint32_t entry,
    const void *key,
    const void *allocator,
    uint32_t options
);
const void *IORegistryEntryCreateCFProperty(
    uint32_t entry,
    const void *key,
    const void *allocator,
    uint32_t options
) {
    static void *volatile s_fn = 0;
    void *native = ctb_rhap_fw_sym(
        &s_rhap_iokit_handle,
        CTB_IOKIT_PATH,
        &s_fn,
        "IORegistryEntryCreateCFProperty"
    );
    if (native != 0) {
        return CTB_DARWIN_CALL4(
            const void *, native, entry, key, allocator, options
        );
    }
    return 0;
}

#endif /* __powerpc__ */
