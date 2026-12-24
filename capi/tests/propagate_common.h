/* C99 test of the _propagate exports. Usage: propagate <uncertain_reference.tsv>.
 * Replays the reference table, then checks links, limits, errors and four threads. */
#include <math.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "ricemath_cosmo_uncertain.h"

#define ROWS 76
#define N_IN 8
#define THREAD_CALLS 200

static int failed;
static int checks;

static void expect(int cond, const char *tag, const char *name)
{
    checks++;
    if (!cond) {
        printf("FAIL %s %s\n", tag, name);
        failed = 1;
    }
}

typedef int32_t (*prop_fn)(const rm_cosmo_params *, const double *, const double *, const double *,
                           double *, double *, int32_t *, double *, rm_cosmo_error_detail *);
typedef int32_t (*prop2_fn)(const double *, const double *, const double *, double *, double *,
                            int32_t *, double *, rm_cosmo_error_detail *);
typedef int32_t (*plain_fn)(const rm_cosmo_params *, double, double *, rm_cosmo_error_detail *);
typedef int32_t (*plain2_fn)(double, double, double *, rm_cosmo_error_detail *);

typedef struct {
    const char *name;
    prop_fn prop;
    plain_fn plain;
} model_row;
typedef struct {
    const char *name;
    prop2_fn prop;
    plain2_fn plain;
} pair_row;

#define M(n) { #n, rm_cosmo_##n##_propagate, rm_cosmo_##n }
static const model_row MODELS[] = {
    M(omega_matter), M(omega_dark_energy), M(omega_photon), M(omega_neutrino), M(omega_curvature),
    M(critical_density), M(dark_energy_density_scale), M(dark_energy_w), M(growth_factor),
    M(growth_rate), M(comoving_distance), M(luminosity_distance), M(angular_diameter_distance),
    M(e_function), M(inv_e_function), M(hubble_parameter), M(distance_modulus),
    M(proper_kpc_per_arcmin), M(comoving_kpc_per_arcmin), M(lookback_time), M(age),
    M(redshift_at_comoving_distance), M(redshift_at_luminosity_distance),
    M(redshift_at_distance_modulus), M(redshift_at_lookback_time), M(redshift_at_age),
};
static const pair_row PAIRS[] = {
    { "recombination_redshift_hs96", rm_cosmo_recombination_redshift_hs96_propagate,
      rm_cosmo_recombination_redshift_hs96 },
    { "drag_redshift_eh98", rm_cosmo_drag_redshift_eh98_propagate, rm_cosmo_drag_redshift_eh98 },
};

/* Same bits, for values that are not NaN (NaN would also match itself here). */
static int same_bits(double a, double b)
{
    uint64_t x = 0;
    uint64_t y = 0;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}

static int close_to(double a, double ref, double scale)
{
    return fabs(a - ref) <= 1e-9 * fabs(ref) + 1e-12 * scale;
}

static int de_code(const char *de)
{
    if (strcmp(de, "lambda") == 0) {
        return RM_COSMO_DE_LAMBDA;
    }
    if (strcmp(de, "constant") == 0) {
        return RM_COSMO_DE_CONSTANT_W;
    }
    return RM_COSMO_DE_W0WA;
}

static void set_params(rm_cosmo_params *p, int flat, const char *de, const double *v)
{
    p->h0 = v[0];
    p->om0 = v[1];
    p->ode0 = v[2];
    p->t_cmb0 = v[3];
    p->n_eff = v[4];
    p->w0 = v[5];
    p->wa = v[6];
    p->kind = flat ? RM_COSMO_KIND_FLAT : RM_COSMO_KIND_CURVED;
    p->dark_energy = de_code(de);
}

/* The next tab-separated field, or an empty text at the end of the line. */
static const char *field(void)
{
    const char *t = strtok(NULL, "\t\n");
    return t ? t : "";
}

typedef struct {
    int flat;
    char de[32];
    char fn[64];
    double x[25]; /* values, std_dev, gradient, output std_dev */
} row;

static int parse_row(char *line, row *r)
{
    const char *tok = strtok(line, "\t\n");
    int i;
    if (tok == NULL) {
        return 0;
    }
    r->flat = (int)strtol(tok, NULL, 10);
    snprintf(r->de, sizeof r->de, "%s", field());
    snprintf(r->fn, sizeof r->fn, "%s", field());
    for (i = 0; i < 25; i++) {
        r->x[i] = strtod(field(), NULL);
    }
    return 1;
}

/* Calls the function of the row; false when no function has that name. */
static int run_row(const row *r, double *ov, double *os, double *og)
{
    const double *v = r->x;
    const double *s = r->x + N_IN;
    int32_t note = -1;
    int32_t st;
    int32_t pst;
    double plain = -2;
    size_t k;
    rm_cosmo_params p;
    set_params(&p, r->flat, r->de, v);
    for (k = 0; k < sizeof MODELS / sizeof MODELS[0]; k++) {
        if (strcmp(MODELS[k].name, r->fn) == 0) {
            st = MODELS[k].prop(&p, v, s, NULL, ov, os, &note, og, NULL);
            pst = MODELS[k].plain(&p, v[7], &plain, NULL);
            expect(st == 0 && pst == 0, "status", r->fn);
            expect(same_bits(*ov, plain), "nominal bits", r->fn);
            return 1;
        }
    }
    for (k = 0; k < sizeof PAIRS / sizeof PAIRS[0]; k++) {
        if (strcmp(PAIRS[k].name, r->fn) == 0) {
            st = PAIRS[k].prop(v, s, NULL, ov, os, &note, og, NULL);
            pst = PAIRS[k].plain(v[0], v[1], &plain, NULL);
            expect(st == 0 && pst == 0, "status", r->fn);
            expect(same_bits(*ov, plain), "nominal bits", r->fn);
            return 1;
        }
    }
    return 0;
}

