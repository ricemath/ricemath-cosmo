package cosmo

import "math"

// SetNumber is a published value with its 68 percent errors.
type SetNumber struct {
	Value, ErrPlus, ErrMinus float64
}

func symNumber(value, err float64) SetNumber { return SetNumber{value, err, err} }

// CosmologySet holds the numbers of one column of one published table. A field that the
// source does not give has its Has flag false.
type CosmologySet struct {
	Key, Citation, Table                  string
	H0, Om0, Ode0, ObH2, OcH2, NS, Sigma8 SetNumber
	TCMB0, NEff, SumMNuEV                 float64
	HasTCMB0, HasNEff, HasSumMNuEV        bool
}

// Ob0 returns the baryon density fraction ob_h2 / (h0/100)^2.
func (s CosmologySet) Ob0() float64 {
	h := s.H0.Value / 100.0
	return s.ObH2.Value / (h * h)
}

// Radiation returns the CMB temperature and neutrino count of the set, and false when
// the source gives no value for one of them.
func (s CosmologySet) Radiation() (Radiation[float64], bool) {
	if s.HasTCMB0 && s.HasNEff {
		return NewRadiation(s.TCMB0, s.NEff), true
	}
	return Radiation[float64]{}, false
}

// planck adds the radiation numbers that the Planck tables share.
func planck(s *CosmologySet) CosmologySet {
	s.TCMB0, s.HasTCMB0 = 2.7255, true
	s.NEff, s.HasNEff = 3.046, true
	s.SumMNuEV, s.HasSumMNuEV = 0.06, true
	return *s
}

const planck2018Citation = "Planck Collaboration 2020 (2018 results VI), A&A 641, A6, arXiv:1807.06209"

var cosmologySets = [...]CosmologySet{
	planck(&CosmologySet{
		Key: "planck2018_ttteee_lowe_lensing",
		// cited: the citation and table of this set
		Citation: planck2018Citation,
		Table:    "Table 2, column TT,TE,EE+lowE+lensing",
		H0:       symNumber(67.36, 0.54),
		Om0:      symNumber(0.3153, 0.0073),
		Ode0:     symNumber(0.6847, 0.0073),
		ObH2:     symNumber(0.02237, 0.00015),
		OcH2:     symNumber(0.1200, 0.0012),
		NS:       symNumber(0.9649, 0.0042),
		Sigma8:   symNumber(0.8111, 0.0060),
	}),
	planck(&CosmologySet{
		Key: "planck2018_ttteee_lowe_lensing_bao",
		// cited: the citation and table of this set
		Citation: planck2018Citation,
		Table:    "Table 2, column TT,TE,EE+lowE+lensing+BAO",
		H0:       symNumber(67.66, 0.42),
		Om0:      symNumber(0.3111, 0.0056),
		Ode0:     symNumber(0.6889, 0.0056),
		ObH2:     symNumber(0.02242, 0.00014),
		OcH2:     symNumber(0.11933, 0.00091),
		NS:       symNumber(0.9665, 0.0038),
		Sigma8:   symNumber(0.8102, 0.0060),
	}),
	planck(&CosmologySet{
		Key: "planck2015_ttteee_lowp_lensing_ext",
		// cited: the citation and table of this set
		Citation: "Planck Collaboration 2016 (2015 results XIII), A&A 594, A13, arXiv:1502.01589",
		Table:    "Table 4, column TT,TE,EE+lowP+lensing+ext",
		H0:       symNumber(67.74, 0.46),
		Om0:      symNumber(0.3089, 0.0062),
		Ode0:     symNumber(0.6911, 0.0062),
		ObH2:     symNumber(0.02230, 0.00014),
		OcH2:     symNumber(0.1188, 0.0010),
		NS:       symNumber(0.9667, 0.0040),
		Sigma8:   symNumber(0.8159, 0.0086),
	}),
	{
		Key: "wmap9_ecmb_bao_h0",
		// cited: the citation and table of this set
		Citation: "Hinshaw et al. 2013 (WMAP9), ApJS 208, 19, arXiv:1212.5226",
		Table:    "Table 4, column WMAP+eCMB+BAO+H0",
		H0:       symNumber(69.32, 0.80),
		Om0:      SetNumber{0.2865, 0.0096, 0.0095},
		Ode0:     SetNumber{0.7135, 0.0095, 0.0096},
		ObH2:     symNumber(0.02223, 0.00033),
		OcH2:     symNumber(0.1153, 0.0019),
		NS:       symNumber(0.9608, 0.0080),
		Sigma8:   SetNumber{0.820, 0.013, 0.014},
		NEff:     3.046, HasNEff: true,
	},
}

// CosmologySetKeys returns the keys of the named sets.
func CosmologySetKeys() []string {
	keys := make([]string, len(cosmologySets))
	for i := range cosmologySets {
		keys[i] = cosmologySets[i].Key
	}
	return keys
}

// LookupCosmologySet returns the set with the key. InvalidInputError names key when
// there is none.
func LookupCosmologySet(key string) (CosmologySet, error) {
	for i := range cosmologySets {
		if cosmologySets[i].Key == key {
			return cosmologySets[i], nil
		}
	}
	return CosmologySet{}, &InvalidInputError{Name: "key", Reason: "unknown cosmology set key"}
}

// CosmologyFromSet returns the flat model with a cosmological constant of the set. A nil
// radiation means no radiation.
func CosmologyFromSet(s CosmologySet, radiation *Radiation[float64]) (Cosmology[float64], error) {
	r := NoRadiation[float64]()
	if radiation != nil {
		r = *radiation
	}
	return Flat(s.H0.Value, s.Om0.Value, Lambda[float64](), r)
}

// MeasuredCosmologyFromSet returns the flat model of the set with the larger of the two
// errors of h0 and om0 as standard deviations. A nil radiation means no radiation.
func MeasuredCosmologyFromSet(s CosmologySet, radiation *Radiation[float64]) (*MeasuredCosmology[float64], error) {
	r := NoRadiation[float64]()
	if radiation != nil {
		r = *radiation
	}
	big := func(n SetNumber) float64 { return math.Max(n.ErrPlus, n.ErrMinus) }
	h0, err := NewMeasured(s.H0.Value, big(s.H0))
	if err != nil {
		return nil, err
	}
	om0, err := NewMeasured(s.Om0.Value, big(s.Om0))
	if err != nil {
		return nil, err
	}
	return FlatMeasuredCosmology(h0, om0, MeasuredDarkEnergy[float64]{Kind: DarkEnergyLambda},
		MeasuredRadiation[float64]{TCMB0: Measured[float64]{Value: r.TCMB0}, NEff: Measured[float64]{Value: r.NEff}})
}

// ProperKpcPerArcsec returns the proper size of one arcsecond at z, in kpc.
func ProperKpcPerArcsec[T Float](c *Cosmology[T], z T) (T, error) {
	v, err := ProperKpcPerArcmin(c, z)
	if err != nil {
		return 0, err
	}
	return value(v / fromF64[T](60.0))
}

// LookbackTimeBetween returns the time between z1 and z2, in Gyr (z2 at least z1).
func LookbackTimeBetween[T Float](c *Cosmology[T], z1, z2 T) (T, error) {
	if err := checkNonNegative("z1", z1); err != nil {
		return 0, err
	}
	if err := checkNonNegative("z2", z2); err != nil {
		return 0, err
	}
	if z2 < z1 {
		return 0, &InvalidInputError{Name: "z2", Reason: "must be at least z1"}
	}
	if z1 == z2 {
		return 0, nil
	}
	integral, err := integrate(func(x T) T {
		a := exp(-x)
		p := c.scaledE2(a)
		if p > 0 {
			return a * a / sqrt(p)
		}
		return T(math.NaN())
	}, ln1p(z1), ln1p(z2))
	if err != nil {
		return 0, err
	}
	return value(HubbleTime(c) * integral)
}

// SurveyComovingVolume returns the comoving volume of a survey between z1 and z2 that
// covers area_deg2 square degrees, in Mpc^3.
func SurveyComovingVolume[T Float](c *Cosmology[T], z1, z2, areaDeg2 T) (T, error) {
	pi := fromF64[T](math.Pi)
	deg := fromF64[T](180.0) / pi
	sky := T(T(T(fromF64[T](4.0)*pi)*deg) * deg)
	if areaDeg2 <= 0 || areaDeg2 > sky || math.IsNaN(float64(areaDeg2)) {
		return 0, &InvalidInputError{Name: "area_deg2", Reason: "must be above 0 and at most the whole sky (about 41253 square degrees)"}
	}
	shell, err := ComovingVolumeBetween(c, z1, z2)
	if err != nil {
		return 0, err
	}
	return value(T(shell * (areaDeg2 / sky)))
}

func luminosityDistanceCm(c *Cosmology[float64], z float64) (float64, error) {
	d, err := LuminosityDistance(c, z)
	if err != nil {
		return 0, err
	}
	return value(d * MegaparsecM * 100.0)
}

// LuminosityErgS returns the luminosity 4 pi D_L^2 F, in erg/s, from a flux in erg/s/cm^2.
func LuminosityErgS(c *Cosmology[float64], z, fluxErgSCm2 float64) (float64, error) {
	if err := checkNonNegative("flux_erg_s_cm2", fluxErgSCm2); err != nil {
		return 0, err
	}
	d, err := luminosityDistanceCm(c, z)
	if err != nil {
		return 0, err
	}
	return value(4.0 * math.Pi * d * d * fluxErgSCm2)
}

// FluxErgSCm2 returns the flux L / (4 pi D_L^2), in erg/s/cm^2, from a luminosity in erg/s.
func FluxErgSCm2(c *Cosmology[float64], z, luminosityErgS float64) (float64, error) {
	if err := checkNonNegative("luminosity_erg_s", luminosityErgS); err != nil {
		return 0, err
	}
	d, err := luminosityDistanceCm(c, z)
	if err != nil {
		return 0, err
	}
	return value(luminosityErgS / (4.0 * math.Pi * d * d))
}

// BandLuminosityErgS returns the luminosity of a power-law source in the band of the flux,
// L (1+z)^(photon_index-2), in erg/s.
func BandLuminosityErgS(c *Cosmology[float64], z, fluxErgSCm2, photonIndex float64) (float64, error) {
	if err := checkFinite("photon_index", photonIndex); err != nil {
		return 0, err
	}
	l, err := LuminosityErgS(c, z, fluxErgSCm2)
	if err != nil {
		return 0, err
	}
	return value(l * powf(1.0+z, photonIndex-2.0))
}
