package cosmo

import "math"

// The linear growth factor and growth rate, as src/density.rs. Both need a Lambda model with
// no radiation and positive matter.

func growthIntegral[T Float](c *Cosmology[T], a T) (T, error) {
	f := func(s T) T {
		s2 := T(s * s)
		p := c.scaledE2(s2)
		if p > 0 {
			return T(2*s2*s2*s2*s) / T(p*sqrt(p))
		}
		return T(math.NaN())
	}
	return integrate(f, 0, sqrt(a))
}

func growthInput[T Float](c *Cosmology[T], z T) (a, p T, err error) {
	if c.darkEnergy.Kind != DarkEnergyLambda || c.Or0() != 0 || c.om0 <= 0 {
		return 0, 0, &InvalidInputError{Name: "c", Reason: "growth requires Lambda, no radiation and positive matter"}
	}
	y, p, err := scaled(c, z)
	if err != nil {
		return 0, 0, err
	}
	return 1 / y, p, nil
}

// GrowthFactor returns the linear growth factor D(z), normalised to 1 at z=0 (Lambda, no
// radiation). InvalidInputError names c or z; NoValueError means a nonpositive P or a
// non-finite result; NoConvergenceError means integration reached a limit.
func GrowthFactor[T Float](c *Cosmology[T], z T) (T, error) {
	a, p, err := growthInput(c, z)
	if err != nil {
		return 0, err
	}
	i0, err := growthIntegral(c, 1)
	if err != nil {
		return 0, err
	}
	if z == 0 {
		return value(T(1))
	}
	ia, err := growthIntegral(c, a)
	if err != nil {
		return 0, err
	}
	return value((sqrt(p) * ia / T(a*a)) / (sqrt(c.scaledE2(1)) * i0))
}

// GrowthRate returns f = dlnD/dlna (Lambda, no radiation). Errors are those of GrowthFactor.
func GrowthRate[T Float](c *Cosmology[T], z T) (T, error) {
	a, p, err := growthInput(c, z)
	if err != nil {
		return 0, err
	}
	i, err := growthIntegral(c, a)
	if err != nil {
		return 0, err
	}
	a2 := T(a * a)
	dp := T(c.om0+T(2*c.ok0*a)) + T(4*c.ode0*a2*a)
	return value(T(T(a*dp)/T(2*p)) - 2 + T(T(a2*a2)/T(p*sqrt(p)*i)))
}
