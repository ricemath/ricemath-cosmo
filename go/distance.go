package cosmo

import "math"

// comovingIntegrand evaluates a/sqrt(P(a)) in x=ln(1+z), a=exp(-x).
func comovingIntegrand[T Float](c *Cosmology[T], x T) T {
	a := exp(-x)
	p := c.scaledE2(a)
	if p > 0 {
		return a / sqrt(p)
	}
	return T(math.NaN())
}

// chi integrates dz/E(z) from zero to a checked redshift, using ln1p for small z.
func chi[T Float](c *Cosmology[T], z T) (T, error) {
	return integrate(func(x T) T { return comovingIntegrand(c, x) }, T(0), ln1p(z))
}

// curvatureFactor returns S(u); closed models stop at sqrt(-u) >= pi.
func curvatureFactor[T Float](u T) (T, error) {
	if u > 0 {
		t := sqrt(u)
		return sinh(t) / t, nil
	}
	if u < 0 {
		t := sqrt(-u)
		if t >= T(math.Pi) {
			return 0, &NoValueError{Reason: "the point is at or beyond the antipode of the closed model"}
		}
		return sin(t) / t, nil
	}
	return 1, nil
}

// transverseRatio returns D_M/D_H for a checked redshift.
func transverseRatio[T Float](c *Cosmology[T], z T) (T, error) {
	x, err := chi(c, z)
	if err != nil {
		return 0, err
	}
	s, err := curvatureFactor(c.Ok0() * x * x)
	if err != nil {
		return 0, err
	}
	return x * s, nil
}

// ComovingDistance returns D_C = D_H integral_0^z dz/E(z), in Mpc.
// InvalidInputError names z for a negative or non-finite redshift. NoValueError
// means a nonpositive expansion rate squared or a non-finite integrand or result.
// NoConvergenceError means the integration rule reached a limit.
func ComovingDistance[T Float](c *Cosmology[T], z T) (T, error) {
	if err := checkNonNegative("z", z); err != nil {
		return 0, err
	}
	x, err := chi(c, z)
	if err != nil {
		return 0, err
	}
	return value(c.hubbleDistanceMpc() * x)
}

// LuminosityDistance returns D_L = (1+z) D_M, in Mpc.
// InvalidInputError names z for a negative or non-finite redshift. NoValueError
// means a nonpositive expansion rate squared, a non-finite integrand or result,
// or a point at or beyond a closed model antipode. NoConvergenceError means
// the integration rule reached a limit.
func LuminosityDistance[T Float](c *Cosmology[T], z T) (T, error) {
	if err := checkNonNegative("z", z); err != nil {
		return 0, err
	}
	x, err := transverseRatio(c, z)
	if err != nil {
		return 0, err
	}
	return value(c.hubbleDistanceMpc() * x * (1 + z))
}

// AngularDiameterDistance returns D_A = D_M/(1+z), in Mpc.
// InvalidInputError names z for a negative or non-finite redshift. NoValueError
// means a nonpositive expansion rate squared, a non-finite integrand or result,
// or a point at or beyond a closed model antipode. NoConvergenceError means
// the integration rule reached a limit.
func AngularDiameterDistance[T Float](c *Cosmology[T], z T) (T, error) {
	if err := checkNonNegative("z", z); err != nil {
		return 0, err
	}
	x, err := transverseRatio(c, z)
	if err != nil {
		return 0, err
	}
	return value(c.hubbleDistanceMpc() * x / (1 + z))
}
