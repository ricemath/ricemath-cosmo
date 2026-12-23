/* C99 test of the _propagate exports. Usage: propagate <uncertain_reference.tsv>.
 * Replays the reference table, then checks links, limits, errors and four threads. */
#define _POSIX_C_SOURCE 200112L
#include <math.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>

#include "ricemath_cosmo_uncertain.h"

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

typedef struct { const char *name; prop_fn prop; plain_fn plain; } model_row;
typedef struct { const char *name; prop2_fn prop; plain2_fn plain; } pair_row;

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

static int close_to(double a, double ref, double scale)
{
    return fabs(a - ref) <= 1e-9 * fabs(ref) + 1e-12 * scale;
}

static void set_params(rm_cosmo_params *p, int flat, const char *de, const double *v)
{
    p->h0 = v[0]; p->om0 = v[1]; p->ode0 = v[2]; p->t_cmb0 = v[3];
    p->n_eff = v[4]; p->w0 = v[5]; p->wa = v[6];
    p->kind = flat ? RM_COSMO_KIND_FLAT : RM_COSMO_KIND_CURVED;
    p->dark_energy = strcmp(de, "lambda") == 0 ? RM_COSMO_DE_LAMBDA
                   : strcmp(de, "constant") == 0 ? RM_COSMO_DE_CONSTANT_W : RM_COSMO_DE_W0WA;
}

/* The next tab-separated field, or an empty text at the end of the line. */
static const char *field(void)
{
    const char *t = strtok(NULL, "\t\n");
    return t ? t : "";
}

static void replay(const char *path)
{
    static char line[8192];
    FILE *f = fopen(path, "r");
    int rows = 0;
    if (!f) { expect(0, "open", path); return; }
    while (fgets(line, sizeof line, f)) {
        double x[25];
        char de[32], fn[64];
        int flat, i, found = 0;
        char *tok;
        if (line[0] == '#') continue;
        tok = strtok(line, "\t\n");
        flat = tok ? atoi(tok) : 0;
        snprintf(de, sizeof de, "%s", field());
        snprintf(fn, sizeof fn, "%s", field());
        for (i = 0; i < 25; i++) x[i] = strtod(field(), NULL);
        {
            const double *v = x, *s = x + 8, *g = x + 16;
            double ov = -1, os = -1, og[8], gmax = 0, plain = -2;
            int32_t note = -1, st, pst;
            rm_cosmo_params p;
            size_t k;
            for (i = 0; i < 8; i++) if (fabs(g[i]) > gmax) gmax = fabs(g[i]);
            set_params(&p, flat, de, v);
            for (k = 0; k < sizeof MODELS / sizeof MODELS[0]; k++) {
                if (strcmp(MODELS[k].name, fn) != 0) continue;
                found = 1;
                st = MODELS[k].prop(&p, v, s, NULL, &ov, &os, &note, og, NULL);
                pst = MODELS[k].plain(&p, v[7], &plain, NULL);
                expect(st == 0 && pst == 0, "status", fn);
                expect(memcmp(&ov, &plain, sizeof ov) == 0, "nominal bits", fn);
            }
            for (k = 0; k < sizeof PAIRS / sizeof PAIRS[0]; k++) {
                if (strcmp(PAIRS[k].name, fn) != 0) continue;
                found = 1;
                st = PAIRS[k].prop(v, s, NULL, &ov, &os, &note, og, NULL);
                pst = PAIRS[k].plain(v[0], v[1], &plain, NULL);
                expect(st == 0 && pst == 0, "status", fn);
                expect(memcmp(&ov, &plain, sizeof ov) == 0, "nominal bits", fn);
            }
            expect(found, "known function", fn);
            if (!found) continue;
            expect(close_to(os, x[24], x[24]), "std_dev", fn);
            for (i = 0; i < 8; i++) {
                int used = found && (strncmp(fn, "recomb", 6) && strncmp(fn, "drag", 4) ? 1 : i < 2);
                if (used) expect(close_to(og[i], g[i], gmax), "gradient", fn);
            }
            rows++;
        }
    }
    fclose(f);
    expect(rows == 76, "row count", path);
}

static const double MODEL[8] = { 70, 0.3, 0.7, 0, 0, -1, 0, 1.0 };
static rm_cosmo_params flat_lambda(void)
{
    rm_cosmo_params p;
    set_params(&p, 1, "lambda", MODEL);
    return p;
}

static void links_and_exact(void)
{
    rm_cosmo_params p = flat_lambda();
    double s[8] = { 0.7, 0.003, 0.007, 0, 0, 0, 0, 0.001 }, c[64], g[8], ov, os, os0, sum = 0;
    int32_t note;
    int i, j;
    memset(c, 0, sizeof c);
    for (i = 0; i < 8; i++) c[i * 8 + i] = 1.0;
    c[1 * 8 + 7] = c[7 * 8 + 1] = 0.5;
    c[0 * 8 + 1] = c[1 * 8 + 0] = -0.25;
    expect(rm_cosmo_comoving_distance_propagate(&p, MODEL, s, c, &ov, &os, &note, g, NULL) == 0,
           "linked", "status");
    for (i = 0; i < 8; i++) for (j = 0; j < 8; j++) sum += g[i] * g[j] * s[i] * s[j] * c[i * 8 + j];
    expect(fabs(os * os - sum) <= 1e-9 * sum, "linked", "variance");
    /* NULL correlation is the identity; without out_grad the result is the same. */
    expect(rm_cosmo_comoving_distance_propagate(&p, MODEL, s, NULL, &ov, &os0, &note, NULL, NULL) == 0,
           "independent", "status");
    for (i = 0, sum = 0; i < 8; i++) sum += g[i] * g[i] * s[i] * s[i];
    expect(fabs(os0 * os0 - sum) <= 1e-9 * sum, "independent", "variance");
    /* All exact: zero deviation, full gradient still given (output-by-input order). */
    memset(s, 0, sizeof s);
    expect(rm_cosmo_comoving_distance_propagate(&p, MODEL, s, NULL, &ov, &os, &note, g, NULL) == 0,
           "exact", "status");
    expect(os == 0.0 && note == 0 && g[7] > 0.0 && g[1] != 0.0, "exact", "zero deviation, gradient");
}

static void limits(void)
{
    rm_cosmo_params p = flat_lambda();
    double v[8] = { 70, 0.3, 0.7, 0, 0, -1, 0, 0.01 }, s[8] = { 0, 0, 0, 0, 0, 0, 0, 0.02 };
    double ov, os, g[8];
    int32_t note = -1;
    expect(rm_cosmo_comoving_distance_propagate(&p, v, s, NULL, &ov, &os, &note, g, NULL) == 0,
           "near limit", "status");
    expect(note == RM_COSMO_NOTE_NEAR_LIMIT + 256 * 8, "near limit", "note names z");
    expect(strncmp(rm_cosmo_note_text(note), "near_limit", 10) == 0, "near limit", "text");
    v[7] = 1.0;
    expect(rm_cosmo_comoving_distance_propagate(&p, v, s, NULL, &ov, &os, &note, g, NULL) == 0 && note == 0,
           "inside range", "no note");
}

static void errors(void)
{
    rm_cosmo_params p = flat_lambda();
    double v[8], s[8] = { 0, 0, 0, 0, 0, 0, 0, 0.01 }, ov = 111, os = 222, g[8];
    int32_t note = 333, st, plain_st;
    rm_cosmo_error_detail d, pd;
    double plain_out = 0;
    int i;
    memcpy(v, MODEL, sizeof v);
    for (i = 0; i < 8; i++) g[i] = 444;
#define UNCHANGED() (ov == 111 && os == 222 && note == 333 && g[0] == 444 && g[7] == 444)
    st = rm_cosmo_comoving_distance_propagate(NULL, v, s, NULL, &ov, &os, &note, g, &d);
    expect(st % 256 == RM_COSMO_NULL_POINTER && UNCHANGED(), "null params", "status");
    st = rm_cosmo_comoving_distance_propagate(&p, NULL, s, NULL, &ov, &os, &note, g, &d);
    expect(st % 256 == RM_COSMO_NULL_POINTER && UNCHANGED(), "null value", "status");
    st = rm_cosmo_comoving_distance_propagate(&p, v, NULL, NULL, &ov, &os, &note, g, &d);
    expect(st % 256 == RM_COSMO_NULL_POINTER && UNCHANGED(), "null std_dev", "status");
    st = rm_cosmo_comoving_distance_propagate(&p, v, s, NULL, NULL, &os, &note, g, &d);
    expect(st % 256 == RM_COSMO_NULL_POINTER && os == 222, "null out_value", "status");
    st = rm_cosmo_comoving_distance_propagate(&p, v, s, NULL, &ov, &os, NULL, g, &d);
    expect(st % 256 == RM_COSMO_NULL_POINTER && ov == 111, "null out_note", "status");
    {
        double bad[3];
        bad[0] = -1.0; bad[1] = INFINITY; bad[2] = NAN;
        for (i = 0; i < 3; i++) {
            s[7] = bad[i];
            st = rm_cosmo_comoving_distance_propagate(&p, v, s, NULL, &ov, &os, &note, g, &d);
            expect(st % 256 == RM_COSMO_BAD_STD_DEV && UNCHANGED(), "bad std_dev", "status");
            expect(strcmp(d.field, "std_dev") == 0 && d.code == st, "bad std_dev", "detail field");
        }
    }
    s[7] = 0.01;
    v[7] = -1.0;
    st = rm_cosmo_comoving_distance_propagate(&p, v, s, NULL, &ov, &os, &note, g, &d);
    plain_st = rm_cosmo_comoving_distance(&p, -1.0, &plain_out, &pd);
    expect(st % 256 == plain_st % 256 && st % 256 == RM_COSMO_INVALID_INPUT && UNCHANGED(),
           "invalid nominal", "same kind as plain");
    expect(strcmp(d.field, pd.field) == 0 && strcmp(d.reason, pd.reason) == 0, "invalid nominal", "detail");
}

#define THREAD_CALLS 200
static void *worker(void *arg)
{
    int id = *(int *)arg, n, ok = 1;
    rm_cosmo_params p = flat_lambda();
    double v[8], s[8] = { 0.1, 0.001, 0, 0, 0, 0, 0, 0.001 }, ov0 = 0, os0 = 0, g0[8], g[8];
    int32_t n0 = 0;
    memcpy(v, MODEL, sizeof v);
    v[7] = 0.5 + 0.25 * id;
    rm_cosmo_luminosity_distance_propagate(&p, v, s, NULL, &ov0, &os0, &n0, g0, NULL);
    for (n = 0; n < THREAD_CALLS; n++) {
        double ov, os;
        int32_t note;
        int32_t st = rm_cosmo_luminosity_distance_propagate(&p, v, s, NULL, &ov, &os, &note, g, NULL);
        if (st != 0 || memcmp(&ov, &ov0, sizeof ov) || memcmp(&os, &os0, sizeof os) || note != n0
            || memcmp(g, g0, sizeof g) || rm_cosmo_note_text(note) == NULL)
            ok = 0;
    }
    return ok ? arg : NULL;
}

static void threads(void)
{
    pthread_t t[4];
    int ids[4], i;
    for (i = 0; i < 4; i++) { ids[i] = i; pthread_create(&t[i], NULL, worker, &ids[i]); }
    for (i = 0; i < 4; i++) {
        void *r = NULL;
        pthread_join(t[i], &r);
        expect(r != NULL, "four threads", "same results as serial");
    }
}

int main(int argc, char **argv)
{
    if (argc < 2) { printf("usage: propagate table.tsv\n"); return 2; }
    replay(argv[1]);
    links_and_exact();
    limits();
    errors();
    threads();
    printf("%d checks, %s\n", checks, failed ? "FAILED" : "ok");
    return failed;
}
