/* C99 criteria test of the _propagate exports. Usage: propagate_criteria <uncertain_reference.tsv>.
 * Built as one unit with propagate.c (its main is renamed). For every row of the reference table it
 * checks exact inputs, a bad deviation at every position, and the correlated variance formula. */
int replay_main(int argc, char **argv);
#define main replay_main
#include "propagate.c"
#undef main

static int call(const row *r, const double *s, const double *corr, double *ov, double *os,
                int32_t *note, double *g, rm_cosmo_error_detail *d, int *n)
{
    size_t k;
    rm_cosmo_params p;
    const double *v = r->x;
    set_params(&p, r->flat, r->de, v);
    for (k = 0; k < sizeof MODELS / sizeof MODELS[0]; k++) {
        if (strcmp(MODELS[k].name, r->fn) == 0) {
            *n = N_IN;
            return MODELS[k].prop(&p, v, s, corr, ov, os, note, g, d);
        }
    }
    for (k = 0; k < sizeof PAIRS / sizeof PAIRS[0]; k++) {
        if (strcmp(PAIRS[k].name, r->fn) == 0) {
            *n = 2;
            return PAIRS[k].prop(v, s, corr, ov, os, note, g, d);
        }
    }
    *n = 0;
    return -1;
}

static void check_one(const row *r)
{
    double zero[N_IN] = { 0 };
    double s[N_IN];
    double corr[N_IN * N_IN];
    double g[N_IN];
    double ov = 111;
    double os = 222;
    int32_t note = 333;
    int n = 0;
    int i;
    int j;
    int b;
    static const double BAD[3] = { -1.0, INFINITY, NAN };
    rm_cosmo_error_detail d;

    /* Exact inputs: status 0, no variance, no note. */
    expect(call(r, zero, NULL, &ov, &os, &note, g, NULL, &n) == 0, "exact status", r->fn);
    expect(os == 0.0 && note == 0, "exact zero variance", r->fn);

    /* A bad deviation at any position: status 7, field std_dev, every buffer unchanged. */
    for (i = 0; i < n; i++) {
        for (b = 0; b < 3; b++) {
            double gg[N_IN];
            double ov2 = 111;
            double os2 = 222;
            int32_t note2 = 333;
            int st;
            memcpy(s, zero, sizeof s);
            s[i] = BAD[b];
            gg[0] = 444;
            memset(&d, 0, sizeof d);
            st = call(r, s, NULL, &ov2, &os2, &note2, gg, &d, &n);
            expect(st % 256 == RM_COSMO_BAD_STD_DEV, "bad std_dev status", r->fn);
            expect(ov2 == 111 && os2 == 222 && note2 == 333 && gg[0] == 444, "bad std_dev kept",
                   r->fn);
            expect(strcmp(d.field, "std_dev") == 0, "bad std_dev field", r->fn);
        }
    }

    /* Correlated variance equals the quadratic form of the gradient. */
    for (i = 0; i < n; i++) {
        s[i] = r->x[N_IN + i];
        for (j = 0; j < n; j++) {
            corr[i * n + j] = i == j ? 1.0 : 0.5;
        }
    }
    for (i = n; i < N_IN; i++) {
        s[i] = 0;
    }
    if (call(r, s, corr, &ov, &os, &note, g, NULL, &n) == 0) {
        double want = 0;
        for (i = 0; i < n; i++) {
            for (j = 0; j < n; j++) {
                want += g[i] * g[j] * s[i] * s[j] * corr[i * n + j];
            }
        }
        expect(fabs(os * os - want) <= 1e-9 * want + 1e-300, "correlated variance", r->fn);
    } else {
        expect(0, "correlated status", r->fn);
    }
}

int main(int argc, char **argv)
{
    static char line[8192];
    row r;
    int rows = 0;
    FILE *f;
    if (argc < 2) {
        return 2;
    }
    f = fopen(argv[1], "r");
    if (f == NULL) {
        return 2;
    }
    while (fgets(line, sizeof line, f) != NULL) {
        if (line[0] != '#' && parse_row(line, &r)) {
            check_one(&r);
            rows++;
        }
    }
    fclose(f);
    expect(rows == ROWS, "row count", argv[1]);
    printf("%d checks, %s\n", checks, failed ? "FAILED" : "ok");
    return failed;
}
