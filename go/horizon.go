package cosmo

import "math"

// The particle horizon, the sound horizon and the shell volume, as src/transverse.rs and
// src/volume.rs.

// ParticleHorizon returns the comoving particle horizon at z, in Mpc.
// InvalidInputError names z. NoValueError means the integral has no finite value, a
// nonpositive expansion rate squared, or a non-finite result. NoConvergenceError means
// integration reached a limit.
func ParticleHorizon[T Float](c *Cosmology[T], z T) (T, error) {
	if err := checkNonNegative("z", z); err != nil {
		return 0, err
	}
	earlyW := T(-1)
	switch c.darkEnergy.Kind {
	case DarkEnergyLambda:
		earlyW = -1
	case DarkEnergyConstantW:
		earlyW = c.darkEnergy.W
	case DarkEnergyW0Wa:
		earlyW = c.darkEnergy.W0 + c.darkEnergy.Wa
	}
	if c.Or0() == 0 && c.om0 == 0 && (c.ode0 == 0 || 1-3*earlyW >= 2) {
		return 0, &NoValueError{Reason: "the particle horizon integral has no finite value"}
	}
	f := func(s T) T {
		p := c.scaledE2(T(s * s))
		if p > 0 {
			return 2 * s / sqrt(p)
		}
		return T(math.NaN())
	}
	// Dark energy only: the integrand is s^(3w) at 0, convergent but singular for
	// -1 < 3w < 0; a change of variable removes the singularity.
	beta := 3 * earlyW
	var integral T
	var err error
	if c.om0 == 0 && c.Or0() == 0 && c.Ok0() == 0 && c.ode0 != 0 && beta > -1 && beta < 0 {
		integral, err = integratePowerTail(f, 1/sqrt(1+z), beta)
	} else {
		integral, err = integrate(f, 0, 1/sqrt(1+z))
	}
	if err != nil {
		return 0, err
	}
	return value(c.hubbleDistanceMpc() * integral)
}

// SoundHorizon returns the comoving sound horizon at z for the baryon density ob0, in Mpc.
// InvalidInputError names ob0 (negative, non-finite or above om0) or z. NoValueError means
// the model has no photons, a nonpositive expansion rate squared, or a non-finite result.
// NoConvergenceError means integration reached a limit.
func SoundHorizon[T Float](c *Cosmology[T], ob0, z T) (T, error) {
	if err := checkNonNegative("ob0", ob0); err != nil {
		return 0, err
	}
	if ob0 > c.om0 {
		return 0, &InvalidInputError{Name: "ob0", Reason: "must not exceed om0"}
	}
	if err := checkNonNegative("z", z); err != nil {
		return 0, err
	}
	if c.ogamma0 == 0 {
		return 0, &NoValueError{Reason: "the sound horizon requires photons"}
	}
	r0 := 3 * ob0 / (4 * c.ogamma0)
	integral, err := integrate(func(s T) T {
		a := T(s * s)
		p := c.scaledE2(a)
		if p > 0 {
			return 2 * s / (sqrt(p) * sqrt(3*(1+T(r0*a))))
		}
		return T(math.NaN())
	}, 0, 1/sqrt(1+z))
	if err != nil {
		return 0, err
	}
	return value(c.hubbleDistanceMpc() * integral)
}
