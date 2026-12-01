# Validation

Each public function has a page. The page says what the function computes, where the formula comes from, and how the tests show it is right.

The measured rows are copied from `docs/validation-report.json`. The gate regenerates that file and compares it. A fixture row passes when its error is at most `k` in units of `eps * scale`.

- [age](age.md)
- [angular_scale](angular_scale.md)
- [comoving_distance](comoving_distance.md)
- [comoving_volume](comoving_volume.md)
- [critical_density](critical_density.md)
- [dark_energy](dark_energy.md)
- [density_parameters](density_parameters.md)
- [distance_between](distance_between.md)
- [distance_modulus](distance_modulus.md)
- [e_function](e_function.md)
- [lookback_time](lookback_time.md)
- [luminosity_distance](luminosity_distance.md)
- [redshift_at_distance](redshift_at_distance.md)
- [redshift_at_time](redshift_at_time.md)
- [transverse_comoving_distance](transverse_comoving_distance.md)
