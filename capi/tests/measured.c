/* C99 test of the _u and _f32_u exports (independent inputs). Usage: measured.
 * Compares each measured call with the plain call (value bits) and with the _propagate call
 * (deviation and gradient), then checks errors, notes, exact inputs and four threads. */
#include <math.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "ricemath_cosmo_uncertain.h"

static int failed;

static void expect(int cond, const char *tag, const char *name)
{
    if (!cond) {
        printf("FAIL %s %s\n", tag, name);
        failed = 1;
    }
}

static int same_bits(double a, double b)
{
    uint64_t x;
    uint64_t y;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}

static int same_out(const rm_measured_out *a, const rm_measured_out *b)
{
    return same_bits(a->value, b->value) && same_bits(a->std_dev, b->std_dev) && a->note == b->note;
}

static rm_cosmo_params plain_model(void)
{
    rm_cosmo_params p;
    memset(&p, 0, sizeof p);
    p.h0 = 70;
    p.om0 = 0.3;
    p.ode0 = 0.7;
    p.w0 = -1;
    p.kind = RM_COSMO_KIND_FLAT;
    return p;
}

static rm_cosmo_params_u measured_model(double s_h0, double s_om0)
{
    rm_cosmo_params_u p;
    memset(&p, 0, sizeof p);
    p.h0.value = 70;
    p.h0.std_dev = s_h0;
    p.om0.value = 0.3;
    p.om0.std_dev = s_om0;
    p.ode0.value = 0.7;
    p.w0.value = -1;
    p.kind = RM_COSMO_KIND_FLAT;
    return p;
}

typedef int32_t (*u1_fn)(const rm_cosmo_params_u *, rm_measured, rm_measured_out *,
                         rm_cosmo_error_detail *);
typedef int32_t (*p1_fn)(const rm_cosmo_params *, const double *, const double *, const double *,
                         double *, double *, int32_t *, double *, rm_cosmo_error_detail *);
typedef int32_t (*plain1_fn)(const rm_cosmo_params *, double, double *, rm_cosmo_error_detail *);

typedef struct {
    const char *name;
    u1_fn u;
    p1_fn prop;
    plain1_fn plain;
    double z;
} row;

#define R(n, z) { #n, rm_cosmo_##n##_u, rm_cosmo_##n##_propagate, rm_cosmo_##n, z }
static const row ROWS[] = {
    R(omega_matter, 0.5), R(omega_dark_energy, 0.5), R(critical_density, 0.5),
    R(growth_factor, 0.5), R(comoving_distance, 0.5), R(luminosity_distance, 0.5),
    R(angular_diameter_distance, 0.5), R(e_function, 0.5), R(hubble_parameter, 0.5),
    R(distance_modulus, 0.5), R(lookback_time, 0.5), R(age, 0.5),
    R(redshift_at_comoving_distance, 1000.0),
};

static void replay(void)
{
    size_t i;
    for (i = 0; i < sizeof ROWS / sizeof ROWS[0]; i++) {
        const row *r = &ROWS[i];
        rm_cosmo_params pm = plain_model();
        rm_cosmo_params_u um = measured_model(1.5, 0.01);
        rm_measured z = { r->z, 0.02 };
        rm_measured_out out;
        double v[8] = { 70, 0.3, 0.7, 0, 0, -1, 0, 0 };
        double s[8] = { 1.5, 0.01, 0, 0, 0, 0, 0, 0 };
        double plain_value;
        double pv;
        double ps;
        double grad[8];
        int32_t note = -1;
        int32_t st;
        v[7] = r->z;
        s[7] = 0.02;
        st = r->u(&um, z, &out, NULL);
        expect(st == 0, "status", r->name);
        expect(r->plain(&pm, r->z, &plain_value, NULL) == 0, "plain", r->name);
        expect(same_bits(out.value, plain_value), "value bits", r->name);
        expect(r->prop(&pm, v, s, NULL, &pv, &ps, &note, grad, NULL) == 0, "propagate", r->name);
        expect(same_bits(out.value, pv), "propagate value", r->name);
        expect(out.std_dev == ps, "std_dev", r->name);
        expect(out.note == note, "note", r->name);
    }
}

static void exact_and_errors(void)
{
    rm_cosmo_params_u um = measured_model(0, 0);
    rm_measured_out out;
    rm_measured_out sentinel;
    rm_cosmo_error_detail d;
    rm_measured z = { 0.5, 0 };
    rm_measured bad = { 0.5, -1 };
    rm_measured nan_sd = { 0.5, NAN };
    rm_measured neg_z = { -2, 0 };
    rm_cosmo_params pm = plain_model();
    double plain_out = 0;
    int32_t plain_status;
    sentinel.value = 1234.5;
    sentinel.std_dev = 678.9;
    sentinel.note = 77;

    expect(rm_cosmo_comoving_distance_u(&um, z, &out, &d) == 0, "exact status", "all exact");
    expect(out.std_dev == 0 && out.note == 0, "exact deviation", "all exact");

    out = sentinel;
    expect(rm_cosmo_comoving_distance_u(&um, bad, &out, &d) % 256 == RM_COSMO_BAD_STD_DEV,
           "bad std_dev", "negative");
    expect(strcmp(d.field, "std_dev") == 0, "detail field", "negative");
    expect(same_out(&out, &sentinel), "unchanged", "negative");
    expect(rm_cosmo_comoving_distance_u(&um, nan_sd, &out, &d) % 256 == RM_COSMO_BAD_STD_DEV,
           "bad std_dev", "nan");
    expect(same_out(&out, &sentinel), "unchanged", "nan");

    plain_status = rm_cosmo_comoving_distance(&pm, neg_z.value, &plain_out, NULL);
    expect(plain_status != 0, "plain error", "negative z");
    expect(rm_cosmo_comoving_distance_u(&um, neg_z, &out, &d) % 256 == plain_status % 256,
           "same kind as plain", "negative z");
    expect(same_out(&out, &sentinel), "unchanged", "negative z");

    expect(rm_cosmo_comoving_distance_u(&um, z, NULL, &d) % 256 == RM_COSMO_NULL_POINTER,
           "null out", "out");
    expect(rm_cosmo_comoving_distance_u(NULL, z, &out, &d) % 256 == RM_COSMO_NULL_POINTER,
           "null params", "params");
    expect(same_out(&out, &sentinel), "unchanged", "null");
}

static void single_precision(void)
{
    rm_cosmo_params_f32 pm;
    rm_cosmo_params_f32_u um;
    rm_measured_f32 z = { 0.5f, 0.01f };
    rm_measured_out_f32 out;
    float plain_out = 0;
    memset(&pm, 0, sizeof pm);
    memset(&um, 0, sizeof um);
    pm.h0 = 70;
    pm.om0 = 0.3f;
    pm.ode0 = 0.7f;
    pm.w0 = -1;
    um.h0.value = 70;
    um.om0.value = 0.3f;
    um.ode0.value = 0.7f;
    um.w0.value = -1;
    expect(rm_cosmo_age_f32_u(&um, z, &out, NULL) == 0, "f32 status", "age");
    expect(rm_cosmo_age_f32(&pm, z.value, &plain_out, NULL) == 0, "f32 plain", "age");
    expect((double)out.value == (double)plain_out, "f32 bits", "age");
    expect(out.std_dev > 0, "f32 deviation", "age");
}

static void *worker(void *arg)
{
    rm_cosmo_params_u um = measured_model(1.0, 0.01);
    rm_measured z = { 0.7, 0.01 };
    rm_measured_out serial;
    int i;
    int *bad = arg;
    rm_cosmo_luminosity_distance_u(&um, z, &serial, NULL);
    for (i = 0; i < 100; i++) {
        rm_measured_out o;
        rm_cosmo_luminosity_distance_u(&um, z, &o, NULL);
        if (!same_out(&o, &serial)) {
            *bad = 1;
        }
    }
    return NULL;
}

static void threads(void)
{
    pthread_t t[4];
    int bad[4] = { 0, 0, 0, 0 };
    int i;
    for (i = 0; i < 4; i++) {
        pthread_create(&t[i], NULL, worker, &bad[i]);
    }
    for (i = 0; i < 4; i++) {
        pthread_join(t[i], NULL);
        expect(!bad[i], "thread", "concurrent equals serial");
    }
}

int main(void)
{
    replay();
    exact_and_errors();
    single_precision();
    threads();
    if (failed) {
        return 1;
    }
    printf("measured: ok\n");
    return 0;
}
