/* The example of docs/c-api.md. The gate compares its output with the document. */
#include <stdio.h>
#include <stdlib.h>

#include "ricemath_cosmo.h"

/* Ends the program when a call that must succeed does not. */
static void check(int32_t status)
{
    if (status != RM_COSMO_OK) {
        (void)fprintf(stderr, "%s\n", rm_cosmo_error_kind_name(status));
        exit(EXIT_FAILURE);
    }
}

int main(void)
{
    /* h0, om0, ode0 (not read when flat), t_cmb0, n_eff, w0, wa, kind, dark_energy */
    const rm_cosmo_params p = {70.0, 0.3, 0.0, 2.725, 3.046, 0.0, 0.0, RM_COSMO_KIND_FLAT, RM_COSMO_DE_LAMBDA};
    const rm_cosmo_params_f32 q = {70.0F, 0.3F, 0.0F, 2.725F, 3.046F, 0.0F, 0.0F, RM_COSMO_KIND_FLAT, RM_COSMO_DE_LAMBDA};
    rm_cosmo_model_values m;
    double dl = 0.0;
    double x = 0.0;
    float y = 0.0F;
    int32_t status;
    rm_cosmo_error_detail d;

    check(rm_cosmo_model(&p, &m, NULL));
    printf("model: ode0 %.15g, or0 %.15g, ok0 %.15g\n", m.ode0, m.or0, m.ok0);
    check(rm_cosmo_luminosity_distance(&p, 1.0, &dl, NULL));
    printf("luminosity distance at z 1: %.15g Mpc\n", dl);
    check(rm_cosmo_age(&p, 0.0, &x, NULL));
    printf("age at z 0: %.15g Gyr\n", x);
    check(rm_cosmo_distance_modulus(&p, 0.1, &x, NULL));
    printf("distance modulus at z 0.1: %.15g mag\n", x);
    check(rm_cosmo_redshift_at_luminosity_distance(&p, dl, &x, NULL));
    printf("redshift at that luminosity distance: %.15g\n", x);
    check(rm_cosmo_luminosity_distance_f32(&q, 1.0F, &y, NULL));
    printf("f32 luminosity distance at z 1: %.6g Mpc\n", (double)y);

    /* The distance modulus has no value at z 0: x is not written. */
    status = rm_cosmo_distance_modulus(&p, 0.0, &x, &d);
    printf("distance modulus at z 0: status %d (%s)", (int)rm_cosmo_error_kind(status), rm_cosmo_error_kind_name(status));
    if ((status >> 8) != 0) {
        printf(" argument %d", (int)((status >> 8) - 1));
    }
    printf(": %s\n", d.reason);
    return 0;
}
