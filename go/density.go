package cosmo

// The density parameters, the critical density and the dark energy evolution, as
// src/density.rs. With y = 1+z and a = 1/y, P(a) = a^4 E(z)^2.

// OmegaMatter returns Om(z) = om0*a/P(a). InvalidInputError names z; NoValueError means
// P is not positive or the result is not finite.
func OmegaMatter[T Float](c *Cosmology[T], z T) (T, error) {
	y, p, err := scaled(c, z)
	if err != nil {
		return 0, err
	}
	a := 1 / y
	return value(T(c.om0*a) / p)
}

// OmegaDarkEnergy returns Ode(z) = ode0*d(a)/P(a), or 0 when ode0 is 0.
func OmegaDarkEnergy[T Float](c *Cosmology[T], z T) (T, error) {
	y, p, err := scaled(c, z)
	if err != nil {
		return 0, err
	}
	if c.ode0 == 0 {
		return value(T(0))
	}
	return value(T(c.ode0*c.darkEnergyTerm(1/y)) / p)
}

// OmegaPhoton returns Ogamma(z) = ogamma0/P(a).
func OmegaPhoton[T Float](c *Cosmology[T], z T) (T, error) {
	_, p, err := scaled(c, z)
	if err != nil {
		return 0, err
	}
	return value(c.ogamma0 / p)
}

// OmegaNeutrino returns Onu(z) = onu0/P(a) (massless neutrinos).
func OmegaNeutrino[T Float](c *Cosmology[T], z T) (T, error) {
	_, p, err := scaled(c, z)
	if err != nil {
		return 0, err
	}
	return value(c.onu0 / p)
}

// OmegaCurvature returns Ok(z) = ok0*a*a/P(a).
func OmegaCurvature[T Float](c *Cosmology[T], z T) (T, error) {
	y, p, err := scaled(c, z)
	if err != nil {
		return 0, err
	}
	a := 1 / y
	return value(T(T(c.ok0*a)*a) / p)
}

// CriticalDensity returns the critical density in kg/m^3 at z: (K*h0*E)*(h0*E).
func CriticalDensity[T Float](c *Cosmology[T], z T) (T, error) {
	y, p, err := scaled(c, z)
	if err != nil {
		return 0, err
	}
	e := T(y*y) * sqrt(p)
	h := T(c.h0 * e)
	return value(T(T(CriticalDensityKGM3PerH2)*c.h0*e) * h)
}

// DarkEnergyDensityScale returns the dark energy density at z divided by its value today.
// It does not use P, so it is defined where E(z)^2 is not positive.
func DarkEnergyDensityScale[T Float](c *Cosmology[T], z T) (T, error) {
	if err := checkNonNegative("z", z); err != nil {
		return 0, err
	}
	y := 1 + z
	de := c.darkEnergy
	switch de.Kind {
	case DarkEnergyLambda:
		return value(T(1))
	case DarkEnergyConstantW:
		return value(powf(y, T(3*(1+de.W))))
	case DarkEnergyW0Wa:
		first := powf(y, T(3*(1+de.W0+de.Wa)))
		return value(T(first * exp(T(T(-3*de.Wa)*T(z/y)))))
	default:
		panic("invalid dark energy kind")
	}
}

// DarkEnergyW returns the equation of state w(z) of the dark energy.
func DarkEnergyW[T Float](c *Cosmology[T], z T) (T, error) {
	if err := checkNonNegative("z", z); err != nil {
		return 0, err
	}
	y := 1 + z
	de := c.darkEnergy
	switch de.Kind {
	case DarkEnergyLambda:
		return -1, nil
	case DarkEnergyConstantW:
		return de.W, nil
	case DarkEnergyW0Wa:
		return de.W0 + T(de.Wa*T(z/y)), nil
	default:
		panic("invalid dark energy kind")
	}
}
