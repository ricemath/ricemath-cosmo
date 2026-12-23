package cosmo

import "math"

// The linear power spectrum with the EH98 transfer function and its sigma8 normalisation,
// as src/power_spectrum.rs.

const (
	psKMin   = 1e-5
	psKMax   = 30.0
	psRadius = 8.0
	psPieces = 512
)

// PowerSpectrumEH98 returns amplitude * k^nS * T(k)^2 * D(z)^2 for a Lambda model without
// radiation, in (Mpc/h)^3 times the unit of amplitude. InvalidInputError names z, n_s,
// amplitude, or an input of TransferEH98 or of GrowthFactor. NoValueError means k=0 with
// nS not above 0, or a non-finite result.
func PowerSpectrumEH98[T Float](c *Cosmology[T], k, z, nS, amplitude, omegaB, tCMB T) (T, error) {
	if err := checkNonNegative("z", z); err != nil {
		return 0, err
	}
	if err := checkFinite("n_s", nS); err != nil {
		return 0, err
	}
	if err := checkNonNegative("amplitude", amplitude); err != nil {
		return 0, err
	}
	t, err := TransferEH98(k, c.om0, omegaB, c.h0/100, tCMB)
	if err != nil {
		return 0, err
	}
	d, err := GrowthFactor(c, z)
	if err != nil {
		return 0, err
	}
	var kn T
	switch {
	case k > 0:
		kn = powf(k, nS)
	case nS > 0:
		kn = 0
	default:
		return 0, &NoValueError{Reason: "k = 0 needs n_s > 0"}
	}
	return value(amplitude * kn * T(t*t) * T(d*d))
}

func unitVariance[T Float](c *Cosmology[T], nS, omegaB, tCMB T) (T, error) {
	if err := checkFinite("n_s", nS); err != nil {
		return 0, err
	}
	om, h := c.om0, c.h0/100
	if _, err := TransferEH98(1, om, omegaB, h, tCMB); err != nil {
		return 0, err
	}
	// The integral is evaluated in float64 for both float types, as in the Rust crate.
	omF, hF, obF, tcF, nsF := float64(om), float64(h), float64(omegaB), float64(tCMB), float64(nS)
	f := func(u float64) float64 {
		k := math.Exp(u)
		x := k * psRadius
		var w float64
		if x < 0.5 {
			y := x * x
			w = 1 - y*(1.0/10.0-y*(1.0/280.0-y*(1.0/15120.0-y*(1.0/1330560.0-y*(1.0/172972800.0)))))
		} else {
			w = 3 * (math.Sin(x) - x*math.Cos(x)) / (x * x * x)
		}
		t, err := TransferEH98(k, omF, obF, hF, tcF)
		if err != nil {
			t = math.NaN()
		}
		return math.Pow(k, nsF+3) * t * t * w * w
	}
	lo, hi := math.Log(psKMin), math.Log(psKMax)
	step := (hi - lo) / float64(psPieces)
	sum, a := 0.0, lo
	for i := 1; i <= psPieces; i++ {
		b := hi
		if i != psPieces {
			b = lo + step*float64(i)
		}
		part, err := integrate(f, a, b)
		if err != nil {
			return 0, err
		}
		sum += part
		a = b
	}
	return value(T(sum / (2 * math.Pi * math.Pi)))
}

// Sigma8FromAmplitude returns sigma8 for the power-spectrum amplitude. InvalidInputError
// names amplitude, n_s or an input of TransferEH98. NoValueError means a non-finite result.
// NoConvergenceError means integration reached a limit.
func Sigma8FromAmplitude[T Float](c *Cosmology[T], nS, amplitude, omegaB, tCMB T) (T, error) {
	if err := checkNonNegative("amplitude", amplitude); err != nil {
		return 0, err
	}
	v, err := unitVariance(c, nS, omegaB, tCMB)
	if err != nil {
		return 0, err
	}
	return value(sqrt(amplitude * v))
}

// AmplitudeFromSigma8 returns the amplitude that gives sigma8. InvalidInputError names sigma8
// (it must be positive), n_s or an input of TransferEH98. NoValueError means the variance for
// amplitude 1 is not positive, or a non-finite result.
func AmplitudeFromSigma8[T Float](c *Cosmology[T], nS, sigma8, omegaB, tCMB T) (T, error) {
	if err := checkPositive("sigma8", sigma8); err != nil {
		return 0, err
	}
	v, err := unitVariance(c, nS, omegaB, tCMB)
	if err != nil {
		return 0, err
	}
	if v <= 0 {
		return 0, &NoValueError{Reason: "the variance for amplitude 1 is not positive"}
	}
	return value(T(sigma8*sigma8) / v)
}
