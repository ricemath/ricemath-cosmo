package cosmo

// scaled returns (1+z, P(a)) with a=1/(1+z), after checking z and P(a)>0.
func scaled[T Float](c *Cosmology[T], z T) (T, T, error) {
	if err := checkNonNegative("z", z); err != nil {
		return 0, 0, err
	}
	y := 1 + z
	p := c.scaledE2(1 / y)
	if !(p > 0) {
		return 0, 0, &NoValueError{Reason: "E(z)^2 is not greater than 0 at this redshift"}
	}
	return y, p, nil
}

// value checks that a computed result is finite in its type. Underflow is allowed.
func value[T Float](v T) (T, error) {
	if !isFinite(v) {
		return 0, &NoValueError{Reason: "the result is not a finite value of the type"}
	}
	return v, nil
}

// EFunction returns dimensionless E(z)=H(z)/H0=(1+z)^2 sqrt(P(1/(1+z))).
// P(a)=Or0+Om0*a+Ok0*a^2+Ode0*a^4*rho_de(z)/rho_de(0).
// InvalidInputError names z if it is negative or non-finite; NoValueError means
// P is not positive or the result is not finite in T.
func EFunction[T Float](c *Cosmology[T], z T) (T, error) {
	y, p, err := scaled(c, z)
	if err != nil {
		return 0, err
	}
	return value(T(y*y) * sqrt(p))
}

// InvEFunction returns the dimensionless reciprocal 1/E(z).
// InvalidInputError names z if it is negative or non-finite; NoValueError means
// P is not positive or the reciprocal is not finite. Underflow returns zero.
func InvEFunction[T Float](c *Cosmology[T], z T) (T, error) {
	y, p, err := scaled(c, z)
	if err != nil {
		return 0, err
	}
	return value(1 / (T(y*y) * sqrt(p)))
}

// HubbleParameter returns H(z)=H0*E(z), in km/s/Mpc.
// InvalidInputError names z if it is negative or non-finite; NoValueError means
// P is not positive or H(z) is not finite in T.
func HubbleParameter[T Float](c *Cosmology[T], z T) (T, error) {
	y, p, err := scaled(c, z)
	if err != nil {
		return 0, err
	}
	return value(c.H0() * (T(y*y) * sqrt(p)))
}
