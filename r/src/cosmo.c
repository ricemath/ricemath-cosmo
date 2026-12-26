#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <stdlib.h>
#include <string.h>

#include "ricemath_cosmo.h"
#include "ricemath_cosmo_uncertain.h"

typedef void (*any_fn)(void);

typedef struct entry {
    const char *name;
    int nargs; /* number of numeric arguments after params */
    any_fn f64;
    any_fn f32;
} entry;

#define E(n, k) {#n, k, (any_fn)rm_cosmo_##n, (any_fn)rm_cosmo_##n##_f32}
/* A function that has a double form only. */
#define E64(n, k) {#n, k, (any_fn)rm_cosmo_##n, NULL}

static const entry table[] = {
    E(e_function, 1), E(inv_e_function, 1), E(hubble_parameter, 1),
    E(comoving_distance, 1), E(luminosity_distance, 1), E(angular_diameter_distance, 1),
    E(omega_matter, 1), E(omega_dark_energy, 1), E(omega_photon, 1), E(omega_neutrino, 1),
    E(omega_curvature, 1), E(dark_energy_density_scale, 1), E(dark_energy_w, 1),
    E(critical_density, 1), E(lookback_time, 1), E(age, 1),
    E(transverse_comoving_distance, 1), E(comoving_volume, 1),
    E(differential_comoving_volume, 1), E(distance_modulus, 1),
    E(proper_kpc_per_arcmin, 1), E(comoving_kpc_per_arcmin, 1),
    E(hubble_time, 0), E(hubble_distance, 0),
    E(comoving_distance_between, 2), E(angular_diameter_distance_between, 2),
    E(redshift_at_comoving_distance, 1), E(redshift_at_luminosity_distance, 1),
    E(redshift_at_distance_modulus, 1), E(redshift_at_lookback_time, 1),
    E(redshift_at_age, 1), E(growth_factor, 1), E(growth_rate, 1),
    E(particle_horizon, 1), E(sound_horizon, 2), E(comoving_volume_between, 2),
    E(power_spectrum_eh98, 6), E(sigma8_from_amplitude, 4), E(amplitude_from_sigma8, 4),
    E(proper_kpc_per_arcsec, 1), E(lookback_time_between, 2), E(survey_comoving_volume, 3),
    E(virial_overdensity_bn98, 1), E(halo_radius_kpc, 3), E(halo_mass_msun, 3),
    E64(luminosity_erg_s, 2), E64(flux_erg_s_cm2, 2), E64(band_luminosity_erg_s, 3),
};

/* Functions that take no params: k or the physical densities come as plain numbers. */
static const entry table_np[] = {
    E(transfer_eh98, 5), E(transfer_eh98_nowiggle, 5),
    E(recombination_redshift_hs96, 2), E(drag_redshift_eh98, 2),
    E(nfw_density_msun_kpc3, 4), E(nfw_enclosed_mass_msun, 4), E(nfw_circular_velocity_km_s, 4),
    E(nfw_potential_km2_s2, 4), E(nfw_convert_concentration, 3),
};

/* The nine numbers of params: kind, dark_energy, h0, om0, ode0, t_cmb0, n_eff, w0, wa. */
static void fill64(const double *p, rm_cosmo_params *c) {
    c->kind = p[0] != 0.0 ? 1 : 0;
    c->dark_energy = (p[1] > 0.0 ? 1 : 0) + (p[1] > 1.0 ? 1 : 0);
    c->h0 = p[2]; c->om0 = p[3]; c->ode0 = p[4]; c->t_cmb0 = p[5];
    c->n_eff = p[6]; c->w0 = p[7]; c->wa = p[8];
}

static void fill32(const double *p, rm_cosmo_params_f32 *c) {
    c->kind = p[0] != 0.0 ? 1 : 0;
    c->dark_energy = (p[1] > 0.0 ? 1 : 0) + (p[1] > 1.0 ? 1 : 0);
    c->h0 = (float)p[2]; c->om0 = (float)p[3]; c->ode0 = (float)p[4]; c->t_cmb0 = (float)p[5];
    c->n_eff = (float)p[6]; c->w0 = (float)p[7]; c->wa = (float)p[8];
}

/* Build the result list(code, values, field). */
static SEXP result(int32_t code, const double *vals, int n, const rm_cosmo_error_detail *d) {
    SEXP out = PROTECT(allocVector(VECSXP, 3));
    SEXP names = PROTECT(allocVector(STRSXP, 3));
    SET_STRING_ELT(names, 0, mkChar("code"));
    SET_STRING_ELT(names, 1, mkChar("values"));
    SET_STRING_ELT(names, 2, mkChar("field"));
    setAttrib(out, R_NamesSymbol, names);
    SET_VECTOR_ELT(out, 0, ScalarInteger(code));
    SEXP v = PROTECT(allocVector(REALSXP, code == 0 ? n : 0));
    for (int i = 0; code == 0 && i < n; i++) REAL(v)[i] = vals[i];
    SET_VECTOR_ELT(out, 1, v);
    char field[sizeof d->field + 1];
    memcpy(field, d->field, sizeof d->field);
    field[sizeof d->field] = '\0';
    SET_VECTOR_ELT(out, 2, mkString(field));
    UNPROTECT(3);
    return out;
}

static void check_params(SEXP params) {
    if (TYPEOF(params) != REALSXP || XLENGTH(params) != 9)
        error("params must be a numeric vector of length 9");
}

SEXP C_rm_call(SEXP name, SEXP params, SEXP args, SEXP single) {
    if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1) error("name must be one string");
    check_params(params);
    if (TYPEOF(args) != REALSXP) error("args must be numeric");
    const char *nm = CHAR(STRING_ELT(name, 0));
    const entry *e = NULL;
    for (size_t i = 0; i < sizeof table / sizeof table[0]; i++) {
        if (strcmp(table[i].name, nm) == 0) { e = &table[i]; break; }
    }
    if (e == NULL) error("unknown function: %s", nm);
    if (XLENGTH(args) != e->nargs) error("%s needs %d numeric arguments", nm, e->nargs);
    const double *a = REAL(args);
    const double *p = REAL(params);
    rm_cosmo_error_detail d;
    memset(&d, 0, sizeof d);
    int32_t code;
    double out64 = 0.0;
    if (asLogical(single) == 1) {
        if (e->f32 == NULL) error("%s has a double form only", nm);
        rm_cosmo_params_f32 c;
        fill32(p, &c);
        float out = 0.0f;
        switch (e->nargs) {
        case 0:
            code = ((int32_t (*)(const rm_cosmo_params_f32 *, float *, rm_cosmo_error_detail *))e->f32)(&c, &out, &d);
            break;
        case 1:
            code = ((int32_t (*)(const rm_cosmo_params_f32 *, float, float *, rm_cosmo_error_detail *))e->f32)(&c, (float)a[0], &out, &d);
            break;
        case 2:
            code = ((int32_t (*)(const rm_cosmo_params_f32 *, float, float, float *, rm_cosmo_error_detail *))e->f32)(&c, (float)a[0], (float)a[1], &out, &d);
            break;
        case 3:
            code = ((int32_t (*)(const rm_cosmo_params_f32 *, float, float, float, float *, rm_cosmo_error_detail *))e->f32)(&c, (float)a[0], (float)a[1], (float)a[2], &out, &d);
            break;
        case 4:
            code = ((int32_t (*)(const rm_cosmo_params_f32 *, float, float, float, float, float *, rm_cosmo_error_detail *))e->f32)(&c, (float)a[0], (float)a[1], (float)a[2], (float)a[3], &out, &d);
            break;
        default:
            code = ((int32_t (*)(const rm_cosmo_params_f32 *, float, float, float, float, float, float, float *, rm_cosmo_error_detail *))e->f32)(&c, (float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], (float)a[5], &out, &d);
            break;
        }
        out64 = (double)out;
    } else {
        rm_cosmo_params c;
        fill64(p, &c);
        switch (e->nargs) {
        case 0:
            code = ((int32_t (*)(const rm_cosmo_params *, double *, rm_cosmo_error_detail *))e->f64)(&c, &out64, &d);
            break;
        case 1:
            code = ((int32_t (*)(const rm_cosmo_params *, double, double *, rm_cosmo_error_detail *))e->f64)(&c, a[0], &out64, &d);
            break;
        case 2:
            code = ((int32_t (*)(const rm_cosmo_params *, double, double, double *, rm_cosmo_error_detail *))e->f64)(&c, a[0], a[1], &out64, &d);
            break;
        case 3:
            code = ((int32_t (*)(const rm_cosmo_params *, double, double, double, double *, rm_cosmo_error_detail *))e->f64)(&c, a[0], a[1], a[2], &out64, &d);
            break;
        case 4:
            code = ((int32_t (*)(const rm_cosmo_params *, double, double, double, double, double *, rm_cosmo_error_detail *))e->f64)(&c, a[0], a[1], a[2], a[3], &out64, &d);
            break;
        default:
            code = ((int32_t (*)(const rm_cosmo_params *, double, double, double, double, double, double, double *, rm_cosmo_error_detail *))e->f64)(&c, a[0], a[1], a[2], a[3], a[4], a[5], &out64, &d);
            break;
        }
    }
    return result(code, &out64, 1, &d);
}

SEXP C_rm_call_np(SEXP name, SEXP args, SEXP single) {
    if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1) error("name must be one string");
    if (TYPEOF(args) != REALSXP) error("args must be numeric");
    const char *nm = CHAR(STRING_ELT(name, 0));
    const entry *e = NULL;
    for (size_t i = 0; i < sizeof table_np / sizeof table_np[0]; i++) {
        if (strcmp(table_np[i].name, nm) == 0) { e = &table_np[i]; break; }
    }
    if (e == NULL) error("unknown function: %s", nm);
    if (XLENGTH(args) != e->nargs) error("%s needs %d numeric arguments", nm, e->nargs);
    const double *a = REAL(args);
    rm_cosmo_error_detail d;
    memset(&d, 0, sizeof d);
    int32_t code;
    double out64 = 0.0;
    if (asLogical(single) == 1) {
        float out = 0.0f;
        switch (e->nargs) {
        case 2:
            code = ((int32_t (*)(float, float, float *, rm_cosmo_error_detail *))e->f32)((float)a[0], (float)a[1], &out, &d);
            break;
        case 3:
            code = ((int32_t (*)(float, float, float, float *, rm_cosmo_error_detail *))e->f32)((float)a[0], (float)a[1], (float)a[2], &out, &d);
            break;
        case 4:
            code = ((int32_t (*)(float, float, float, float, float *, rm_cosmo_error_detail *))e->f32)((float)a[0], (float)a[1], (float)a[2], (float)a[3], &out, &d);
            break;
        default:
            code = ((int32_t (*)(float, float, float, float, float, float *, rm_cosmo_error_detail *))e->f32)((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], &out, &d);
            break;
        }
        out64 = (double)out;
    } else {
        switch (e->nargs) {
        case 2:
            code = ((int32_t (*)(double, double, double *, rm_cosmo_error_detail *))e->f64)(a[0], a[1], &out64, &d);
            break;
        case 3:
            code = ((int32_t (*)(double, double, double, double *, rm_cosmo_error_detail *))e->f64)(a[0], a[1], a[2], &out64, &d);
            break;
        case 4:
            code = ((int32_t (*)(double, double, double, double, double *, rm_cosmo_error_detail *))e->f64)(a[0], a[1], a[2], a[3], &out64, &d);
            break;
        default:
            code = ((int32_t (*)(double, double, double, double, double, double *, rm_cosmo_error_detail *))e->f64)(a[0], a[1], a[2], a[3], a[4], &out64, &d);
            break;
        }
    }
    return result(code, &out64, 1, &d);
}

SEXP C_rm_model(SEXP params, SEXP single) {
    check_params(params);
    const double *p = REAL(params);
    rm_cosmo_error_detail d;
    memset(&d, 0, sizeof d);
    double v[8] = {0, 0, 0, 0, 0, 0, 0, 0};
    int32_t code;
    if (asLogical(single) == 1) {
        rm_cosmo_params_f32 c;
        rm_cosmo_model_values_f32 m;
        fill32(p, &c);
        code = rm_cosmo_model_f32(&c, &m, &d);
        if (code == 0) {
            v[0] = m.h0; v[1] = m.om0; v[2] = m.ode0; v[3] = m.ogamma0;
            v[4] = m.onu0; v[5] = m.or0; v[6] = m.ok0; v[7] = m.flat;
        }
    } else {
        rm_cosmo_params c;
        rm_cosmo_model_values m;
        fill64(p, &c);
        code = rm_cosmo_model(&c, &m, &d);
        if (code == 0) {
            v[0] = m.h0; v[1] = m.om0; v[2] = m.ode0; v[3] = m.ogamma0;
            v[4] = m.onu0; v[5] = m.or0; v[6] = m.ok0; v[7] = m.flat;
        }
    }
    return result(code, v, 8, &d);
}


/* Correlated propagation: the _propagate functions of the C library, f64 and f32. */
typedef struct pentry {
    const char *name;
    int takes_model;
    any_fn f64;
    any_fn f32;
} pentry;

#define P(n) {#n, 1, (any_fn)rm_cosmo_##n##_propagate, (any_fn)rm_cosmo_##n##_propagate_f32}
#define PN(n) {#n, 0, (any_fn)rm_cosmo_##n##_propagate, (any_fn)rm_cosmo_##n##_propagate_f32}

static const pentry ptable[] = {
    P(e_function), P(inv_e_function), P(hubble_parameter), P(comoving_distance),
    P(luminosity_distance), P(angular_diameter_distance), P(omega_matter), P(omega_dark_energy),
    P(omega_photon), P(omega_neutrino), P(omega_curvature), P(dark_energy_density_scale),
    P(dark_energy_w), P(critical_density), P(lookback_time), P(age),
    P(transverse_comoving_distance), P(comoving_volume), P(differential_comoving_volume),
    P(distance_modulus), P(proper_kpc_per_arcmin), P(comoving_kpc_per_arcmin), P(hubble_time),
    P(hubble_distance), P(comoving_distance_between), P(angular_diameter_distance_between),
    P(redshift_at_comoving_distance), P(redshift_at_luminosity_distance),
    P(redshift_at_distance_modulus), P(redshift_at_lookback_time), P(redshift_at_age),
    P(growth_factor), P(growth_rate), P(particle_horizon), P(sound_horizon),
    P(comoving_volume_between), P(power_spectrum_eh98), P(sigma8_from_amplitude),
    P(amplitude_from_sigma8),
    PN(transfer_eh98), PN(transfer_eh98_nowiggle), PN(recombination_redshift_hs96),
    PN(drag_redshift_eh98),
};

/* list(code, value, std_dev, note, grad, field, reason) */
SEXP C_rm_propagate(SEXP name, SEXP params, SEXP value, SEXP sd, SEXP corr, SEXP single) {
    if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1) error("name must be one string");
    check_params(params);
    if (TYPEOF(value) != REALSXP || TYPEOF(sd) != REALSXP || XLENGTH(value) != XLENGTH(sd))
        error("value and std_dev must be numeric vectors of the same length");
    const R_xlen_t n = XLENGTH(value);
    if (corr != R_NilValue && (TYPEOF(corr) != REALSXP || XLENGTH(corr) != n * n))
        error("corr must be NULL or a numeric n x n matrix");
    const char *nm = CHAR(STRING_ELT(name, 0));
    const pentry *e = NULL;
    for (size_t i = 0; i < sizeof ptable / sizeof ptable[0]; i++) {
        if (strcmp(ptable[i].name, nm) == 0) { e = &ptable[i]; break; }
    }
    if (e == NULL) error("unknown function: %s", nm);
    rm_cosmo_error_detail d;
    memset(&d, 0, sizeof d);
    int32_t code, note = 0;
    double ov = 0.0, os = 0.0;
    double *g = (double *)R_alloc((size_t)n + 1, sizeof(double));
    for (R_xlen_t i = 0; i <= n; i++) g[i] = 0.0;
    if (asLogical(single) == 1) {
        float *v = (float *)R_alloc((size_t)n + 1, sizeof(float));
        float *s = (float *)R_alloc((size_t)n + 1, sizeof(float));
        float *c = (float *)R_alloc((size_t)(n * n) + 1, sizeof(float));
        float *gf = (float *)R_alloc((size_t)n + 1, sizeof(float));
        float fv = 0.0f, fs = 0.0f;
        for (R_xlen_t i = 0; i < n; i++) { v[i] = (float)REAL(value)[i]; s[i] = (float)REAL(sd)[i]; gf[i] = 0.0f; }
        if (corr != R_NilValue) for (R_xlen_t i = 0; i < n * n; i++) c[i] = (float)REAL(corr)[i];
        const float *cp = corr == R_NilValue ? NULL : c;
        if (e->takes_model) {
            rm_cosmo_params_f32 q;
            fill32(REAL(params), &q);
            code = ((int32_t (*)(const rm_cosmo_params_f32 *, const float *, const float *, const float *, float *, float *, int32_t *, float *, rm_cosmo_error_detail *))e->f32)(&q, v, s, cp, &fv, &fs, &note, gf, &d);
        } else {
            code = ((int32_t (*)(const float *, const float *, const float *, float *, float *, int32_t *, float *, rm_cosmo_error_detail *))e->f32)(v, s, cp, &fv, &fs, &note, gf, &d);
        }
        ov = (double)fv; os = (double)fs;
        for (R_xlen_t i = 0; i < n; i++) g[i] = (double)gf[i];
    } else {
        const double *cp = corr == R_NilValue ? NULL : REAL(corr);
        if (e->takes_model) {
            rm_cosmo_params q;
            fill64(REAL(params), &q);
            code = ((int32_t (*)(const rm_cosmo_params *, const double *, const double *, const double *, double *, double *, int32_t *, double *, rm_cosmo_error_detail *))e->f64)(&q, REAL(value), REAL(sd), cp, &ov, &os, &note, g, &d);
        } else {
            code = ((int32_t (*)(const double *, const double *, const double *, double *, double *, int32_t *, double *, rm_cosmo_error_detail *))e->f64)(REAL(value), REAL(sd), cp, &ov, &os, &note, g, &d);
        }
    }
    static const char *const labels[] = {"code", "value", "std_dev", "note", "grad", "field", "reason"};
    SEXP out = PROTECT(allocVector(VECSXP, 7));
    SEXP names = PROTECT(allocVector(STRSXP, 7));
    for (int i = 0; i < 7; i++) SET_STRING_ELT(names, i, mkChar(labels[i]));
    setAttrib(out, R_NamesSymbol, names);
    SET_VECTOR_ELT(out, 0, ScalarInteger(code));
    SET_VECTOR_ELT(out, 1, ScalarReal(ov));
    SET_VECTOR_ELT(out, 2, ScalarReal(os));
    SET_VECTOR_ELT(out, 3, ScalarInteger(note));
    SEXP gv = PROTECT(allocVector(REALSXP, n));
    for (R_xlen_t i = 0; i < n; i++) REAL(gv)[i] = g[i];
    SET_VECTOR_ELT(out, 4, gv);
    char field[sizeof d.field + 1], reason[sizeof d.reason + 1];
    memcpy(field, d.field, sizeof d.field);
    field[sizeof d.field] = '\0';
    memcpy(reason, d.reason, sizeof d.reason);
    reason[sizeof d.reason] = '\0';
    SET_VECTOR_ELT(out, 5, mkString(field));
    SET_VECTOR_ELT(out, 6, mkString(reason));
    UNPROTECT(3);
    return out;
}

SEXP C_rm_version(void) { return mkString(rm_cosmo_version()); }

SEXP C_rm_kind_name(SEXP code) { return mkString(rm_cosmo_error_kind_name(asInteger(code))); }


/* Keyed halo relations: the key is text, then two numbers. */
SEXP C_rm_call_key(SEXP name, SEXP key, SEXP args, SEXP single) {
    if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1) error("name must be one string");
    if (TYPEOF(key) != STRSXP || XLENGTH(key) != 1) error("key must be one string");
    if (TYPEOF(args) != REALSXP || XLENGTH(args) != 2) error("args must be two numbers");
    const char *nm = CHAR(STRING_ELT(name, 0));
    const char *k = CHAR(STRING_ELT(key, 0));
    const double *a = REAL(args);
    rm_cosmo_error_detail d;
    memset(&d, 0, sizeof d);
    int32_t code;
    double out64 = 0.0;
    int concentration = strcmp(nm, "halo_concentration") == 0;
    if (!concentration && strcmp(nm, "halo_multiplicity") != 0) error("unknown function: %s", nm);
    if (asLogical(single) == 1) {
        float out = 0.0f;
        code = concentration ? rm_cosmo_halo_concentration_f32(k, (float)a[0], (float)a[1], &out, &d)
                             : rm_cosmo_halo_multiplicity_f32(k, (float)a[0], (float)a[1], &out, &d);
        out64 = (double)out;
    } else {
        code = concentration ? rm_cosmo_halo_concentration(k, a[0], a[1], &out64, &d)
                             : rm_cosmo_halo_multiplicity(k, a[0], a[1], &out64, &d);
    }
    return result(code, &out64, 1, &d);
}

/* Named parameter sets. */
SEXP C_rm_set_count(void) { return ScalarInteger((int)rm_cosmo_set_count()); }

SEXP C_rm_set_key(SEXP index) {
    char buffer[128];
    rm_cosmo_error_detail d;
    memset(&d, 0, sizeof d);
    double zero = 0.0;
    int32_t code = rm_cosmo_set_key((size_t)asInteger(index), buffer, sizeof buffer);
    SEXP out = PROTECT(result(code, &zero, 1, &d));
    SET_VECTOR_ELT(out, 2, mkString(code == 0 ? buffer : ""));
    UNPROTECT(1);
    return out;
}

SEXP C_rm_set_values(SEXP key) {
    if (TYPEOF(key) != STRSXP || XLENGTH(key) != 1) error("key must be one string");
    rm_cosmo_set_values v;
    rm_cosmo_error_detail d;
    memset(&d, 0, sizeof d);
    memset(&v, 0, sizeof v);
    int32_t code = rm_cosmo_set_values_of(CHAR(STRING_ELT(key, 0)), &v, &d);
    const rm_cosmo_set_number *n[7] = {&v.h0, &v.om0, &v.ode0, &v.ob_h2, &v.oc_h2, &v.n_s, &v.sigma8};
    double x[25];
    for (int i = 0; i < 7; i++) { x[3 * i] = n[i]->value; x[3 * i + 1] = n[i]->err_plus; x[3 * i + 2] = n[i]->err_minus; }
    x[21] = v.t_cmb0; x[22] = v.n_eff; x[23] = v.sum_m_nu_ev; x[24] = v.ob0;
    return result(code, x, 25, &d);
}

SEXP C_rm_set_params(SEXP key, SEXP radiation) {
    if (TYPEOF(key) != STRSXP || XLENGTH(key) != 1) error("key must be one string");
    rm_cosmo_params c;
    rm_cosmo_error_detail d;
    memset(&d, 0, sizeof d);
    memset(&c, 0, sizeof c);
    int32_t code = rm_cosmo_set_params(CHAR(STRING_ELT(key, 0)), asLogical(radiation) == 1, &c, &d);
    double x[9] = {(double)c.kind, (double)c.dark_energy, c.h0, c.om0, c.ode0, c.t_cmb0, c.n_eff, c.w0, c.wa};
    return result(code, x, 9, &d);
}

static const R_CallMethodDef calls[] = {
    {"rm_call_key", (DL_FUNC)&C_rm_call_key, 4},
    {"rm_set_count", (DL_FUNC)&C_rm_set_count, 0},
    {"rm_set_key", (DL_FUNC)&C_rm_set_key, 1},
    {"rm_set_values", (DL_FUNC)&C_rm_set_values, 1},
    {"rm_set_params", (DL_FUNC)&C_rm_set_params, 2},
    {"rm_call", (DL_FUNC)&C_rm_call, 4},
    {"rm_call_np", (DL_FUNC)&C_rm_call_np, 3},
    {"rm_model", (DL_FUNC)&C_rm_model, 2},
    {"rm_propagate", (DL_FUNC)&C_rm_propagate, 6},
    {"rm_version", (DL_FUNC)&C_rm_version, 0},
    {"rm_kind_name", (DL_FUNC)&C_rm_kind_name, 1},
    {NULL, NULL, 0}};

void R_init_ricemathcosmo(DllInfo *dll) {
    R_registerRoutines(dll, NULL, calls, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
