# Methods: scale

Distance modulus and small-angle transverse lengths per arcminute or arcsecond, built on the distances of `docs/methods/distance.md` and `docs/methods/transverse.md`. One arcminute is `ARCMINUTE_RAD = pi / 10800` radians (exact geometry: `180 * 60 = 10800` arcminutes per `pi` radians), and `1 Mpc = 1000 kpc`.

## distance_modulus
Calculates: the distance modulus `mu(z) = m - M = 5 log10(D_L(z) / 10 pc) = 5 log10(D_L(z) / Mpc) + 25` in magnitudes.
Steps: compute `d = luminosity_distance(c, z)`; if `d > 0`, return `5 * d.log10() + 25` checked finite; otherwise return `NoValue`.
Range and errors: `z` finite and at least 0 (`InvalidInput` naming `z`); `NoValue` at `z = 0` (where `D_L = 0`), when `D_L` rounds to 0, or when `luminosity_distance` has no value; `NoConvergence` from integration.
Source: definition of astronomical magnitude (`m - M = 5 log10(D_L / 10 pc)`, with `1 Mpc / 10 pc = 10^5` giving `+ 25`).

## proper_kpc_per_arcmin
Calculates: the proper transverse length spanned by one arcminute at redshift `z`, in kpc/arcmin: `D_A(z) * 1000 * ARCMINUTE_RAD`.
Derivation: by the definition of angular diameter distance `D_A = l / theta` for small angle `theta` in radians, one arcminute (`theta = pi / 10800` rad) spans `D_A * (pi / 10800)` Mpc, which multiplied by `1000` kpc/Mpc gives the formula.
Steps: compute `kpc = 1000 * ARCMINUTE_RAD` in `T`; compute `angular_diameter_distance(c, z) * kpc` checked finite.
Range and errors: `z` finite and at least 0; `0` at `z = 0`; inherits `NoValue` and `NoConvergence` from `angular_diameter_distance`.

## proper_kpc_per_arcsec
Calculates: the proper transverse length spanned by one arcsecond at redshift `z`, in kpc/arcsec: `proper_kpc_per_arcmin(c, z) / 60`.
Derivation: one arcminute is exactly 60 arcseconds.
Steps: call `proper_kpc_per_arcmin(c, z)`, divide by `60`, and check finite.
Range and errors: same as `proper_kpc_per_arcmin`.

## comoving_kpc_per_arcmin
Calculates: the comoving transverse length spanned by one arcminute at redshift `z`, in kpc/arcmin: `D_M(z) * 1000 * ARCMINUTE_RAD`.
Derivation: from `D_M = (1 + z) D_A`, a proper length at redshift `z` corresponds to `(1 + z)` times that length in comoving coordinates, so one arcminute spans `D_M * 1000 * ARCMINUTE_RAD` comoving kpc.
Steps: check `z` (finite, at least 0); compute `kpc = 1000 * ARCMINUTE_RAD`; compute `c.hubble_distance_mpc() * transverse_ratio(c, z) * kpc` checked finite.
Range and errors: `z` finite and at least 0; `0` at `z = 0`; inherits `NoValue` and `NoConvergence` from `transverse_ratio`.
