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
 * C99 Math & Pre-Darwin-8 System.framework Polyfills (PowerPC 10.0/Rhapsody) *
 * ========================================================================== */

float fmaxf(float x, float y) {
    if (x != x) {
        return y;
    }
    if (y != y) {
        return x;
    }
    if (x == 0.0f && y == 0.0f) {
        return (1.0f / x > 0.0f) ? x : y;
    }
    return (x > y) ? x : y;
}

float fminf(float x, float y) {
    if (x != x) {
        return y;
    }
    if (y != y) {
        return x;
    }
    if (x == 0.0f && y == 0.0f) {
        return (1.0f / x < 0.0f) ? x : y;
    }
    return (x < y) ? x : y;
}

static double ctb_call_libm_f64_1(void *volatile *slot, const char *name, double x) {
    void *fn = ctb_lookup_libsystem(slot, name);
    if (fn != 0) {
        return ctb_darwin_call_f64_1(fn, x);
    }
    return 0.0;
}

static double ctb_call_libm_f64_2(
    void *volatile *slot,
    const char *name,
    double x,
    double y
) {
    void *fn = ctb_lookup_libsystem(slot, name);
    if (fn != 0) {
        return ctb_darwin_call_f64_2(fn, x, y);
    }
    return 0.0;
}

#define CTB_DEFINE_F32_FROM_F64_1(fname, dname) \
    float fname(float x) { \
        static void *volatile s_f32 = 0; \
        static void *volatile s_f64 = 0; \
        void *fn32 = ctb_lookup_libsystem(&s_f32, #fname); \
        if (fn32 != 0) { \
            return ctb_darwin_call_f32_1(fn32, x); \
        } \
        return (float)ctb_call_libm_f64_1(&s_f64, #dname, (double)x); \
    }

#define CTB_DEFINE_F32_FROM_F64_2(fname, dname) \
    float fname(float x, float y) { \
        static void *volatile s_f32 = 0; \
        static void *volatile s_f64 = 0; \
        void *fn32 = ctb_lookup_libsystem(&s_f32, #fname); \
        if (fn32 != 0) { \
            return ctb_darwin_call_f32_2(fn32, x, y); \
        } \
        return (float)ctb_call_libm_f64_2(&s_f64, #dname, (double)x, (double)y); \
    }

CTB_DEFINE_F32_FROM_F64_1(acosf, acos)
CTB_DEFINE_F32_FROM_F64_1(asinf, asin)
CTB_DEFINE_F32_FROM_F64_1(atanf, atan)
CTB_DEFINE_F32_FROM_F64_2(atan2f, atan2)
CTB_DEFINE_F32_FROM_F64_1(cosf, cos)
CTB_DEFINE_F32_FROM_F64_1(sinf, sin)
CTB_DEFINE_F32_FROM_F64_1(tanf, tan)
CTB_DEFINE_F32_FROM_F64_1(coshf, cosh)
CTB_DEFINE_F32_FROM_F64_1(sinhf, sinh)
CTB_DEFINE_F32_FROM_F64_1(tanhf, tanh)
CTB_DEFINE_F32_FROM_F64_1(expf, exp)
CTB_DEFINE_F32_FROM_F64_1(logf, log)
CTB_DEFINE_F32_FROM_F64_1(log10f, log10)
CTB_DEFINE_F32_FROM_F64_2(powf, pow)
CTB_DEFINE_F32_FROM_F64_1(sqrtf, sqrt)
CTB_DEFINE_F32_FROM_F64_1(ceilf, ceil)
CTB_DEFINE_F32_FROM_F64_1(floorf, floor)
CTB_DEFINE_F32_FROM_F64_2(fmodf, fmod)
CTB_DEFINE_F32_FROM_F64_1(rintf, rint)

float fabsf(float x) {
    uint32_t u = 0;
    memcpy(&u, &x, sizeof(u));
    u &= 0x7fffffffu;
    memcpy(&x, &u, sizeof(x));
    return x;
}

double copysign(double x, double y) {
    uint64_t ux = 0, uy = 0;
    memcpy(&ux, &x, sizeof(ux));
    memcpy(&uy, &y, sizeof(uy));
    ux = (ux & 0x7fffffffffffffffULL) | (uy & 0x8000000000000000ULL);
    memcpy(&x, &ux, sizeof(x));
    return x;
}

float copysignf(float x, float y) {
    uint32_t ux = 0, uy = 0;
    memcpy(&ux, &x, sizeof(ux));
    memcpy(&uy, &y, sizeof(uy));
    ux = (ux & 0x7fffffffu) | (uy & 0x80000000u);
    memcpy(&x, &ux, sizeof(x));
    return x;
}

double trunc(double x) {
    uint64_t u = 0;
    memcpy(&u, &x, sizeof(u));
    int exp = (int)((u >> 52) & 0x7ffULL) - 1023;
    if (exp < 0) {
        u &= 0x8000000000000000ULL;
    } else if (exp < 52) {
        u &= ~(0x000fffffffffffffULL >> exp);
    }
    memcpy(&x, &u, sizeof(x));
    return x;
}

float truncf(float x) {
    uint32_t u = 0;
    memcpy(&u, &x, sizeof(u));
    int exp = (int)((u >> 23) & 0xffu) - 127;
    if (exp < 0) {
        u &= 0x80000000u;
    } else if (exp < 23) {
        u &= ~(0x007fffffu >> exp);
    }
    memcpy(&x, &u, sizeof(x));
    return x;
}

double round(double x) {
    uint64_t u = 0;
    memcpy(&u, &x, sizeof(u));
    int exp = (int)((u >> 52) & 0x7ffULL) - 1023;
    if (exp < -1) {
        u &= 0x8000000000000000ULL;
    } else if (exp == -1) {
        u = (u & 0x8000000000000000ULL) | 0x3ff0000000000000ULL;
    } else if (exp < 52) {
        uint64_t mask = 0x000fffffffffffffULL >> exp;
        u += (mask + 1ULL) >> 1;
        u &= ~mask;
    }
    memcpy(&x, &u, sizeof(x));
    return x;
}

float roundf(float x) {
    uint32_t u = 0;
    memcpy(&u, &x, sizeof(u));
    int exp = (int)((u >> 23) & 0xffu) - 127;
    if (exp < -1) {
        u &= 0x80000000u;
    } else if (exp == -1) {
        u = (u & 0x80000000u) | 0x3f800000u;
    } else if (exp < 23) {
        uint32_t mask = 0x007fffffu >> exp;
        u += (mask + 1u) >> 1;
        u &= ~mask;
    }
    memcpy(&x, &u, sizeof(x));
    return x;
}

float hypotf(float x, float y) {
    static void *volatile s_f32 = 0;
    void *fn32 = ctb_lookup_libsystem(&s_f32, "hypotf");
    if (fn32 != 0) {
        return ctb_darwin_call_f32_2(fn32, x, y);
    }
    static void *volatile s_hyp = 0;
    void *fn64 = ctb_lookup_libsystem(&s_hyp, "hypot");
    if (fn64 != 0) {
        return (float)ctb_darwin_call_f64_2(fn64, (double)x, (double)y);
    }
    static void *volatile s_sq = 0;
    double dx = (double)x;
    double dy = (double)y;
    return (float)ctb_call_libm_f64_1(&s_sq, "sqrt", dx * dx + dy * dy);
}

float cbrtf(float x) {
    static void *volatile s_f32 = 0;
    void *fn32 = ctb_lookup_libsystem(&s_f32, "cbrtf");
    if (fn32 != 0) {
        return ctb_darwin_call_f32_1(fn32, x);
    }
    static void *volatile s_cb = 0;
    void *fn64 = ctb_lookup_libsystem(&s_cb, "cbrt");
    if (fn64 != 0) {
        return (float)ctb_darwin_call_f64_1(fn64, (double)x);
    }
    if (x == 0.0f || x != x) {
        return x;
    }
    static void *volatile s_pw = 0;
    double ax = (x < 0.0f) ? -(double)x : (double)x;
    double r = ctb_call_libm_f64_2(&s_pw, "pow", ax, 1.0 / 3.0);
    return (float)((x < 0.0f) ? -r : r);
}

double exp2(double x) {
    static void *volatile s_fn = 0;
    void *fn = ctb_lookup_libsystem(&s_fn, "exp2");
    if (fn != 0) {
        return ctb_darwin_call_f64_1(fn, x);
    }
    static void *volatile s_pw = 0;
    return ctb_call_libm_f64_2(&s_pw, "pow", 2.0, x);
}

float exp2f(float x) {
    static void *volatile s_fn = 0;
    void *fn = ctb_lookup_libsystem(&s_fn, "exp2f");
    if (fn != 0) {
        return ctb_darwin_call_f32_1(fn, x);
    }
    return (float)exp2((double)x);
}

double log2(double x) {
    static void *volatile s_fn = 0;
    void *fn = ctb_lookup_libsystem(&s_fn, "log2");
    if (fn != 0) {
        return ctb_darwin_call_f64_1(fn, x);
    }
    static void *volatile s_lg = 0;
    return ctb_call_libm_f64_1(&s_lg, "log", x) * 1.44269504088896340736;
}

float log2f(float x) {
    static void *volatile s_fn = 0;
    void *fn = ctb_lookup_libsystem(&s_fn, "log2f");
    if (fn != 0) {
        return ctb_darwin_call_f32_1(fn, x);
    }
    return (float)log2((double)x);
}

double expm1(double x) {
    static void *volatile s_fn = 0;
    void *fn = ctb_lookup_libsystem(&s_fn, "expm1");
    if (fn != 0) {
        return ctb_darwin_call_f64_1(fn, x);
    }
    if (x != x || x == 0.0) {
        return x;
    }
    double ax = (x < 0.0) ? -x : x;
    if (ax < 1.0e-5) {
        double x2 = x * x;
        return x + 0.5 * x2 + (x2 * x) / 6.0 + (x2 * x2) / 24.0;
    }
    static void *volatile s_ex = 0;
    return ctb_call_libm_f64_1(&s_ex, "exp", x) - 1.0;
}

double atanh(double x) {
    static void *volatile s_fn = 0;
    void *fn = ctb_lookup_libsystem(&s_fn, "atanh");
    if (fn != 0) {
        return ctb_darwin_call_f64_1(fn, x);
    }
    if (x != x || x == 0.0) {
        return x;
    }
    double ax = (x < 0.0) ? -x : x;
    if (ax < 1.0e-5) {
        return x + (x * x * x) / 3.0;
    }
    static void *volatile s_l1p = 0;
    void *l1p = ctb_lookup_libsystem(&s_l1p, "log1p");
    if (l1p != 0) {
        return 0.5 * (ctb_darwin_call_f64_1(l1p, x) - ctb_darwin_call_f64_1(l1p, -x));
    }
    static void *volatile s_lg = 0;
    return 0.5 * ctb_call_libm_f64_1(&s_lg, "log", (1.0 + x) / (1.0 - x));
}

double erf(double x) {
    static void *volatile s_fn = 0;
    void *fn = ctb_lookup_libsystem(&s_fn, "erf");
    if (fn != 0) {
        return ctb_darwin_call_f64_1(fn, x);
    }
    if (x != x || x == 0.0) {
        return x;
    }
    static void *volatile s_erfc = 0;
    void *erfc_fn = ctb_lookup_libsystem(&s_erfc, "erfc");
    if (erfc_fn != 0) {
        double ax = (x < 0.0) ? -x : x;
        double r = 1.0 - ctb_darwin_call_f64_1(erfc_fn, ax);
        return (x < 0.0) ? -r : r;
    }
    /* Abramowitz & Stegun 7.1.26 fallback (max error < 1.5e-7) */
    static void *volatile s_ex = 0;
    double ax = (x < 0.0) ? -x : x;
    double t = 1.0 / (1.0 + 0.3275911 * ax);
    double poly = t * (0.254829592 + t * (-0.284496736 + t * (1.421413741 +
                  t * (-1.453152027 + t * 1.061405429))));
    double r = 1.0 - poly * ctb_call_libm_f64_1(&s_ex, "exp", -(ax * ax));
    return (x < 0.0) ? -r : r;
}

double nextafter(double x, double y) {
    static void *volatile s_fn = 0;
    void *fn = ctb_lookup_libsystem(&s_fn, "nextafter");
    if (fn != 0) {
        return ctb_darwin_call_f64_2(fn, x, y);
    }
    if (x != x || y != y) {
        return x + y;
    }
    if (x == y) {
        return y;
    }
    if (x == 0.0) {
        uint64_t u = (y < 0.0) ? 0x8000000000000001ULL : 0x0000000000000001ULL;
        double out = 0.0;
        memcpy(&out, &u, sizeof(out));
        return out;
    }
    uint64_t ux = 0;
    memcpy(&ux, &x, sizeof(ux));
    if ((x < y) == (x > 0.0)) {
        ux++;
    } else {
        ux--;
    }
    double out = 0.0;
    memcpy(&out, &ux, sizeof(out));
    return out;
}

double remainder(double x, double y) {
    static void *volatile s_fn = 0;
    void *fn = ctb_lookup_libsystem(&s_fn, "remainder");
    if (fn != 0) {
        return ctb_darwin_call_f64_2(fn, x, y);
    }
    if (x != x || y != y || y == 0.0) {
        return (x * y) / (x * y);
    }
    static void *volatile s_fm = 0;
    static void *volatile s_fl = 0;
    double ay = (y < 0.0) ? -y : y;
    double r = ctb_call_libm_f64_2(&s_fm, "fmod", x, 2.0 * ay);
    if (r < 0.0) {
        r += 2.0 * ay;
    }
    if (r > ay) {
        r -= 2.0 * ay;
    } else if (r > 0.5 * ay) {
        r -= ay;
    } else if (r < -0.5 * ay) {
        r += ay;
    }
    (void)s_fl;
    return (r == 0.0) ? copysign(0.0, x) : r;
}

ssize_t acl_size(void *acl) {
    typedef ssize_t (*fn_t)(void *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "acl_size");
    if (native != 0) {
        return CTB_DARWIN_CALL1(ssize_t, native, acl);
    }
    (void)acl;
    errno = ENOTSUP;
    return -1;
}

static pthread_mutex_t s_tm_mutex = PTHREAD_MUTEX_INITIALIZER;
static char s_utc_zone[] = "UTC";

struct tm *gmtime_r(const time_t *clock, struct tm *result) {
    typedef struct tm *(*fn_r_t)(const time_t *, struct tm *);
    typedef struct tm *(*fn_t)(const time_t *);
    static void *volatile s_fn_r = 0;
    static void *volatile s_fn = 0;
    fn_r_t native = (fn_r_t)ctb_lookup_libsystem(&s_fn_r, "gmtime_r");
    if (native != 0) {
        return CTB_DARWIN_CALL2(struct tm *, native, clock, result);
    }
    if (clock == 0 || result == 0) {
        errno = EINVAL;
        return 0;
    }
    fn_t legacy = (fn_t)ctb_lookup_libsystem(&s_fn, "gmtime");
    if (legacy == 0) {
        errno = ENOSYS;
        return 0;
    }
    pthread_mutex_lock(&s_tm_mutex);
    struct tm *src = CTB_DARWIN_CALL1(struct tm *, legacy, clock);
    if (src != 0) {
        memcpy(result, src, sizeof(*result));
        if (result->tm_zone == 0) {
            result->tm_zone = s_utc_zone;
        }
    }
    pthread_mutex_unlock(&s_tm_mutex);
    return (src != 0) ? result : 0;
}

struct tm *localtime_r(const time_t *clock, struct tm *result) {
    typedef struct tm *(*fn_r_t)(const time_t *, struct tm *);
    typedef struct tm *(*fn_t)(const time_t *);
    static void *volatile s_fn_r = 0;
    static void *volatile s_fn = 0;
    fn_r_t native = (fn_r_t)ctb_lookup_libsystem(&s_fn_r, "localtime_r");
    if (native != 0) {
        return CTB_DARWIN_CALL2(struct tm *, native, clock, result);
    }
    if (clock == 0 || result == 0) {
        errno = EINVAL;
        return 0;
    }
    fn_t legacy = (fn_t)ctb_lookup_libsystem(&s_fn, "localtime");
    if (legacy == 0) {
        return gmtime_r(clock, result);
    }
    pthread_mutex_lock(&s_tm_mutex);
    struct tm *src = CTB_DARWIN_CALL1(struct tm *, legacy, clock);
    if (src != 0) {
        memcpy(result, src, sizeof(*result));
        if (result->tm_zone == 0) {
            result->tm_zone = s_utc_zone;
        }
    }
    pthread_mutex_unlock(&s_tm_mutex);
    return (src != 0) ? result : 0;
}

int getpwnam_r(
    const char *name,
    void *pwd,
    char *buf,
    size_t buflen,
    void **result
) {
    typedef int (*fn_t)(const char *, void *, char *, size_t, void **);
    typedef struct ctb_darwin_passwd *(*getpwnam_t)(const char *);
    static void *volatile s_fn = 0;
    static void *volatile s_legacy = 0;

    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "getpwnam_r");
    if (native != 0) {
        return CTB_DARWIN_CALL5(int, native, name, pwd, buf, buflen, result);
    }
    if (result != 0) {
        *result = 0;
    }
    if (name == 0 || pwd == 0 || buf == 0) {
        return EINVAL;
    }
    struct ctb_darwin_passwd *dst = (struct ctb_darwin_passwd *)pwd;
    pthread_mutex_lock(&s_getpw_mutex);
    getpwnam_t legacy = (getpwnam_t)ctb_lookup_libsystem(&s_legacy, "getpwnam");
    struct ctb_darwin_passwd *src = (legacy != 0)
        ? CTB_DARWIN_CALL1(struct ctb_darwin_passwd *, legacy, name)
        : 0;
    if (src != 0 && src->pw_name != 0) {
        memset(dst, 0, sizeof(*dst));
        dst->pw_uid = src->pw_uid;
        dst->pw_gid = src->pw_gid;
        dst->pw_change = src->pw_change;
        dst->pw_expire = src->pw_expire;
        size_t cur = 0;
        int err = ctb_pack_pw_str(src->pw_name, &dst->pw_name, buf, buflen, &cur);
        if (err == 0) err = ctb_pack_pw_str(src->pw_passwd, &dst->pw_passwd, buf, buflen, &cur);
        if (err == 0) err = ctb_pack_pw_str(src->pw_class, &dst->pw_class, buf, buflen, &cur);
        if (err == 0) err = ctb_pack_pw_str(src->pw_gecos, &dst->pw_gecos, buf, buflen, &cur);
        if (err == 0) err = ctb_pack_pw_str(src->pw_dir, &dst->pw_dir, buf, buflen, &cur);
        if (err == 0) err = ctb_pack_pw_str(src->pw_shell, &dst->pw_shell, buf, buflen, &cur);
        pthread_mutex_unlock(&s_getpw_mutex);
        if (err != 0) {
            return err;
        }
        if (result != 0) {
            *result = dst;
        }
        return 0;
    }
    pthread_mutex_unlock(&s_getpw_mutex);

    int pfd = ctb_open_common("/etc/passwd", O_RDONLY | CTB_O_CLOEXEC, 0);
    if (pfd < 0) {
        return 0;
    }
    char pwfile[4096];
    ssize_t pn = read(pfd, pwfile, sizeof(pwfile) - 1);
    (void)ctb_raw_close(pfd);
    if (pn <= 0) {
        return 0;
    }
    pwfile[pn] = '\0';
    char *line = pwfile;
    while (*line != '\0') {
        char *eol = line;
        while (*eol != '\0' && *eol != '\n') {
            eol++;
        }
        char next_ch = *eol;
        *eol = '\0';
        if (line[0] != '#' && line[0] != '\0') {
            char *fields[7];
            int fc = 0;
            char *p = line;
            fields[fc++] = p;
            while (*p != '\0' && fc < 7) {
                if (*p == ':') {
                    *p = '\0';
                    fields[fc++] = p + 1;
                }
                p++;
            }
            if (fc == 7 && strcmp(fields[0], name) == 0) {
                memset(dst, 0, sizeof(*dst));
                dst->pw_uid = (uid_t)strtoul(fields[2], 0, 10);
                dst->pw_gid = (gid_t)strtoul(fields[3], 0, 10);
                size_t cur = 0;
                int err = ctb_pack_pw_str(fields[0], &dst->pw_name, buf, buflen, &cur);
                if (err == 0) err = ctb_pack_pw_str(fields[1], &dst->pw_passwd, buf, buflen, &cur);
                if (err == 0) err = ctb_pack_pw_str("", &dst->pw_class, buf, buflen, &cur);
                if (err == 0) err = ctb_pack_pw_str(fields[4], &dst->pw_gecos, buf, buflen, &cur);
                if (err == 0) err = ctb_pack_pw_str(fields[5], &dst->pw_dir, buf, buflen, &cur);
                if (err == 0) err = ctb_pack_pw_str(fields[6], &dst->pw_shell, buf, buflen, &cur);
                if (err != 0) {
                    return err;
                }
                if (result != 0) {
                    *result = dst;
                }
                return 0;
            }
        }
        line = (next_ch == '\n') ? (eol + 1) : eol;
    }
    return 0;
}

struct ctb_darwin_group {
    char  *gr_name;
    char  *gr_passwd;
    gid_t  gr_gid;
    char **gr_mem;
};

static int ctb_pack_empty_gr_mem(
    char ***out_mem,
    char *buf,
    size_t buflen,
    size_t *cursor
) {
    size_t aligned = (*cursor + sizeof(char *) - 1u) & ~(sizeof(char *) - 1u);
    if (aligned + sizeof(char *) > buflen) {
        return ERANGE;
    }
    char **arr = (char **)(void *)(buf + aligned);
    arr[0] = 0;
    *out_mem = arr;
    *cursor = aligned + sizeof(char *);
    return 0;
}

int getgrgid_r(gid_t gid, void *grp, char *buf, size_t buflen, void **result) {
    typedef int (*fn_t)(gid_t, void *, char *, size_t, void **);
    typedef struct ctb_darwin_group *(*getgrgid_t)(gid_t);
    static void *volatile s_fn = 0;
    static void *volatile s_legacy = 0;

    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "getgrgid_r");
    if (native != 0) {
        return CTB_DARWIN_CALL5(int, native, gid, grp, buf, buflen, result);
    }
    if (result != 0) {
        *result = 0;
    }
    if (grp == 0 || buf == 0) {
        return EINVAL;
    }
    struct ctb_darwin_group *dst = (struct ctb_darwin_group *)grp;
    pthread_mutex_lock(&s_getpw_mutex);
    getgrgid_t legacy = (getgrgid_t)ctb_lookup_libsystem(&s_legacy, "getgrgid");
    struct ctb_darwin_group *src = (legacy != 0)
        ? CTB_DARWIN_CALL1(struct ctb_darwin_group *, legacy, gid)
        : 0;
    if (src != 0 && src->gr_name != 0) {
        memset(dst, 0, sizeof(*dst));
        dst->gr_gid = src->gr_gid;
        size_t cur = 0;
        int err = ctb_pack_pw_str(src->gr_name, &dst->gr_name, buf, buflen, &cur);
        if (err == 0) err = ctb_pack_pw_str(src->gr_passwd, &dst->gr_passwd, buf, buflen, &cur);
        if (err == 0) err = ctb_pack_empty_gr_mem(&dst->gr_mem, buf, buflen, &cur);
        pthread_mutex_unlock(&s_getpw_mutex);
        if (err != 0) {
            return err;
        }
        if (result != 0) {
            *result = dst;
        }
        return 0;
    }
    pthread_mutex_unlock(&s_getpw_mutex);

    int gfd = ctb_open_common("/etc/group", O_RDONLY | CTB_O_CLOEXEC, 0);
    if (gfd < 0) {
        return 0;
    }
    char grfile[4096];
    ssize_t gn = read(gfd, grfile, sizeof(grfile) - 1);
    (void)ctb_raw_close(gfd);
    if (gn <= 0) {
        return 0;
    }
    grfile[gn] = '\0';
    char *line = grfile;
    while (*line != '\0') {
        char *eol = line;
        while (*eol != '\0' && *eol != '\n') {
            eol++;
        }
        char next_ch = *eol;
        *eol = '\0';
        if (line[0] != '#' && line[0] != '\0') {
            char *fields[4];
            int fc = 0;
            char *p = line;
            fields[fc++] = p;
            while (*p != '\0' && fc < 4) {
                if (*p == ':') {
                    *p = '\0';
                    fields[fc++] = p + 1;
                }
                p++;
            }
            if (fc >= 3 && fields[2][0] >= '0' && fields[2][0] <= '9') {
                if ((gid_t)strtoul(fields[2], 0, 10) == gid) {
                    memset(dst, 0, sizeof(*dst));
                    dst->gr_gid = gid;
                    size_t cur = 0;
                    int err = ctb_pack_pw_str(fields[0], &dst->gr_name, buf, buflen, &cur);
                    if (err == 0) err = ctb_pack_pw_str(fields[1], &dst->gr_passwd, buf, buflen, &cur);
                    if (err == 0) err = ctb_pack_empty_gr_mem(&dst->gr_mem, buf, buflen, &cur);
                    if (err != 0) {
                        return err;
                    }
                    if (result != 0) {
                        *result = dst;
                    }
                    return 0;
                }
            }
        }
        line = (next_ch == '\n') ? (eol + 1) : eol;
    }
    return 0;
}

int getgrnam_r(
    const char *name,
    void *grp,
    char *buf,
    size_t buflen,
    void **result
) {
    typedef int (*fn_t)(const char *, void *, char *, size_t, void **);
    typedef struct ctb_darwin_group *(*getgrnam_t)(const char *);
    static void *volatile s_fn = 0;
    static void *volatile s_legacy = 0;

    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "getgrnam_r");
    if (native != 0) {
        return CTB_DARWIN_CALL5(int, native, name, grp, buf, buflen, result);
    }
    if (result != 0) {
        *result = 0;
    }
    if (name == 0 || grp == 0 || buf == 0) {
        return EINVAL;
    }
    struct ctb_darwin_group *dst = (struct ctb_darwin_group *)grp;
    pthread_mutex_lock(&s_getpw_mutex);
    getgrnam_t legacy = (getgrnam_t)ctb_lookup_libsystem(&s_legacy, "getgrnam");
    struct ctb_darwin_group *src = (legacy != 0)
        ? CTB_DARWIN_CALL1(struct ctb_darwin_group *, legacy, name)
        : 0;
    if (src != 0 && src->gr_name != 0) {
        memset(dst, 0, sizeof(*dst));
        dst->gr_gid = src->gr_gid;
        size_t cur = 0;
        int err = ctb_pack_pw_str(src->gr_name, &dst->gr_name, buf, buflen, &cur);
        if (err == 0) err = ctb_pack_pw_str(src->gr_passwd, &dst->gr_passwd, buf, buflen, &cur);
        if (err == 0) err = ctb_pack_empty_gr_mem(&dst->gr_mem, buf, buflen, &cur);
        pthread_mutex_unlock(&s_getpw_mutex);
        if (err != 0) {
            return err;
        }
        if (result != 0) {
            *result = dst;
        }
        return 0;
    }
    pthread_mutex_unlock(&s_getpw_mutex);

    int gfd = ctb_open_common("/etc/group", O_RDONLY | CTB_O_CLOEXEC, 0);
    if (gfd < 0) {
        return 0;
    }
    char grfile[4096];
    ssize_t gn = read(gfd, grfile, sizeof(grfile) - 1);
    (void)ctb_raw_close(gfd);
    if (gn <= 0) {
        return 0;
    }
    grfile[gn] = '\0';
    char *line = grfile;
    while (*line != '\0') {
        char *eol = line;
        while (*eol != '\0' && *eol != '\n') {
            eol++;
        }
        char next_ch = *eol;
        *eol = '\0';
        if (line[0] != '#' && line[0] != '\0') {
            char *fields[4];
            int fc = 0;
            char *p = line;
            fields[fc++] = p;
            while (*p != '\0' && fc < 4) {
                if (*p == ':') {
                    *p = '\0';
                    fields[fc++] = p + 1;
                }
                p++;
            }
            if (fc >= 3 && strcmp(fields[0], name) == 0) {
                memset(dst, 0, sizeof(*dst));
                dst->gr_gid = (gid_t)strtoul(fields[2], 0, 10);
                size_t cur = 0;
                int err = ctb_pack_pw_str(fields[0], &dst->gr_name, buf, buflen, &cur);
                if (err == 0) err = ctb_pack_pw_str(fields[1], &dst->gr_passwd, buf, buflen, &cur);
                if (err == 0) err = ctb_pack_empty_gr_mem(&dst->gr_mem, buf, buflen, &cur);
                if (err != 0) {
                    return err;
                }
                if (result != 0) {
                    *result = dst;
                }
                return 0;
            }
        }
        line = (next_ch == '\n') ? (eol + 1) : eol;
    }
    return 0;
}

int ttyname_r(int fd, char *buf, size_t len) {
    typedef int (*fn_r_t)(int, char *, size_t);
    typedef char *(*fn_t)(int);
    static void *volatile s_fn_r = 0;
    static void *volatile s_fn = 0;
    fn_r_t native = (fn_r_t)ctb_lookup_libsystem(&s_fn_r, "ttyname_r");
    if (native != 0) {
        return CTB_DARWIN_CALL3(int, native, fd, buf, len);
    }
    if (buf == 0 || len == 0) {
        return EINVAL;
    }
    fn_t legacy = (fn_t)ctb_lookup_libsystem(&s_fn, "ttyname");
    if (legacy == 0) {
        return ENOTTY;
    }
    pthread_mutex_lock(&s_strerror_mutex);
    char *s = CTB_DARWIN_CALL1(char *, legacy, fd);
    int rc = 0;
    if (s == 0) {
        rc = (errno != 0) ? errno : ENOTTY;
    } else {
        size_t slen = strlen(s) + 1u;
        if (slen > len) {
            rc = ERANGE;
        } else {
            memcpy(buf, s, slen);
        }
    }
    pthread_mutex_unlock(&s_strerror_mutex);
    return rc;
}

int pthread_sigmask(int how, const sigset_t *set, sigset_t *oset) {
    typedef int (*fn_t)(int, const sigset_t *, sigset_t *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "pthread_sigmask");
    if (native != 0) {
        return CTB_DARWIN_CALL3(int, native, how, set, oset);
    }
    static void *volatile s_sp = 0;
    fn_t sp = (fn_t)ctb_lookup_libsystem(&s_sp, "sigprocmask");
    if (sp != 0) {
        if (CTB_DARWIN_CALL3(int, sp, how, set, oset) == 0) {
            return 0;
        }
        return (errno != 0) ? errno : EINVAL;
    }
    return ENOSYS;
}

#ifdef sigfillset
#undef sigfillset
#endif
int sigfillset(sigset_t *set) {
    typedef int (*fn_t)(sigset_t *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "sigfillset");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, set);
    }
    if (set == 0) {
        errno = EINVAL;
        return -1;
    }
    *set = ~(sigset_t)0;
    return 0;
}

char *strsignal(int sig) {
    typedef char *(*fn_t)(int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "strsignal");
    if (native != 0) {
        return CTB_DARWIN_CALL1(char *, native, sig);
    }
    static const char *const s_names[32] = {
        "Signal 0", "Hangup", "Interrupt", "Quit",
        "Illegal instruction", "Trace/BPT trap", "Abort trap", "EMT trap",
        "Floating point exception", "Killed", "Bus error", "Segmentation fault",
        "Bad system call", "Broken pipe", "Alarm clock", "Terminated",
        "Urgent I/O condition", "Suspended (signal)", "Suspended", "Continued",
        "Child exited", "Stopped (tty input)", "Stopped (tty output)", "I/O possible",
        "Cputime limit exceeded", "Filesize limit exceeded", "Virtual timer expired",
        "Profiling timer expired", "Window size changes", "Information request",
        "User defined signal 1", "User defined signal 2"
    };
    if (sig >= 0 && sig < 32) {
        return (char *)s_names[sig];
    }
    return (char *)"Unknown signal";
}

char *nl_langinfo(int item) {
    typedef char *(*fn_t)(int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "nl_langinfo");
    if (native != 0) {
        return CTB_DARWIN_CALL1(char *, native, item);
    }
    switch (item) {
        case 0:  return (char *)"UTF-8";                /* CODESET */
        case 1:  return (char *)"%a %b %e %H:%M:%S %Y"; /* D_T_FMT */
        case 2:  return (char *)"%m/%d/%y";             /* D_FMT */
        case 3:  return (char *)"%H:%M:%S";             /* T_FMT */
        case 4:  return (char *)"%I:%M:%S %p";          /* T_FMT_AMPM */
        case 5:  return (char *)"AM";                   /* AM_STR */
        case 6:  return (char *)"PM";                   /* PM_STR */
        case 50: return (char *)".";                    /* RADIXCHAR */
        case 51: return (char *)"";                     /* THOUSEP */
        case 52: return (char *)"^[yY]";                /* YESEXPR */
        case 53: return (char *)"^[nN]";                /* NOEXPR */
        default: return (char *)"";
    }
}

int getpgid(pid_t pid) {
    typedef int (*fn_t)(pid_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "getpgid");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, pid);
    }
    if (pid == 0 || pid == getpid()) {
        typedef int (*pgrp_t)(void);
        static void *volatile s_pgrp = 0;
        pgrp_t pgrp = (pgrp_t)ctb_lookup_libsystem(&s_pgrp, "getpgrp");
        if (pgrp != 0) {
            return CTB_DARWIN_CALL0(int, pgrp);
        }
    }
    errno = ENOSYS;
    return -1;
}

int getsid(pid_t pid) {
    typedef int (*fn_t)(pid_t);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "getsid");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, pid);
    }
    (void)pid;
    errno = ENOSYS;
    return -1;
}

int sched_get_priority_min(int policy) {
    typedef int (*fn_t)(int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "sched_get_priority_min");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, policy);
    }
    (void)policy;
    return 15;
}

int sched_get_priority_max(int policy) {
    typedef int (*fn_t)(int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "sched_get_priority_max");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, policy);
    }
    (void)policy;
    return 47;
}

struct ctb_sockaddr_in {
    uint8_t  sin_len;
    uint8_t  sin_family;
    uint16_t sin_port;
    uint32_t sin_addr;
    char     sin_zero[8];
};

struct ctb_ifaddrs {
    struct ctb_ifaddrs *ifa_next;
    char               *ifa_name;
    unsigned int        ifa_flags;
    void               *ifa_addr;
    void               *ifa_netmask;
    void               *ifa_dstaddr;
    void               *ifa_data;
};

int getifaddrs(void **ifap) {
    typedef int (*fn_t)(void **);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "getifaddrs");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, ifap);
    }
    if (ifap == 0) {
        errno = EINVAL;
        return -1;
    }
    /* Synthesize standard loopback `lo0` (127.0.0.1/8, IFF_UP|IFF_LOOPBACK|IFF_RUNNING). */
    size_t total = sizeof(struct ctb_ifaddrs) + 4u + 2u * sizeof(struct ctb_sockaddr_in);
    uint8_t *blk = (uint8_t *)calloc(1u, total);
    if (blk == 0) {
        errno = ENOMEM;
        return -1;
    }
    struct ctb_ifaddrs *ifa = (struct ctb_ifaddrs *)(void *)blk;
    char *nm = (char *)(blk + sizeof(struct ctb_ifaddrs));
    struct ctb_sockaddr_in *addr =
        (struct ctb_sockaddr_in *)(void *)(blk + sizeof(struct ctb_ifaddrs) + 4u);
    struct ctb_sockaddr_in *mask = addr + 1;
    memcpy(nm, "lo0", 4u);
    addr->sin_len = (uint8_t)sizeof(*addr);
    addr->sin_family = 2u; /* AF_INET */
    addr->sin_addr = 0x7f000001u; /* big-endian 127.0.0.1 */
    mask->sin_len = (uint8_t)sizeof(*mask);
    mask->sin_family = 2u;
    mask->sin_addr = 0xff000000u;
    ifa->ifa_name = nm;
    ifa->ifa_flags = 0x49u; /* IFF_UP (0x1) | IFF_LOOPBACK (0x8) | IFF_RUNNING (0x40) */
    ifa->ifa_addr = addr;
    ifa->ifa_netmask = mask;
    *ifap = ifa;
    return 0;
}

void freeifaddrs(void *ifa) {
    typedef void (*fn_t)(void *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "freeifaddrs");
    if (native != 0) {
        CTB_DARWIN_CALL1_VOID(native, ifa);
        return;
    }
    struct ctb_ifaddrs *cur = (struct ctb_ifaddrs *)ifa;
    while (cur != 0) {
        struct ctb_ifaddrs *next = cur->ifa_next;
        free(cur);
        cur = next;
    }
}

struct ctb_if_nameindex {
    unsigned int if_index;
    char        *if_name;
};

void *if_nameindex(void) {
    typedef void *(*fn_t)(void);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "if_nameindex");
    if (native != 0) {
        return CTB_DARWIN_CALL0(void *, native);
    }
    uint8_t *blk = (uint8_t *)calloc(1u, 2u * sizeof(struct ctb_if_nameindex) + 4u);
    if (blk == 0) {
        errno = ENOMEM;
        return 0;
    }
    struct ctb_if_nameindex *arr = (struct ctb_if_nameindex *)(void *)blk;
    char *nm = (char *)(blk + 2u * sizeof(struct ctb_if_nameindex));
    memcpy(nm, "lo0", 4u);
    arr[0].if_index = 1u;
    arr[0].if_name = nm;
    return arr;
}

void if_freenameindex(void *ptr) {
    typedef void (*fn_t)(void *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "if_freenameindex");
    if (native != 0) {
        CTB_DARWIN_CALL1_VOID(native, ptr);
        return;
    }
    free(ptr);
}

char *if_indextoname(unsigned int ifindex, char *ifname) {
    typedef char *(*fn_t)(unsigned int, char *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "if_indextoname");
    if (native != 0) {
        return CTB_DARWIN_CALL2(char *, native, ifindex, ifname);
    }
    if (ifindex == 1u && ifname != 0) {
        memcpy(ifname, "lo0", 4u);
        return ifname;
    }
    errno = ENXIO;
    return 0;
}

int getnameinfo(
    const void *sa,
    uint32_t salen,
    char *host,
    uint32_t hostlen,
    char *serv,
    uint32_t servlen,
    int flags
) {
    typedef int (*fn_t)(
        const void *, uint32_t, char *, uint32_t, char *, uint32_t, int
    );
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "getnameinfo");
    if (native != 0) {
        return CTB_DARWIN_CALL7(
            int, native, sa, salen, host, hostlen, serv, servlen, flags
        );
    }
    if (sa == 0 || salen < 4u) {
        return 6; /* EAI_FAMILY */
    }
    const uint8_t *raw = (const uint8_t *)sa;
    uint8_t family = raw[1];
    if (family != 2u || salen < sizeof(struct ctb_sockaddr_in)) {
        return 6; /* EAI_FAMILY */
    }
    if ((flags & 4) != 0 && (flags & 2) == 0) { /* NI_NAMEREQD && !NI_NUMERICHOST */
        return 8; /* EAI_NONAME */
    }
    const struct ctb_sockaddr_in *sin = (const struct ctb_sockaddr_in *)sa;
    if (host != 0 && hostlen > 0u) {
        const uint8_t *ip = (const uint8_t *)&sin->sin_addr;
        int n = snprintf(
            host, (size_t)hostlen, "%u.%u.%u.%u", ip[0], ip[1], ip[2], ip[3]
        );
        if (n < 0 || (uint32_t)n >= hostlen) {
            return 12; /* EAI_OVERFLOW */
        }
    }
    if (serv != 0 && servlen > 0u) {
        uint16_t port = sin->sin_port; /* network == big-endian on PPC */
        int n = snprintf(serv, (size_t)servlen, "%u", (unsigned int)port);
        if (n < 0 || (uint32_t)n >= servlen) {
            return 12;
        }
    }
    return 0;
}

int host_processor_info(
    uint32_t host,
    int flavor,
    unsigned int *out_processor_count,
    void **out_processor_info,
    unsigned int *out_processor_infoCnt
) {
    typedef int (*fn_t)(
        uint32_t, int, unsigned int *, void **, unsigned int *
    );
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "host_processor_info");
    if (native != 0) {
        return CTB_DARWIN_CALL5(
            int,
            native,
            host,
            flavor,
            out_processor_count,
            out_processor_info,
            out_processor_infoCnt
        );
    }
    if (out_processor_count != 0) *out_processor_count = 0u;
    if (out_processor_info != 0) *out_processor_info = 0;
    if (out_processor_infoCnt != 0) *out_processor_infoCnt = 0u;
    return 4; /* KERN_INVALID_ARGUMENT / unsupported */
}

int host_statistics(
    unsigned int host_priv,
    int flavor,
    int *host_info_out,
    unsigned int *host_info_outCnt
) {
    typedef int (*fn_t)(unsigned int, int, int *, unsigned int *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "host_statistics");
    if (native != 0) {
        return CTB_DARWIN_CALL4(
            int, native, host_priv, flavor, host_info_out, host_info_outCnt
        );
    }
    if (host_info_out != 0 && host_info_outCnt != 0 && *host_info_outCnt > 0u) {
        memset(host_info_out, 0, (size_t)(*host_info_outCnt) * sizeof(int));
    }
    return 4;
}

int task_for_pid(uint32_t target_tport, int pid, uint32_t *t) {
    typedef int (*fn_t)(uint32_t, int, uint32_t *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "task_for_pid");
    if (native != 0) {
        return CTB_DARWIN_CALL3(int, native, target_tport, pid, t);
    }
    if (t != 0) {
        *t = 0u;
    }
    return 5; /* KERN_FAILURE */
}

int sysctlbyname(
    const char *name,
    void *oldp,
    size_t *oldlenp,
    const void *newp,
    size_t newlen
) {
    typedef int (*fn_t)(const char *, void *, size_t *, const void *, size_t);
    typedef int (*sysctl_t)(int *, unsigned int, void *, size_t *, const void *, size_t);
    static void *volatile s_fn = 0;
    static void *volatile s_sc = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "sysctlbyname");
    if (native != 0) {
        return CTB_DARWIN_CALL5(int, native, name, oldp, oldlenp, newp, newlen);
    }
    if (name == 0) {
        errno = EINVAL;
        return -1;
    }
    sysctl_t sc = (sysctl_t)ctb_lookup_libsystem(&s_sc, "sysctl");
    if (sc != 0) {
        int mib[2] = { 0, 0 };
        if (strcmp(name, "hw.ncpu") == 0) { mib[0] = 6; mib[1] = 3; }
        else if (strcmp(name, "hw.physmem") == 0) { mib[0] = 6; mib[1] = 5; }
        else if (strcmp(name, "hw.usermem") == 0) { mib[0] = 6; mib[1] = 6; }
        else if (strcmp(name, "hw.pagesize") == 0) { mib[0] = 6; mib[1] = 7; }
        else if (strcmp(name, "hw.machine") == 0) { mib[0] = 6; mib[1] = 1; }
        else if (strcmp(name, "hw.model") == 0) { mib[0] = 6; mib[1] = 2; }
        else if (strcmp(name, "kern.ostype") == 0) { mib[0] = 1; mib[1] = 1; }
        else if (strcmp(name, "kern.osrelease") == 0) { mib[0] = 1; mib[1] = 2; }
        else if (strcmp(name, "kern.hostname") == 0) { mib[0] = 1; mib[1] = 10; }
        if (mib[0] != 0) {
            return CTB_DARWIN_CALL6(
                int, sc, mib, 2u, oldp, oldlenp, newp, newlen
            );
        }
        if (strcmp(name, "hw.memsize") == 0 && oldp != 0 && oldlenp != 0 && *oldlenp >= sizeof(uint64_t)) {
            uint32_t phys32 = 0u;
            size_t len32 = sizeof(phys32);
            mib[0] = 6;
            mib[1] = 5; /* HW_PHYSMEM */
            if (CTB_DARWIN_CALL6(int, sc, mib, 2u, &phys32, &len32, 0, 0u) == 0 && phys32 > 0u) {
                uint64_t phys64 = (uint64_t)phys32;
                memcpy(oldp, &phys64, sizeof(phys64));
                *oldlenp = sizeof(phys64);
                return 0;
            }
        }
    }
    errno = ENOENT;
    return -1;
}

int mlockall(int flags) {
    typedef int (*fn_t)(int);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "mlockall");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, flags);
    }
    (void)flags;
    errno = ENOSYS;
    return -1;
}

int sem_wait(void *sem) {
    typedef int (*fn_t)(void *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "sem_wait");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, sem);
    }
    errno = ENOSYS;
    return -1;
}

int sem_trywait(void *sem) {
    typedef int (*fn_t)(void *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "sem_trywait");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, sem);
    }
    errno = ENOSYS;
    return -1;
}

int sem_post(void *sem) {
    typedef int (*fn_t)(void *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "sem_post");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, sem);
    }
    errno = ENOSYS;
    return -1;
}

int sem_close(void *sem) {
    typedef int (*fn_t)(void *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "sem_close");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, sem);
    }
    errno = ENOSYS;
    return -1;
}

int sem_unlink(const char *name) {
    typedef int (*fn_t)(const char *);
    static void *volatile s_fn = 0;
    fn_t native = (fn_t)ctb_lookup_libsystem(&s_fn, "sem_unlink");
    if (native != 0) {
        return CTB_DARWIN_CALL1(int, native, name);
    }
    errno = ENOSYS;
    return -1;
}

#endif /* __powerpc__ */
