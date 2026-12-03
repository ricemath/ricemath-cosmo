#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>

#include "ricemath_cosmo.h"

/* One check. A failure prints one line that names it and sets the exit code. */
static int checks;
static int failed;

static void expect(int cond, const char *tag, const char *name)
{
    checks++;
    if (!cond) {
        printf("FAIL %s %s\n", tag, name);
        failed = 1;
    }
}

/* Keep each API call in a typed helper so macro expansion does not multiply
 * the control flow of the smoke-test driver. */
#define DEFINE_CALLS(T, PS)                                                                                   \
    typedef T scalar_##T;                                                                                     \
    static void call_z_##T(int32_t (*fn)(const PS *p, T z, scalar_##T *out, rm_cosmo_error_detail *),         \
                          const PS *p, const char *tag, const char *label)                                    \
    {                                                                                                         \
        T out = (T)-123;                                                                                      \
        int32_t st = fn(p, (T)1, &out, NULL);                                                                 \
        expect(st == 0 && isfinite(out), tag, label);                                                         \
    }                                                                                                         \
    static void call_bare_##T(int32_t (*fn)(const PS *p, scalar_##T *out, rm_cosmo_error_detail *),           \
                             const PS *p, const char *tag, const char *label)                                 \
    {                                                                                                         \
        T out = (T)-123;                                                                                      \
        int32_t st = fn(p, &out, NULL);                                                                       \
        expect(st == 0 && isfinite(out), tag, label);                                                         \
    }                                                                                                         \
    static void call_pair_##T(int32_t (*fn)(const PS *p, T a, T b, scalar_##T *out, rm_cosmo_error_detail *), \
                             const PS *p, T a, T b,                                                           \
                             const char *tag, const char *label)                                              \
    {                                                                                                         \
        T out = (T)-123;                                                                                      \
        int32_t st = fn(p, a, b, &out, NULL);                                                                 \
        expect(st == 0 && isfinite(out), tag, label);                                                         \
    }                                                                                                         \
    static void call_inv_##T(int32_t (*fwd)(const PS *p, T z, scalar_##T *out, rm_cosmo_error_detail *),      \
                            int32_t (*inv)(const PS *p, T z, scalar_##T *out, rm_cosmo_error_detail *),       \
                            const PS *p, double tol,                                                          \
                            const char *tag, const char *label)                                               \
    {                                                                                                         \
        T value = (T)-123;                                                                                    \
        T back = (T)-123;                                                                                     \
        int32_t stf = fwd(p, (T)1, &value, NULL);                                                             \
        int32_t sti = inv(p, value, &back, NULL);                                                             \
        expect(stf == 0 && sti == 0 && isfinite(back)                                                         \
                   && fabs((double)back - 1.0) <= tol, tag, label);                                           \
    }

DEFINE_CALLS(double, rm_cosmo_params)
DEFINE_CALLS(float, rm_cosmo_params_f32)

#define CALL_Z(T, fn, p, tag, label) call_z_##T(fn, &(p), tag, label)
#define CALL_BARE(T, fn, p, tag, label) call_bare_##T(fn, &(p), tag, label)
#define CALL_PAIR(T, fn, p, a, b, tag, label)                                                                 \
    call_pair_##T(fn, &(p), (T)(a), (T)(b), tag, label)
#define CALL_INV(T, fwd, inv, p, tol, tag, label)                                                             \
    call_inv_##T(fwd, inv, &(p), (double)(tol), tag, label)

/* Define focused checks for each numeric type; SX is empty for f64 or _f32. */
#define DEFINE_CHECKS(T, PS, VS, SX, REL, ITOL, SP, OK, SV, OF, TAG)                                          \
    static void check_layout##SX(void)                                                                        \
    {                                                                                                         \
        expect(sizeof(PS) == (size_t)(SP), TAG, "sizeof params");                                             \
        expect(offsetof(PS, kind) == (size_t)(OK), TAG, "offset kind");                                       \
        expect(offsetof(PS, dark_energy) == (size_t)(OK) + (size_t)4,                                         \
            TAG, "offset dark_energy");                                                                       \
        expect(sizeof(VS) == (size_t)(SV), TAG, "sizeof values");                                             \
        expect(offsetof(VS, flat) == (size_t)(OF), TAG, "offset flat");                                       \
    }                                                                                                         \
    static void check_model##SX(PS p)                                                                         \
    {                                                                                                         \
        VS mv;                                                                                                \
        T out;                                                                                                \
        int32_t st;                                                                                           \
        double ref;                                                                                           \
        double rel;                                                                                           \
        memset(&mv, 0, sizeof mv);                                                                            \
        mv.flat = -1;                                                                                         \
        mv.ok0 = (T)1;                                                                                        \
        st = rm_cosmo_model##SX(&p, &mv, NULL);                                                               \
        expect(st == 0 && mv.flat == 1 && mv.ok0 == (T)0, TAG,                                                \
            "model flat ok0");                                                                                \
        out = (T)-123;                                                                                        \
        st = rm_cosmo_lookback_time##SX(&p, (T)0, &out, NULL);                                                \
        expect(st == 0 && out == (T)0, TAG, "lookback z0");                                                   \
        out = (T)-123;                                                                                        \
        st = rm_cosmo_comoving_distance_between##SX(&p, (T)1, (T)1, &out, NULL);                              \
        expect(st == 0 && out == (T)0, TAG, "between 1,1");                                                   \
        out = (T)-123;                                                                                        \
        st = rm_cosmo_hubble_time##SX(&p, &out, NULL);                                                        \
        ref = 977.7922216807892 / 70.0;                                                                       \
        rel = fabs((double)out - ref) / fabs(ref);                                                            \
        expect(st == 0 && rel < (double)(REL), TAG, "hubble_time");                                           \
    }                                                                                                         \
    static void check_expansion##SX(PS p)                                                                     \
    {                                                                                                         \
        CALL_Z(T, rm_cosmo_e_function##SX, p, TAG, "e_function");                                             \
        CALL_Z(T, rm_cosmo_inv_e_function##SX, p, TAG, "inv_e_function");                                     \
        CALL_Z(T, rm_cosmo_hubble_parameter##SX, p, TAG, "hubble_parameter");                                 \
        CALL_Z(T, rm_cosmo_comoving_distance##SX, p, TAG, "comoving_distance");                               \
        CALL_Z(T, rm_cosmo_luminosity_distance##SX, p, TAG, "luminosity_distance");                           \
        CALL_Z(T, rm_cosmo_angular_diameter_distance##SX, p, TAG, "angular_diameter_distance");               \
    }                                                                                                         \
    static void check_density##SX(PS p)                                                                       \
    {                                                                                                         \
        CALL_Z(T, rm_cosmo_omega_matter##SX, p, TAG, "omega_matter");                                         \
        CALL_Z(T, rm_cosmo_omega_dark_energy##SX, p, TAG, "omega_dark_energy");                               \
        CALL_Z(T, rm_cosmo_omega_photon##SX, p, TAG, "omega_photon");                                         \
        CALL_Z(T, rm_cosmo_omega_neutrino##SX, p, TAG, "omega_neutrino");                                     \
        CALL_Z(T, rm_cosmo_omega_curvature##SX, p, TAG, "omega_curvature");                                   \
        CALL_Z(T, rm_cosmo_dark_energy_density_scale##SX, p, TAG, "dark_energy_density_scale");               \
        CALL_Z(T, rm_cosmo_dark_energy_w##SX, p, TAG, "dark_energy_w");                                       \
        CALL_Z(T, rm_cosmo_critical_density##SX, p, TAG, "critical_density");                                 \
    }                                                                                                         \
    static void check_time##SX(PS p)                                                                          \
    {                                                                                                         \
        CALL_Z(T, rm_cosmo_lookback_time##SX, p, TAG, "lookback_time");                                       \
        CALL_Z(T, rm_cosmo_age##SX, p, TAG, "age");                                                           \
    }                                                                                                         \
    static void check_distance##SX(PS p)                                                                      \
    {                                                                                                         \
        CALL_Z(T, rm_cosmo_transverse_comoving_distance##SX, p, TAG, "transverse_comoving_distance");         \
        CALL_Z(T, rm_cosmo_comoving_volume##SX, p, TAG, "comoving_volume");                                   \
        CALL_Z(T, rm_cosmo_differential_comoving_volume##SX, p, TAG, "differential_comoving_volume");         \
        CALL_Z(T, rm_cosmo_distance_modulus##SX, p, TAG, "distance_modulus");                                 \
        CALL_Z(T, rm_cosmo_proper_kpc_per_arcmin##SX, p, TAG, "proper_kpc_per_arcmin");                       \
        CALL_Z(T, rm_cosmo_comoving_kpc_per_arcmin##SX, p, TAG, "comoving_kpc_per_arcmin");                   \
        CALL_BARE(T, rm_cosmo_hubble_distance##SX, p, TAG, "hubble_distance");                                \
        CALL_PAIR(T, rm_cosmo_comoving_distance_between##SX, p, 0.5, 2, TAG, "between 0.5,2");                \
        CALL_PAIR(T, rm_cosmo_angular_diameter_distance_between##SX, p, 0.5, 2, TAG, "angular_diameter_distance_between");\
    }                                                                                                         \
    static void check_inverse##SX(PS p)                                                                       \
    {                                                                                                         \
        CALL_INV(T, rm_cosmo_comoving_distance##SX, rm_cosmo_redshift_at_comoving_distance##SX, p, ITOL, TAG, "inverse comoving");\
        CALL_INV(T, rm_cosmo_luminosity_distance##SX, rm_cosmo_redshift_at_luminosity_distance##SX, p, ITOL, TAG, "inverse luminosity");\
        CALL_INV(T, rm_cosmo_distance_modulus##SX, rm_cosmo_redshift_at_distance_modulus##SX, p, ITOL, TAG, "inverse modulus");\
        CALL_INV(T, rm_cosmo_lookback_time##SX, rm_cosmo_redshift_at_lookback_time##SX, p, ITOL, TAG, "inverse lookback");\
        CALL_INV(T, rm_cosmo_age##SX, rm_cosmo_redshift_at_age##SX, p, ITOL, TAG, "inverse age");             \
    }                                                                                                         \
    static void check_errors##SX(PS p)                                                                        \
    {                                                                                                         \
        PS bad;                                                                                               \
        T out;                                                                                                \
        int32_t st;                                                                                           \
        bad = p;                                                                                              \
        bad.h0 = (T)-70;                                                                                      \
        out = (T)-123;                                                                                        \
        st = rm_cosmo_age##SX(&bad, (T)1, &out, NULL);                                                        \
        expect(st == 257 && out == (T)-123, TAG, "h0=-70 keeps marker");                                      \
        out = (T)-123;                                                                                        \
        st = rm_cosmo_distance_modulus##SX(&p, (T)0, &out, NULL);                                             \
        expect(st == 2 && out == (T)-123, TAG, "modulus z0");                                                 \
        bad = p;                                                                                              \
        bad.kind = 9;                                                                                         \
        out = (T)-123;                                                                                        \
        st = rm_cosmo_age##SX(&bad, (T)1, &out, NULL);                                                        \
        expect(st == 257 && out == (T)-123, TAG, "kind 9");                                                   \
        st = rm_cosmo_age##SX(&p, (T)-1, &out, NULL);                                                         \
        expect(st == 513 && out == (T)-123, TAG, "z position");                                               \
        st = rm_cosmo_age##SX(NULL, (T)1, &out, NULL);                                                        \
        expect(st == 260 && out == (T)-123, TAG, "null params");                                              \
        st = rm_cosmo_comoving_distance_between##SX(&p, (T)2, (T)1, &out, NULL);                              \
        expect(st == 769 && out == (T)-123, TAG, "z2 position");                                              \
        st = rm_cosmo_model##SX(&p, NULL, NULL);                                                              \
        expect(st == 516, TAG, "null model out");                                                             \
        st = rm_cosmo_age##SX(&p, (T)1, (T *)0, NULL);                                                        \
        expect(st == 772, TAG, "null out");                                                                   \
        out = (T)-123;                                                                                        \
        st = rm_cosmo_e_function##SX(&p, (T)1, &out, NULL);                                                   \
        expect(st == 0, TAG, "status 0 call");                                                                \
    }                                                                                                         \
    static void check_type##SX(void)                                                                          \
    {                                                                                                         \
        PS p = {0, 0, 0, 0, 0, 0, 0, 0, 0};                                                                   \
        p.h0 = (T)70;                                                                                         \
        p.om0 = (T)0.3;                                                                                       \
        p.ode0 = (T)0;                                                                                        \
        p.t_cmb0 = (T)2.725;                                                                                  \
        p.n_eff = (T)3.046;                                                                                   \
        p.w0 = (T)0;                                                                                          \
        p.wa = (T)0;                                                                                          \
        p.kind = RM_COSMO_KIND_FLAT;                                                                          \
        p.dark_energy = RM_COSMO_DE_LAMBDA;                                                                   \
        check_layout##SX();                                                                                   \
        check_model##SX(p);                                                                                   \
        check_expansion##SX(p);                                                                               \
        check_density##SX(p);                                                                                 \
        check_time##SX(p);                                                                                    \
        check_distance##SX(p);                                                                                \
        check_inverse##SX(p);                                                                                 \
        check_errors##SX(p);                                                                                  \
    }

DEFINE_CHECKS(double, rm_cosmo_params, rm_cosmo_model_values, , 1e-12, 1e-9, 64, 56, 64, 56, "f64")
DEFINE_CHECKS(float, rm_cosmo_params_f32, rm_cosmo_model_values_f32, _f32, 1e-6, 1e-3, 36, 28, 32, 28, "f32")

static void check_names(void)
{
    static const char *const names[] = {
        "ok",
        "invalid_input",
        "no_value",
        "no_convergence",
        "null_pointer",
        "panic",
        "unknown_error"
    };
    int32_t s;

    for (s = 0; s <= 6; s++) {
        const char *got = rm_cosmo_status_name(s);
        expect(got != NULL && strcmp(got, names[s]) == 0, "name", names[s]);
        expect(strcmp(rm_cosmo_error_kind_name(s), names[s]) == 0, "code", names[s]);
        expect(strcmp(rm_cosmo_error_kind_name(s + 256), names[s]) == 0, "code", names[s]);
    }
    {
        const char *unknown = rm_cosmo_status_name(99);
        const char *version = rm_cosmo_version();
        expect(unknown != NULL && strcmp(unknown, "unknown") == 0, "name", "unknown");
        expect(version != NULL && version[0] != '\0', "version", "nonempty");
    }
}

int main(void)
{
    check_names();
    expect(rm_cosmo_error_kind(513) == 1, "code", "kind");
    expect(strcmp(rm_cosmo_error_kind_name(99), "unknown") == 0, "code", "unknown");
    check_type();
    check_type_f32();
    printf("%d checks\n", checks);
    return failed ? 1 : 0;
}
