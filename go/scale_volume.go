package cosmo

import "math"

// DistanceModulus returns 5 log10(D_L/Mpc) + 25, in mag.
// InvalidInputError names z for a negative or non-finite redshift.
// NoValueError means D_L is not positive (including z=0), a nonpositive
// expansion rate squared, an antipode, or a non-finite result.
// NoConvergenceError means integration reached a limit.
func DistanceModulus[T Float](c *Cosmology[T], z T) (T, error) {
	d, err := LuminosityDistance(c, z)
	if err != nil {
		return 0, err
	}
	if d > 0 {
		return value(T(5*log10(d)) + 25)
	}
	return 0, &NoValueError{Reason: "the luminosity distance is not greater than 0"}
}

// ProperKpcPerArcmin returns D_A * (1000 * ArcminuteRad), in kpc per arcmin.
// InvalidInputError names z for a negative or non-finite redshift.
// NoValueError means a nonpositive expansion rate squared, an antipode,
// or a non-finite result. NoConvergenceError means integration reached a limit.
func ProperKpcPerArcmin[T Float](c *Cosmology[T], z T) (T, error) {
	kpc := T(1000) * fromF64[T](ArcminuteRad)
	d, err := AngularDiameterDistance(c, z)
	if err != nil {
		return 0, err
	}
	return value(d * kpc)
}

// ComovingKpcPerArcmin returns D_M * (1000 * ArcminuteRad), in kpc per arcmin.
// InvalidInputError names z for a negative or non-finite redshift.
// NoValueError means a nonpositive expansion rate squared, an antipode,
// or a non-finite result. NoConvergenceError means integration reached a limit.
func ComovingKpcPerArcmin[T Float](c *Cosmology[T], z T) (T, error) {
	if err := checkNonNegative("z", z); err != nil {
		return 0, err
	}
	kpc := T(1000) * fromF64[T](ArcminuteRad)
	x, err := transverseRatio(c, z)
	if err != nil {
		return 0, err
	}
	return value(c.hubbleDistanceMpc() * x * kpc)
}

// volumeFactor evaluates g(v)=6(S(v)-1)/v, using its series near v=0.
func volumeFactor[T Float](v T) (T, error) {
	if abs(v) <= 4 {
		sum, term := T(1), T(1)
		for n := 0; n < 40; n++ {
			denominator := T((2*n + 4) * (2*n + 5))
			term = term * v / denominator
			sum += term
			if abs(term) <= T(0.25)*epsilon[T]()*abs(sum) {
				break
			}
		}
		return sum, nil
	}
	if v > 4 {
		t := sqrt(v)
		return 6 * (sinh(t)/t - 1) / v, nil
	}
	t := sqrt(-v)
	if t >= 2*T(math.Pi) {
		return 0, &NoValueError{Reason: "the point is at or beyond the antipode of the closed model"}
	}
	return 6 * (sin(t)/t - 1) / v, nil
}

// ComovingVolume returns (4*pi/3) D_C^3 g(4*Ok0*chi^2), in Mpc^3 (whole sky).
// InvalidInputError names z for a negative or non-finite redshift.
// NoValueError means a nonpositive expansion rate squared, an antipode,
// or a non-finite result. NoConvergenceError means integration reached a limit.
func ComovingVolume[T Float](c *Cosmology[T], z T) (T, error) {
	if err := checkNonNegative("z", z); err != nil {
		return 0, err
	}
	x, err := chi(c, z)
	if err != nil {
		return 0, err
	}
	g, err := volumeFactor(4 * c.Ok0() * x * x)
	if err != nil {
		return 0, err
	}
	d := c.hubbleDistanceMpc() * x
	return value(4 * T(math.Pi) / 3 * d * d * d * g)
}

// DifferentialComovingVolume returns D_H D_M^2/E(z), in Mpc^3 per unit
// redshift and steradian. InvalidInputError names z for a negative or
// non-finite redshift. NoValueError means a nonpositive expansion rate squared,
// an antipode, or a non-finite result. NoConvergenceError means integration
// reached a limit.
func DifferentialComovingVolume[T Float](c *Cosmology[T], z T) (T, error) {
	if err := checkNonNegative("z", z); err != nil {
		return 0, err
	}
	y := 1 + z
	p := c.scaledE2(1 / y)
	if p <= 0 || math.IsNaN(float64(p)) {
		return 0, &NoValueError{Reason: "E(z)^2 is not greater than 0"}
	}
	ratio, err := transverseRatio(c, z)
	if err != nil {
		return 0, err
	}
	m := c.hubbleDistanceMpc() * ratio
	return value(c.hubbleDistanceMpc() * m * m * (1 / (y * y * sqrt(p))))
}
