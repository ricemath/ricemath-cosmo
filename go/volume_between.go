package cosmo

import "math"

// shellCurvatureFactor is the transverse curvature factor for a shell already checked
// against the antipode.
func shellCurvatureFactor[T Float](u T) T {
	if u > 0 {
		t := sqrt(u)
		return sinh(t) / t
	}
	if u < 0 {
		t := sqrt(-u)
		return sin(t) / t
	}
	return 1
}

// ComovingVolumeBetween returns the whole-sky comoving volume between z1 and z2, in Mpc^3.
// InvalidInputError checks z1, then z2, then z2 >= z1 (naming z2). NoValueError means a
// nonpositive expansion rate squared, an antipode, or a non-finite result.
// NoConvergenceError means integration reached a limit.
func ComovingVolumeBetween[T Float](c *Cosmology[T], z1, z2 T) (T, error) {
	if err := checkNonNegative("z1", z1); err != nil {
		return 0, err
	}
	if err := checkNonNegative("z2", z2); err != nil {
		return 0, err
	}
	if z2 < z1 {
		return 0, &InvalidInputError{Name: "z2", Reason: "must be at least z1"}
	}
	dh := c.hubbleDistanceMpc()
	x1, err := chi(c, z1)
	if err != nil {
		return 0, err
	}
	dx, err := chiBetween(c, z1, z2)
	if err != nil {
		return 0, err
	}
	if c.ok0 < 0 && sqrt(-c.ok0)*(x1+dx) >= T(math.Pi) {
		return 0, &NoValueError{Reason: "the point is at or beyond the antipode of the closed model"}
	}
	shell, err := integrate(func(x T) T {
		r := x * shellCurvatureFactor(T(c.ok0*x*x))
		return T(r * r)
	}, x1, x1+dx)
	if err != nil {
		return 0, err
	}
	return value(4 * T(math.Pi) * dh * dh * dh * shell)
}
