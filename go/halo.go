package cosmo

import "math"

// SolarMassParameterM3S2 is the nominal solar mass parameter G*M_sun, in m^3 s^-2.
var SolarMassParameterM3S2 float64 = 1.327_124_4e20

// haloRadiusConstant and haloG are computed at run time, in the order of the Rust code.
var (
	haloRadiusConstant = 2.0e3 * SolarMassParameterM3S2 / MegaparsecM
	haloG              = SolarMassParameterM3S2 / (MegaparsecM * 1.0e3)
)

func checkAtLeastZero[T Float](name string, v T) error {
	if !isFinite(v) || v < 0 {
		return &InvalidInputError{Name: name, Reason: "must be finite and at least 0"}
	}
	return nil
}

func haloFinite[T Float](v T) (T, error) {
	if !isFinite(v) {
		return 0, &NoValueError{Reason: "the result is not finite or is above the largest value of the type"}
	}
	return v, nil
}

// nfwM returns ln(1+x) - x/(1+x), by a series below x = 0.1.
func nfwM[T Float](x T) T {
	if x < fromF64[T](0.1) {
		term := T(x * x)
		sum := T(0)
		sign := T(1)
		k := 2.0
		for k < 30.0 {
			sum = sum + T(sign*T(fromF64[T]((k-1.0)/k)*term))
			term = T(term * x)
			sign = -sign
			k += 1.0
		}
		return sum
	}
	return ln1p(x) - x/(1+x)
}

func checkHalo[T Float](mass, radius, conc T) error {
	if err := checkPositive("mass_msun", mass); err != nil {
		return err
	}
	if err := checkPositive("radius_kpc", radius); err != nil {
		return err
	}
	return checkPositive("concentration", conc)
}

// VirialOverdensityBn98 returns the virial overdensity 18 pi^2 + 82 x - 39 x^2 of the fit of
// Bryan and Norman (1998), with x = Omega_m(z) - 1, in units of the critical density.
// NoValueError means the model is not flat with a cosmological constant.
func VirialOverdensityBn98[T Float](c *Cosmology[T], z T) (T, error) {
	if !c.IsFlat() || c.DarkEnergy().Kind != DarkEnergyLambda {
		return 0, &NoValueError{Reason: "the fit is for a flat model with a cosmological constant"}
	}
	om, err := OmegaMatter(c, z)
	if err != nil {
		return 0, err
	}
	x := om - 1
	pi := fromF64[T](math.Pi)
	pi2 := T(pi * pi)
	return T(fromF64[T](18.0)*pi2) + T(fromF64[T](82.0)*x) - T(fromF64[T](39.0)*T(x*x)), nil
}

// HaloRadiusKpc returns the radius, in kpc, that holds mass_msun at the mean overdensity
// (in units of the critical density at z).
func HaloRadiusKpc[T Float](c *Cosmology[T], z, massMsun, overdensity T) (T, error) {
	if err := checkPositive("mass_msun", massMsun); err != nil {
		return 0, err
	}
	if err := checkPositive("overdensity", overdensity); err != nil {
		return 0, err
	}
	h, err := HubbleParameter(c, z)
	if err != nil {
		return 0, err
	}
	cube := T(fromF64[T](haloRadiusConstant) * (massMsun / (overdensity * T(h*h))))
	return haloFinite(cbrt(cube))
}

// HaloMassMsun returns the mass, in solar masses, inside radius_kpc at the overdensity.
func HaloMassMsun[T Float](c *Cosmology[T], z, radiusKpc, overdensity T) (T, error) {
	if err := checkPositive("radius_kpc", radiusKpc); err != nil {
		return 0, err
	}
	if err := checkPositive("overdensity", overdensity); err != nil {
		return 0, err
	}
	h, err := HubbleParameter(c, z)
	if err != nil {
		return 0, err
	}
	r3 := T(T(radiusKpc*radiusKpc) * radiusKpc)
	return haloFinite(T(T(r3*overdensity)*T(h*h)) / fromF64[T](haloRadiusConstant))
}

// NfwDensityMsunKpc3 returns the NFW density at r_kpc, in solar masses per kpc^3.
func NfwDensityMsunKpc3[T Float](massMsun, radiusKpc, concentration, rKpc T) (T, error) {
	if err := checkHalo(massMsun, radiusKpc, concentration); err != nil {
		return 0, err
	}
	if err := checkPositive("r_kpc", rKpc); err != nil {
		return 0, err
	}
	rs := radiusKpc / concentration
	y := rKpc / rs
	norm := T(T(fromF64[T](4.0)*fromF64[T](math.Pi))*T(T(rs*rs)*rs)) * nfwM(concentration)
	shape := T(y * T(T(1+y)*T(1+y)))
	return haloFinite(massMsun / norm / shape)
}

// NfwEnclosedMassMsun returns the NFW mass inside r_kpc, in solar masses.
func NfwEnclosedMassMsun[T Float](massMsun, radiusKpc, concentration, rKpc T) (T, error) {
	if err := checkHalo(massMsun, radiusKpc, concentration); err != nil {
		return 0, err
	}
	if err := checkAtLeastZero("r_kpc", rKpc); err != nil {
		return 0, err
	}
	if rKpc == 0 {
		return 0, nil
	}
	y := T(rKpc*concentration) / radiusKpc
	return haloFinite(T(massMsun * (nfwM(y) / nfwM(concentration))))
}

// NfwCircularVelocityKmS returns the circular speed at r_kpc, in km/s.
func NfwCircularVelocityKmS[T Float](massMsun, radiusKpc, concentration, rKpc T) (T, error) {
	m, err := NfwEnclosedMassMsun(massMsun, radiusKpc, concentration, rKpc)
	if err != nil {
		return 0, err
	}
	if rKpc == 0 {
		return 0, nil
	}
	return haloFinite(sqrt(T(fromF64[T](haloG) * (m / rKpc))))
}

// NfwPotentialKm2S2 returns the NFW potential at r_kpc, in km^2/s^2 (negative).
func NfwPotentialKm2S2[T Float](massMsun, radiusKpc, concentration, rKpc T) (T, error) {
	if err := checkHalo(massMsun, radiusKpc, concentration); err != nil {
		return 0, err
	}
	if err := checkAtLeastZero("r_kpc", rKpc); err != nil {
		return 0, err
	}
	rs := radiusKpc / concentration
	y := rKpc / rs
	shape := T(1)
	if y != 0 {
		shape = ln1p(y) / y
	}
	gmOverRs := T(fromF64[T](haloG) * (massMsun / rs))
	return haloFinite(T(-(gmOverRs / nfwM(concentration)) * shape))
}

// NfwConvertConcentration returns the concentration at overdensity_to for a halo that has
// the given concentration at overdensity_from.
// NoConvergenceError means no bracket was found within 200 steps.
func NfwConvertConcentration[T Float](concentration, overdensityFrom, overdensityTo T) (T, error) {
	if err := checkPositive("concentration", concentration); err != nil {
		return 0, err
	}
	if err := checkPositive("overdensity_from", overdensityFrom); err != nil {
		return 0, err
	}
	if err := checkPositive("overdensity_to", overdensityTo); err != nil {
		return 0, err
	}
	g := func(x T) T { return nfwM(x) / T(T(x*x)*x) }
	target := T(g(concentration) * (overdensityTo / overdensityFrom))
	if math.IsNaN(float64(target)) || target <= 0 || !isFinite(target) {
		return 0, &NoValueError{Reason: "the target density ratio is not finite and above 0"}
	}
	lo, hi := concentration, concentration
	two := T(2)
	steps := 0
	if g(concentration) > target {
		for g(hi) > target {
			lo = hi
			hi = T(hi * two)
			steps++
			if steps > 200 || !isFinite(hi) {
				return 0, &NoConvergenceError{Reason: "no bracket for the concentration within the step limit"}
			}
		}
	} else {
		for g(lo) < target {
			hi = lo
			lo = lo / two
			steps++
			if steps > 200 || lo == 0 {
				return 0, &NoConvergenceError{Reason: "no bracket for the concentration within the step limit"}
			}
		}
	}
	for i := 0; i < 200; i++ {
		mid := T(fromF64[T](0.5) * (lo + hi))
		if g(mid) > target {
			lo = mid
		} else {
			hi = mid
		}
	}
	return haloFinite(T(fromF64[T](0.5) * (lo + hi)))
}
