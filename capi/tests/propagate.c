/* C99 test of the _propagate exports. Usage: propagate <uncertain_reference.tsv>.
 * Replays the reference table, then checks links, limits, errors and four threads. */
#include "propagate_common.h"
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

static void check_row(const row *r)
{
    const double *g = r->x + 16;
    double ov = -1;
    double os = -1;
    double og[N_IN];
    double gmax = 0;
    int pair = strncmp(r->fn, "recomb", 6) == 0 || strncmp(r->fn, "drag", 4) == 0;
    int i;
    for (i = 0; i < N_IN; i++) {
        gmax = fmax(gmax, fabs(g[i]));
    }
    if (!run_row(r, &ov, &os, og)) {
        expect(0, "known function", r->fn);
        return;
    }
    expect(close_to(os, r->x[24], r->x[24]), "std_dev", r->fn);
    for (i = 0; i < (pair ? 2 : N_IN); i++) {
        expect(close_to(og[i], g[i], gmax), "gradient", r->fn);
    }
}

static void replay(const char *path)
{
    static char line[8192];
    row r;
    int rows = 0;
    FILE *f = fopen(path, "r");
    if (f == NULL) {
        expect(0, "open", path);
        return;
    }
    while (fgets(line, sizeof line, f) != NULL) {
        if (line[0] != '#' && parse_row(line, &r)) {
            check_row(&r);
            rows++;
        }
    }
    fclose(f);
    expect(rows == ROWS, "row count", path);
}

static const double MODEL[N_IN] = { 70, 0.3, 0.7, 0, 0, -1, 0, 1.0 };

static rm_cosmo_params flat_lambda(void)
{
    rm_cosmo_params p;
    set_params(&p, 1, "lambda", MODEL);
    return p;
}

static double quad_form(const double *g, const double *s, const double *c)
{
    double sum = 0;
    int i;
    int j;
    for (i = 0; i < N_IN; i++) {
        for (j = 0; j < N_IN; j++) {
            sum += g[i] * g[j] * s[i] * s[j] * (c ? c[i * N_IN + j] : (double)(i == j));
        }
    }
    return sum;
}

static void links_and_exact(void)
{
    rm_cosmo_params p = flat_lambda();
    double s[N_IN] = { 0.7, 0.003, 0.007, 0, 0, 0, 0, 0.001 };
    double c[N_IN * N_IN];
    double g[N_IN];
    double ov;
    double os;
    double os0;
    int32_t note;
    int i;
    memset(c, 0, sizeof c);
    for (i = 0; i < N_IN; i++) {
        c[i * N_IN + i] = 1.0;
    }
    c[1 * N_IN + 7] = 0.5;
    c[7 * N_IN + 1] = 0.5;
    c[0 * N_IN + 1] = -0.25;
    c[1 * N_IN + 0] = -0.25;
    expect(rm_cosmo_comoving_distance_propagate(&p, MODEL, s, c, &ov, &os, &note, g, NULL) == 0,
           "linked", "status");
    expect(fabs(os * os - quad_form(g, s, c)) <= 1e-9 * quad_form(g, s, c), "linked", "variance");
    /* NULL correlation is the identity; without out_grad the result is the same. */
    expect(rm_cosmo_comoving_distance_propagate(&p, MODEL, s, NULL, &ov, &os0, &note, NULL, NULL)
               == 0,
           "independent", "status");
    expect(fabs(os0 * os0 - quad_form(g, s, NULL)) <= 1e-9 * quad_form(g, s, NULL), "independent",
           "variance");
    /* All exact: zero deviation, and the full gradient is still given. */
    memset(s, 0, sizeof s);
    expect(rm_cosmo_comoving_distance_propagate(&p, MODEL, s, NULL, &ov, &os, &note, g, NULL) == 0,
           "exact", "status");
    expect(os == 0.0 && note == 0 && g[7] > 0.0 && g[1] != 0.0, "exact", "zero deviation, gradient");
}

static void limits(void)
{
    rm_cosmo_params p = flat_lambda();
    double v[N_IN] = { 70, 0.3, 0.7, 0, 0, -1, 0, 0.01 };
    const double s[N_IN] = { 0, 0, 0, 0, 0, 0, 0, 0.02 };
    double ov;
    double os;
    double g[N_IN];
    int32_t note = -1;
    expect(rm_cosmo_comoving_distance_propagate(&p, v, s, NULL, &ov, &os, &note, g, NULL) == 0,
           "near limit", "status");
    expect(note == RM_COSMO_NOTE_NEAR_LIMIT + 256 * 8, "near limit", "note names z");
    expect(strncmp(rm_cosmo_note_text(note), "near_limit", 10) == 0, "near limit", "text");
    v[7] = 1.0;
    expect(rm_cosmo_comoving_distance_propagate(&p, v, s, NULL, &ov, &os, &note, g, NULL) == 0
               && note == 0,
           "inside range", "no note");
}

#define SENTINELS_KEPT(ov, os, note, g) \
    ((ov) == 111 && (os) == 222 && (note) == 333 && (g)[0] == 444 && (g)[7] == 444)

static void null_pointers(void)
{
    rm_cosmo_params p = flat_lambda();
    double v[N_IN];
    const double s[N_IN] = { 0, 0, 0, 0, 0, 0, 0, 0.01 };
    double ov = 111;
    double os = 222;
    double g[N_IN];
    int32_t note = 333;
    int32_t st;
    int i;
    memcpy(v, MODEL, sizeof v);
    for (i = 0; i < N_IN; i++) {
        g[i] = 444;
    }
    st = rm_cosmo_comoving_distance_propagate(NULL, v, s, NULL, &ov, &os, &note, g, NULL);
    expect(st % 256 == RM_COSMO_NULL_POINTER && SENTINELS_KEPT(ov, os, note, g), "null params", "status");
    st = rm_cosmo_comoving_distance_propagate(&p, NULL, s, NULL, &ov, &os, &note, g, NULL);
    expect(st % 256 == RM_COSMO_NULL_POINTER && SENTINELS_KEPT(ov, os, note, g), "null value", "status");
    st = rm_cosmo_comoving_distance_propagate(&p, v, NULL, NULL, &ov, &os, &note, g, NULL);
    expect(st % 256 == RM_COSMO_NULL_POINTER && SENTINELS_KEPT(ov, os, note, g), "null std_dev",
           "status");
    st = rm_cosmo_comoving_distance_propagate(&p, v, s, NULL, NULL, &os, &note, g, NULL);
    expect(st % 256 == RM_COSMO_NULL_POINTER && os == 222, "null out_value", "status");
    st = rm_cosmo_comoving_distance_propagate(&p, v, s, NULL, &ov, &os, NULL, g, NULL);
    expect(st % 256 == RM_COSMO_NULL_POINTER && ov == 111, "null out_note", "status");
}

static void bad_values(void)
{
    rm_cosmo_params p = flat_lambda();
    double v[N_IN];
    double s[N_IN] = { 0, 0, 0, 0, 0, 0, 0, 0.01 };
    double bad[3];
    double ov = 111;
    double os = 222;
    double g[N_IN];
    double plain_out = 0;
    int32_t note = 333;
    int32_t st;
    int32_t plain_st;
    rm_cosmo_error_detail d;
    rm_cosmo_error_detail pd;
    int i;
    memcpy(v, MODEL, sizeof v);
    for (i = 0; i < N_IN; i++) {
        g[i] = 444;
    }
    bad[0] = -1.0;
    bad[1] = INFINITY;
    bad[2] = NAN;
    for (i = 0; i < 3; i++) {
        s[7] = bad[i];
        st = rm_cosmo_comoving_distance_propagate(&p, v, s, NULL, &ov, &os, &note, g, &d);
        expect(st % 256 == RM_COSMO_BAD_STD_DEV && SENTINELS_KEPT(ov, os, note, g), "bad std_dev",
               "status");
        expect(strcmp(d.field, "std_dev") == 0 && d.code == st, "bad std_dev", "detail field");
    }
    s[7] = 0.01;
    v[7] = -1.0;
    st = rm_cosmo_comoving_distance_propagate(&p, v, s, NULL, &ov, &os, &note, g, &d);
    plain_st = rm_cosmo_comoving_distance(&p, -1.0, &plain_out, &pd);
    expect(st % 256 == plain_st % 256 && st % 256 == RM_COSMO_INVALID_INPUT
               && SENTINELS_KEPT(ov, os, note, g),
           "invalid nominal", "same kind as plain");
    expect(strcmp(d.field, pd.field) == 0 && strcmp(d.reason, pd.reason) == 0, "invalid nominal",
           "detail");
}

static void *worker(void *arg)
{
    int id = *(int *)arg;
    int n;
    int ok = 1;
    rm_cosmo_params p = flat_lambda();
    double v[N_IN];
    const double s[N_IN] = { 0.1, 0.001, 0, 0, 0, 0, 0, 0.001 };
    double ov0 = 0;
    double os0 = 0;
    double g0[N_IN];
    double g[N_IN];
    int32_t n0 = 0;
    memcpy(v, MODEL, sizeof v);
    v[7] = 0.5 + 0.25 * id;
    (void)rm_cosmo_luminosity_distance_propagate(&p, v, s, NULL, &ov0, &os0, &n0, g0, NULL);
    for (n = 0; n < THREAD_CALLS; n++) {
        double ov = 0;
        double os = 0;
        int32_t note = 0;
        int32_t st = rm_cosmo_luminosity_distance_propagate(&p, v, s, NULL, &ov, &os, &note, g, NULL);
        int same = st == 0 && same_bits(ov, ov0) && same_bits(os, os0) && note == n0;
        int i;
        for (i = 0; i < N_IN; i++) {
            same = same && same_bits(g[i], g0[i]);
        }
        if (!same || rm_cosmo_note_text(note) == NULL) {
            ok = 0;
        }
    }
    return ok ? arg : NULL;
}

static void threads(void)
{
    pthread_t t[4];
    int ids[4];
    int i;
    for (i = 0; i < 4; i++) {
        ids[i] = i;
        pthread_create(&t[i], NULL, worker, &ids[i]);
    }
    for (i = 0; i < 4; i++) {
        void *r = NULL;
        pthread_join(t[i], &r);
        expect(r != NULL, "four threads", "same results as serial");
    }
}


int main(int argc, char **argv)
{
    if (argc < 2) {
        printf("usage: propagate table.tsv\n");
        return 2;
    }
    replay(argv[1]);
    links_and_exact();
    limits();
    null_pointers();
    bad_values();
    threads();
    printf("%d checks, %s\n", checks, failed ? "FAILED" : "ok");
    return failed;
}
