/* The measured example of docs/c-api.md: the plain call and the call with an uncertainty. */
#include <stdio.h>
#include <stdlib.h>

#include "ricemath_cosmo_uncertain.h"

int main(void)
{
    /* Plain model: h0, om0, ode0, t_cmb0, n_eff, w0, wa, kind, dark_energy. */
    const rm_cosmo_params p = {70.0, 0.3, 0.0, 2.725, 3.046, 0.0, 0.0, RM_COSMO_KIND_FLAT, RM_COSMO_DE_LAMBDA};
    /* The same model; each real field is {value, std_dev}. h0 has a deviation of 2 km/s/Mpc. */
    const rm_cosmo_params_u u = {{70.0, 2.0}, {0.3, 0.0}, {0.0, 0.0}, {2.725, 0.0}, {3.046, 0.0},
                                 {0.0, 0.0}, {0.0, 0.0}, RM_COSMO_KIND_FLAT, RM_COSMO_DE_LAMBDA};
    const rm_measured z = {1.0, 0.01};
    double plain = 0.0;
    rm_measured_out m;
    rm_cosmo_error_detail d;
    int32_t status;

    status = rm_cosmo_luminosity_distance(&p, 1.0, &plain, NULL);
    if (status != RM_COSMO_OK) {
        return EXIT_FAILURE;
    }
    status = rm_cosmo_luminosity_distance_u(&u, z, &m, &d);
    if (status != RM_COSMO_OK) {
        (void)fprintf(stderr, "%s\n", d.reason);
        return EXIT_FAILURE;
    }
    printf("plain: %.6g Mpc\n", plain);
    printf("measured: %.6g +- %.3g Mpc\n", m.value, m.std_dev);
    /* Status 0 does not say that the result is free of notes: check note. */
    if (m.note != 0) {
        printf("note: %s\n", rm_cosmo_note_text(m.note));
    }
    return 0;
}
