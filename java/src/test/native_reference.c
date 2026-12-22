/* Reference values for header functions not in the oracle tables. */
#include "ricemath_cosmo.h"
#include <stdio.h>

#define CHECK(NAME, ARGS) do { \
    double out; \
    rm_cosmo_error_detail detail; \
    int32_t code = rm_cosmo_##NAME ARGS; \
    if (code != 0) return 1; \
    printf(#NAME "\tf64\t%a\n", out); \
} while (0)
#define CHECK_F32(NAME, ARGS) do { \
    float out; \
    rm_cosmo_error_detail detail; \
    int32_t code = rm_cosmo_##NAME##_f32 ARGS; \
    if (code != 0) return 1; \
    printf(#NAME "\tf32\t%a\n", (double)out); \
} while (0)

int main(void) {
    rm_cosmo_params p = {70, 0.3, 0, 0, 0, -1, 0, 0, 0};
    rm_cosmo_params_f32 f = {70, 0.3f, 0, 0, 0, -1, 0, 0, 0};
    CHECK(growth_factor, (&p, 1, &out, &detail));
    CHECK_F32(growth_factor, (&f, 1, &out, &detail));
    CHECK(growth_rate, (&p, 1, &out, &detail));
    CHECK_F32(growth_rate, (&f, 1, &out, &detail));
    CHECK(comoving_volume_between, (&p, 0.5, 2, &out, &detail));
    CHECK_F32(comoving_volume_between, (&f, 0.5f, 2, &out, &detail));
    p.h0 = 67.5; p.om0 = 0.31; p.t_cmb0 = 2.725; p.n_eff = 3.046;
    f.h0 = 67.5f; f.om0 = 0.31f; f.t_cmb0 = 2.725f; f.n_eff = 3.046f;
    CHECK(particle_horizon, (&p, 1100, &out, &detail));
    CHECK_F32(particle_horizon, (&f, 1100, &out, &detail));
    CHECK(sound_horizon, (&p, 0.05, 1100, &out, &detail));
    CHECK_F32(sound_horizon, (&f, 0.05f, 1100, &out, &detail));
    return 0;
}
