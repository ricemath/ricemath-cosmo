package cosmo

import "math"

// HubbleTime returns t_H = HubbleTimeGyrKMSMpc/H0, in Gyr.
// It returns no error; extremely small positive H0 can give infinity.
func HubbleTime[T Float](c *Cosmology[T]) T {
	conversion := HubbleTimeGyrKMSMpc
	return T(conversion) / c.H0()
}

// LookbackTime returns t_H integral_0^ln(1+z) a^2/sqrt(P(a)) dx, in Gyr,
// where a=exp(-x) and P(a)=a^4 E(a)^2. InvalidInputError names z for a
// negative or non-finite redshift. NoValueError means a nonpositive P(a)
// or non-finite result. NoConvergenceError means integration reached a limit.
func LookbackTime[T Float](c *Cosmology[T], z T) (T, error) {
	if err := checkNonNegative("z", z); err != nil {
		return 0, err
	}
	integral, err := integrate(func(x T) T {
		a := exp(-x)
		p := c.scaledE2(a)
		if p > 0 {
			return a * a / sqrt(p)
		}
		return T(math.NaN())
	}, T(0), ln1p(z))
	if err != nil {
		return 0, err
	}
	return value(HubbleTime(c) * integral)
}

// Age returns t_H integral_0^(1/sqrt(1+z)) 2s^3/sqrt(P(s^2)) ds, in Gyr.
// InvalidInputError names z for a negative or non-finite redshift, checked
// before the age domain. NoValueError means no finite age, nonpositive P(a),
// or a non-finite result. NoConvergenceError means integration reached a limit.
func Age[T Float](c *Cosmology[T], z T) (T, error) {
	if err := checkNonNegative("z", z); err != nil {
		return 0, err
	}
	earlyW := T(-1)
	de := c.DarkEnergy()
	switch de.Kind {
	case DarkEnergyLambda:
	case DarkEnergyConstantW:
		earlyW = de.W
	case DarkEnergyW0Wa:
		earlyW = de.W0 + de.Wa
	}
	if c.Or0() == 0 && c.Om0() == 0 && c.Ok0() <= 0 && (c.Ode0() == 0 || earlyW <= -1) {
		return 0, &NoValueError{Reason: "the age integral has no finite value"}
	}
	f := func(s T) T {
		a := s * s
		p := c.scaledE2(a)
		if p > 0 {
			return 2 * s * a / sqrt(p)
		}
		return T(math.NaN())
	}
	// Dark energy only: the integrand is s^(2+3w) at 0, convergent but singular for
	// -1 < 2+3w < 0; a change of variable removes the singularity.
	beta := 2 + 3*earlyW
	var integral T
	var err error
	if c.Om0() == 0 && c.Or0() == 0 && c.Ok0() == 0 && c.Ode0() != 0 && beta > -1 && beta < 0 {
		integral, err = integratePowerTail(f, 1/sqrt(1+z), beta)
	} else {
		integral, err = integrate(f, T(0), 1/sqrt(1+z))
	}
	if err != nil {
		return 0, err
	}
	return value(HubbleTime(c) * integral)
}
