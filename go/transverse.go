package cosmo

// HubbleDistance returns D_H = c/H0, in Mpc, for a checked cosmology.
// It returns no error; extremely small positive H0 can give infinity.
func HubbleDistance[T Float](c *Cosmology[T]) T { return c.hubbleDistanceMpc() }

// TransverseComovingDistance returns D_M = D_H chi S(Ok0 chi^2), in Mpc,
// where chi = integral_0^z dz/E(z). InvalidInputError names z for a negative
// or non-finite redshift. NoValueError means a nonpositive expansion rate
// squared, a non-finite integrand or result, or a closed model antipode.
// NoConvergenceError means the integration rule reached a limit.
func TransverseComovingDistance[T Float](c *Cosmology[T], z T) (T, error) {
	if err := checkNonNegative("z", z); err != nil {
		return 0, err
	}
	x, err := transverseRatio(c, z)
	if err != nil {
		return 0, err
	}
	return value(c.hubbleDistanceMpc() * x)
}

// chiBetween checks z1, z2 and their ordering, then integrates directly.
func chiBetween[T Float](c *Cosmology[T], z1, z2 T) (T, error) {
	if err := checkNonNegative("z1", z1); err != nil {
		return 0, err
	}
	if err := checkNonNegative("z2", z2); err != nil {
		return 0, err
	}
	if z2 < z1 {
		return 0, &InvalidInputError{Name: "z2", Reason: "must be at least z1"}
	}
	return integrate(func(x T) T { return comovingIntegrand(c, x) }, ln1p(z1), ln1p(z2))
}

// ComovingDistanceBetween returns D_C12 = D_H integral_z1^z2 dz/E(z), in Mpc.
// InvalidInputError checks finite, nonnegative z1 first, then z2, then z2 >= z1
// (naming z2). Equal redshifts give zero. NoValueError means a nonpositive
// expansion rate squared or a non-finite integrand or result.
// NoConvergenceError means the integration rule reached a limit.
func ComovingDistanceBetween[T Float](c *Cosmology[T], z1, z2 T) (T, error) {
	x, err := chiBetween(c, z1, z2)
	if err != nil {
		return 0, err
	}
	return value(c.hubbleDistanceMpc() * x)
}

// AngularDiameterDistanceBetween returns D_A12 = D_H chi12 S(Ok0 chi12^2)/(1+z2),
// in Mpc, where chi12 = integral_z1^z2 dz/E(z). InvalidInputError checks finite,
// nonnegative z1 first, then z2, then z2 >= z1 (naming z2). Equal redshifts give
// zero. NoValueError means a nonpositive expansion rate squared, a non-finite
// integrand or result, or a closed model antipode. NoConvergenceError means
// the integration rule reached a limit.
func AngularDiameterDistanceBetween[T Float](c *Cosmology[T], z1, z2 T) (T, error) {
	x, err := chiBetween(c, z1, z2)
	if err != nil {
		return 0, err
	}
	s, err := curvatureFactor(c.Ok0() * x * x)
	if err != nil {
		return 0, err
	}
	return value(c.hubbleDistanceMpc() * x * s / (1 + z2))
}
