package cosmo

import (
	"math"
	"strconv"
	"strings"
)

// HaloReference is the reference density of the halo overdensity.
type HaloReference int

// The references of the halo overdensity.
const (
	// HaloReferenceCritical is the critical density at the redshift (default).
	HaloReferenceCritical HaloReference = iota
	// HaloReferenceMean is the mean matter density at the redshift.
	HaloReferenceMean
	// HaloReferenceVirialBn98 is the virial overdensity of Bryan and Norman (1998).
	HaloReferenceVirialBn98
)

// Name returns the name in config text.
func (h HaloReference) Name() string {
	switch h {
	case HaloReferenceMean:
		return "mean"
	case HaloReferenceVirialBn98:
		return "virial_bn98"
	case HaloReferenceCritical:
		// The fallback below handles these values.
	}

	return "critical"
}

// Settings holds the settings of the cosmology functions. Change a value as a field, in the
// section cosmo of a .yml text or in a RICEMATH_COSMO_* line of a .env text. Nothing is read
// when the package starts. The struct is comparable with ==.
type Settings struct {
	Parameters            CosmologySet
	TCMB0SD, NEffSD       float64
	IncludeRadiation      bool
	W0, Wa                Measured[float64]
	HaloOverdensity       float64
	HaloReference         HaloReference
	ConcentrationRelation ConcentrationRelation
	MultiplicityFunction  MultiplicitySet
}

type slot int

const (
	slParameters slot = iota
	slH0
	slOm0
	slObH2
	slNs
	slSigma8
	slTCMB0
	slNEff
	slIncludeRadiation
	slW0
	slWa
	slHaloOverdensity
	slHaloReference
	slConcentration
	slCA
	slCB
	slCD
	slCA0
	slCAInf
	slCK
	slCP
	slCB0
	slCB1
	slCPivot
	slCScatter
	slMultiplicity
	slMA
	slMSlope
	slMB
	slMC
	slMZ0
	slMZ1
	slMZ2
	slMZ3
)

type settingsKey struct {
	name, unit, cite, loc, text string
	slot                        slot
	sd                          bool
	lo                          float64
	loOpen                      bool
	hi                          float64
}

var (
	pInf = math.Inf(1)
	nInf = math.Inf(-1)
)

type rng struct {
	lo   float64
	open bool
	hi   float64
}

var (
	rngAny    = rng{nInf, true, pInf}
	rngPos    = rng{0, true, pInf}
	rngNonNeg = rng{0, false, pInf}
)

const libChoice = "choice of the library"

func defaultPlanck() CosmologySet {
	s, err := LookupCosmologySet("planck2018_ttteee_lowe_lensing")
	if err != nil {
		return CosmologySet{}
	}
	return s
}

func defaultConcentration() ConcentrationRelation {
	r, ok := LookupConcentrationRelation("duttonmaccio2014_nfw_200c")
	if !ok {
		return ConcentrationRelation{}
	}
	return r
}

func defaultMultiplicity() MultiplicitySet {
	s, ok := LookupMultiplicitySet("tinker2008_table2_delta200")
	if !ok {
		return MultiplicitySet{}
	}
	return s
}

// DefaultSettings returns the defaults: Planck 2018 TT,TE,EE+lowE+lensing, radiation on, a
// cosmological constant, halo overdensity 200 times critical, Dutton and Maccio 2014 (NFW,
// 200c) and Tinker et al. 2008 (Table 2, delta 200). Each is a choice of the library.
func DefaultSettings() Settings {
	return Settings{
		Parameters:            defaultPlanck(),
		IncludeRadiation:      true,
		W0:                    Measured[float64]{Value: -1},
		HaloOverdensity:       200,
		HaloReference:         HaloReferenceCritical,
		ConcentrationRelation: defaultConcentration(),
		MultiplicityFunction:  defaultMultiplicity(),
	}
}

var settingsKeys []settingsKey

func init() {
	pl, plT := defaultPlanck().Citation, defaultPlanck().Table
	dm := defaultConcentration().Citation
	tk := defaultMultiplicity().Citation
	k := func(name string, sl slot, sd bool, unit, cite, loc string, r rng, text string) {
		settingsKeys = append(settingsKeys, settingsKey{name: name, slot: sl, sd: sd, unit: unit, cite: cite, loc: loc, lo: r.lo, loOpen: r.open, hi: r.hi, text: text})
	}
	k("parameters", slParameters, false, "name", pl, plT, rngAny, "named set of cosmological parameters")
	k("parameters.h0", slH0, true, "km/s/Mpc", pl, plT, rngPos, "Hubble constant")
	k("parameters.om0", slOm0, true, "1", pl, plT, rng{0, true, 1}, "matter density, fraction of critical")
	k("parameters.ob_h2", slObH2, true, "1", pl, plT, rngPos, "baryon density Omega_b h^2")
	k("parameters.n_s", slNs, true, "1", pl, plT, rngAny, "scalar spectral index")
	k("parameters.sigma8", slSigma8, true, "1", pl, plT, rngPos, "matter fluctuation amplitude sigma_8")
	k("parameters.t_cmb0", slTCMB0, true, "K", pl, "text of the paper", rngNonNeg, "CMB temperature today")
	k("parameters.n_eff", slNEff, true, "1", pl, "text of the paper", rngNonNeg, "effective number of neutrino species")
	k("include_radiation", slIncludeRadiation, false, "1", libChoice, "missing", rng{0, false, 1}, "1 with photons and massless neutrinos, 0 without")
	k("w0", slW0, true, "1", libChoice, "missing", rngAny, "dark energy equation of state today")
	k("wa", slWa, true, "1", libChoice, "missing", rngAny, "change of the equation of state with 1 - a")
	k("halo_overdensity", slHaloOverdensity, false, "1", libChoice, "missing", rngPos, "halo overdensity; not used with virial_bn98")
	k("halo_reference", slHaloReference, false, "name", libChoice, "missing", rngAny, "critical, mean or virial_bn98")
	k("concentration_relation", slConcentration, false, "name", dm, "Eqs. 8, 10, 11", rngAny, "named concentration-mass relation")
	k("concentration_relation.a", slCA, true, "1", dm, "missing", rngAny, "power law amplitude")
	k("concentration_relation.b", slCB, true, "1", dm, "missing", rngAny, "power law mass exponent")
	k("concentration_relation.d", slCD, true, "1", dm, "missing", rngAny, "power law redshift exponent")
	k("concentration_relation.a_0", slCA0, false, "1", dm, "Eq. 10", rngAny, "log-linear a at z = 0")
	k("concentration_relation.a_inf", slCAInf, false, "1", dm, "Eq. 10", rngAny, "log-linear a at high z")
	k("concentration_relation.k", slCK, false, "1", dm, "Eq. 10", rngAny, "log-linear rate k")
	k("concentration_relation.p", slCP, false, "1", dm, "Eq. 10", rngAny, "log-linear exponent p")
	k("concentration_relation.b_0", slCB0, false, "1", dm, "Eq. 11", rngAny, "log-linear b at z = 0")
	k("concentration_relation.b_1", slCB1, false, "1", dm, "Eq. 11", rngAny, "log-linear change of b with z")
	k("concentration_relation.pivot_mass_msun_per_h", slCPivot, false, "M_sun/h", dm, "missing", rngPos, "pivot mass")
	k("concentration_relation.scatter_log10_c", slCScatter, false, "dex", dm, "missing", rngNonNeg, "scatter in log10 c; not used by the functions")
	k("multiplicity_function", slMultiplicity, false, "name", tk, "Table 2", rngAny, "named halo multiplicity function")
	k("multiplicity_function.a_amp", slMA, false, "1", tk, "Table 2", rngAny, "amplitude A at z = 0")
	k("multiplicity_function.a_slope", slMSlope, false, "1", tk, "Table 2", rngAny, "slope a at z = 0")
	k("multiplicity_function.b_scale", slMB, false, "1", tk, "Table 2", rngAny, "scale b at z = 0")
	k("multiplicity_function.c_cut", slMC, false, "1", tk, "Table 2", rngAny, "cut c at z = 0")
	k("multiplicity_function.z_exponents_0", slMZ0, false, "1", tk, "missing", rngAny, "exponent of (1+z) of A")
	k("multiplicity_function.z_exponents_1", slMZ1, false, "1", tk, "missing", rngAny, "exponent of (1+z) of a")
	k("multiplicity_function.z_exponents_2", slMZ2, false, "1", tk, "missing", rngAny, "exponent of (1+z) of b")
	k("multiplicity_function.z_exponents_3", slMZ3, false, "1", tk, "missing", rngAny, "exponent of (1+z) of c")
}

func isSelect(s slot) bool {
	return s == slParameters || s == slHaloReference || s == slConcentration || s == slMultiplicity
}

func lookupKey(name string) (*settingsKey, bool, bool) {
	for i := range settingsKeys {
		if settingsKeys[i].name == name {
			return &settingsKeys[i], false, true
		}
	}
	base, ok := strings.CutSuffix(name, "_sd")
	if !ok {
		return nil, false, false
	}
	for i := range settingsKeys {
		if settingsKeys[i].name == base && settingsKeys[i].sd {
			return &settingsKeys[i], true, true
		}
	}
	return nil, false, false
}

// fractionLimit is the limit of the size of a numerator and of a denominator: 2^53.
const fractionLimit int64 = 1 << 53

// Fraction returns the float64 nearest to num/den, and false when den is below 1 or num or den
// is above 2^53 in size.
func Fraction(num, den int64) (float64, bool) {
	if den < 1 || den > fractionLimit {
		return 0, false
	}
	n := num
	if n < 0 {
		if n == math.MinInt64 {
			return 0, false
		}
		n = -n
	}
	if n > fractionLimit {
		return 0, false
	}
	return float64(num) / float64(den), true
}

func parseFraction(v string) (float64, bool) {
	p, q, ok := strings.Cut(v, "/")
	if !ok {
		return 0, false
	}
	digits := func(t string) bool {
		if t == "" {
			return false
		}
		for i := 0; i < len(t); i++ {
			if t[i] < '0' || t[i] > '9' {
				return false
			}
		}
		return true
	}
	neg := false
	if strings.HasPrefix(p, "-") {
		neg, p = true, p[1:]
	} else if strings.HasPrefix(p, "+") {
		p = p[1:]
	}
	if !digits(p) || !digits(q) {
		return 0, false
	}
	pn, e1 := strconv.ParseInt(p, 10, 64)
	qn, e2 := strconv.ParseInt(q, 10, 64)
	if e1 != nil || e2 != nil {
		return 0, false
	}
	if neg {
		pn = -pn
	}
	return Fraction(pn, qn)
}

func parseNum(v string) (float64, bool) {
	if strings.Contains(v, "/") {
		return parseFraction(v)
	}
	if v == "" || strings.ContainsAny(v, "_ \t") {
		return 0, false
	}
	x, err := strconv.ParseFloat(v, 64)
	if err != nil || math.IsInf(x, 0) || math.IsNaN(x) {
		return 0, false
	}
	return x, true
}

func shortestDigits(v float64) int {
	s := strconv.FormatFloat(math.Abs(v), 'e', -1, 64)
	n := 0
	for i := 0; i < len(s) && s[i] != 'e'; i++ {
		if s[i] >= '0' && s[i] <= '9' {
			n++
		}
	}
	return n
}

func fractionText(v float64) (num, den int64, ok bool) {
	if math.IsInf(v, 0) || math.IsNaN(v) || math.Abs(v) >= 4.5e15 || v == float64(int64(v)) {
		return 0, 0, false
	}
	if shortestDigits(v) <= 15 {
		return 0, 0, false
	}
	for q := int64(1); q <= 100000; q++ {
		x := v * float64(q)
		if math.Abs(x) > 9.0e15 {
			break
		}
		var p int64
		if x < 0 {
			p = int64(x - 0.5)
		} else {
			p = int64(x + 0.5)
		}
		if f, ok := Fraction(p, q); ok && math.Float64bits(f) == math.Float64bits(v) {
			return p, q, true
		}
	}
	return 0, 0, false
}

func setNumberSD(n SetNumber) float64 { return math.Max(n.ErrPlus, n.ErrMinus) }

func (s *Settings) isPower() bool { return !s.ConcentrationRelation.Form.LogLinear }

func (s *Settings) accepts(sl slot) bool {
	power := s.isPower()
	switch sl {
	case slCA, slCB, slCD:
		return power
	case slCA0, slCAInf, slCK, slCP, slCB0, slCB1:
		return !power
	case slParameters, slH0, slOm0, slObH2, slNs, slSigma8, slTCMB0, slNEff, slIncludeRadiation, slW0, slWa, slHaloOverdensity, slHaloReference, slConcentration, slCPivot, slCScatter, slMultiplicity, slMA, slMSlope, slMB, slMC, slMZ0, slMZ1, slMZ2, slMZ3:
		// the other slots are handled after the switch
	}
	return true
}

func b2f(b bool) float64 {
	if b {
		return 1
	}
	return 0
}

func (s *Settings) formValue(sl slot) (value float64, present, hit bool) {
	f := &s.ConcentrationRelation.Form
	switch sl {
	case slCA, slCB, slCD:
		if f.LogLinear {
			return 0, false, true
		}
		return map[slot]float64{slCA: f.A.Value, slCB: f.B.Value, slCD: f.D.Value}[sl], true, true
	case slCA0, slCAInf, slCK, slCP, slCB0, slCB1:
		if !f.LogLinear {
			return 0, false, true
		}
		return map[slot]float64{slCA0: f.A0, slCAInf: f.AInf, slCK: f.K, slCP: f.P, slCB0: f.B0, slCB1: f.B1}[sl], true, true
	case slParameters, slH0, slOm0, slObH2, slNs, slSigma8, slTCMB0, slNEff, slIncludeRadiation, slW0, slWa, slHaloOverdensity, slHaloReference, slConcentration, slCPivot, slCScatter, slMultiplicity, slMA, slMSlope, slMB, slMC, slMZ0, slMZ1, slMZ2, slMZ3:
		// The fallback below handles these values.
	}

	return 0, false, false
}

func (s *Settings) paramValue(sl slot) (value float64, present, hit bool) {
	p := &s.Parameters
	switch sl {
	case slH0:
		return p.H0.Value, true, true
	case slOm0:
		return p.Om0.Value, true, true
	case slObH2:
		return p.ObH2.Value, true, true
	case slNs:
		return p.NS.Value, true, true
	case slSigma8:
		return p.Sigma8.Value, true, true
	case slTCMB0:
		return p.TCMB0, p.HasTCMB0, true
	case slNEff:
		return p.NEff, p.HasNEff, true
	case slIncludeRadiation:
		return b2f(s.IncludeRadiation), true, true
	case slW0:
		return s.W0.Value, true, true
	case slWa:
		return s.Wa.Value, true, true
	case slParameters, slHaloOverdensity, slHaloReference, slConcentration, slCA, slCB, slCD, slCA0, slCAInf, slCK, slCP, slCB0, slCB1, slCPivot, slCScatter, slMultiplicity, slMA, slMSlope, slMB, slMC, slMZ0, slMZ1, slMZ2, slMZ3:
		// The fallback below handles these values.
	}

	return 0, false, false
}

func (s *Settings) valueOf(sl slot) (float64, bool) {
	if v, ok, hit := s.formValue(sl); hit {
		return v, ok
	}
	if v, ok, hit := s.paramValue(sl); hit {
		return v, ok
	}
	return s.otherValue(sl)
}

func (s *Settings) otherValue(sl slot) (float64, bool) {
	m := &s.MultiplicityFunction
	c := &s.ConcentrationRelation
	switch sl {
	case slHaloOverdensity:
		return s.HaloOverdensity, true
	case slHaloReference:
		return float64(s.HaloReference), true
	case slCPivot:
		return c.PivotMassMsunPerH, true
	case slCScatter:
		return c.ScatterLog10C, c.HasScatterLog10C
	case slMA:
		return m.AAmp, true
	case slMSlope:
		return m.ASlope, true
	case slMB:
		return m.BScale, true
	case slMC:
		return m.CCut, true
	case slMZ0:
		return m.ZExponents[0], true
	case slMZ1:
		return m.ZExponents[1], true
	case slMZ2:
		return m.ZExponents[2], true
	case slMZ3:
		return m.ZExponents[3], true
	case slParameters, slH0, slOm0, slObH2, slNs, slSigma8, slTCMB0, slNEff, slIncludeRadiation, slW0, slWa, slConcentration, slCA, slCB, slCD, slCA0, slCAInf, slCK, slCP, slCB0, slCB1, slMultiplicity:
		// The fallback below handles these values.
	}

	return 0, false
}

func (s *Settings) sdOf(sl slot) (float64, bool) {
	p := &s.Parameters
	f := &s.ConcentrationRelation.Form
	switch sl {
	case slCA, slCB, slCD:
		if f.LogLinear {
			return 0, false
		}
		co := map[slot]Coefficient{slCA: f.A, slCB: f.B, slCD: f.D}[sl]
		return co.StdDev, co.HasStdDev
	case slH0:
		return setNumberSD(p.H0), true
	case slOm0:
		return setNumberSD(p.Om0), true
	case slObH2:
		return setNumberSD(p.ObH2), true
	case slNs:
		return setNumberSD(p.NS), true
	case slSigma8:
		return setNumberSD(p.Sigma8), true
	case slTCMB0:
		return s.TCMB0SD, p.HasTCMB0
	case slNEff:
		return s.NEffSD, p.HasNEff
	case slW0:
		return s.W0.StdDev, true
	case slWa:
		return s.Wa.StdDev, true
	case slParameters, slIncludeRadiation, slHaloOverdensity, slHaloReference, slConcentration, slCA0, slCAInf, slCK, slCP, slCB0, slCB1, slCPivot, slCScatter, slMultiplicity, slMA, slMSlope, slMB, slMC, slMZ0, slMZ1, slMZ2, slMZ3:
		// the other slots are handled after the switch
	}
	return 0, false
}

func withValue(n *SetNumber, v float64) { *n = SetNumber{Value: v} }
func withSD(n *SetNumber, sd float64)   { n.ErrPlus, n.ErrMinus = sd, sd }

func (s *Settings) putForm(sl slot, v float64) bool {
	f := &s.ConcentrationRelation.Form
	zero := func(c *Coefficient) {
		c.Value = v
		if c.HasStdDev {
			c.StdDev = 0
		}
	}
	if !f.LogLinear {
		switch sl {
		case slCA:
			zero(&f.A)
			return true
		case slCB:
			zero(&f.B)
			return true
		case slCD:
			zero(&f.D)
			return true
		case slParameters, slH0, slOm0, slObH2, slNs, slSigma8, slTCMB0, slNEff, slIncludeRadiation, slW0, slWa, slHaloOverdensity, slHaloReference, slConcentration, slCA0, slCAInf, slCK, slCP, slCB0, slCB1, slCPivot, slCScatter, slMultiplicity, slMA, slMSlope, slMB, slMC, slMZ0, slMZ1, slMZ2, slMZ3:
			// the other slots are handled after the switch
		}
	} else {
		switch sl {
		case slCA0:
			f.A0 = v
			return true
		case slCAInf:
			f.AInf = v
			return true
		case slCK:
			f.K = v
			return true
		case slCP:
			f.P = v
			return true
		case slCB0:
			f.B0 = v
			return true
		case slCB1:
			f.B1 = v
			return true
		case slParameters, slH0, slOm0, slObH2, slNs, slSigma8, slTCMB0, slNEff, slIncludeRadiation, slW0, slWa, slHaloOverdensity, slHaloReference, slConcentration, slCA, slCB, slCD, slCPivot, slCScatter, slMultiplicity, slMA, slMSlope, slMB, slMC, slMZ0, slMZ1, slMZ2, slMZ3:
			// the other slots are handled after the switch
		}
	}
	return false
}

func (s *Settings) putValue(sl slot, v float64) {
	if s.putForm(sl, v) {
		return
	}
	s.putOther(sl, v)
}

func (s *Settings) putSetNumber(sl slot, v float64) {
	p := &s.Parameters
	switch sl {
	case slH0:
		withValue(&p.H0, v)
	case slOm0:
		withValue(&p.Om0, v)
	case slObH2:
		withValue(&p.ObH2, v)
	case slNs:
		withValue(&p.NS, v)
	case slSigma8:
		withValue(&p.Sigma8, v)
	case slParameters, slTCMB0, slNEff, slIncludeRadiation, slW0, slWa, slHaloOverdensity, slHaloReference, slConcentration, slCA, slCB, slCD, slCA0, slCAInf, slCK, slCP, slCB0, slCB1, slCPivot, slCScatter, slMultiplicity, slMA, slMSlope, slMB, slMC, slMZ0, slMZ1, slMZ2, slMZ3:
		// These slots have no measured set number.
	}
}

func (s *Settings) putOther(sl slot, v float64) {
	p := &s.Parameters
	switch sl {
	case slH0, slOm0, slObH2, slNs, slSigma8:
		s.putSetNumber(sl, v)
		return
	case slTCMB0:
		p.TCMB0, p.HasTCMB0, s.TCMB0SD = v, true, 0
		return
	case slNEff:
		p.NEff, p.HasNEff, s.NEffSD = v, true, 0
		return
	case slIncludeRadiation:
		s.IncludeRadiation = v != 0
		return
	case slW0:
		s.W0 = Measured[float64]{Value: v}
		return
	case slWa:
		s.Wa = Measured[float64]{Value: v}
		return
	case slHaloOverdensity:
		s.HaloOverdensity = v
		return
	case slCPivot:
		s.ConcentrationRelation.PivotMassMsunPerH = v
		return
	case slCScatter:
		s.ConcentrationRelation.ScatterLog10C, s.ConcentrationRelation.HasScatterLog10C = v, true
		return
	case slParameters, slHaloReference, slConcentration, slCA, slCB, slCD, slCA0, slCAInf, slCK, slCP, slCB0, slCB1, slMultiplicity, slMA, slMSlope, slMB, slMC, slMZ0, slMZ1, slMZ2, slMZ3:
		// The fallback below handles these values.
	}

	s.putMultiplicity(sl, v)
}

func (s *Settings) putMultiplicity(sl slot, v float64) {
	m := &s.MultiplicityFunction
	switch sl {
	case slMA:
		m.AAmp = v
	case slMSlope:
		m.ASlope = v
	case slMB:
		m.BScale = v
	case slMC:
		m.CCut = v
	case slMZ0:
		m.ZExponents[0] = v
	case slMZ1:
		m.ZExponents[1] = v
	case slMZ2:
		m.ZExponents[2] = v
	case slMZ3:
		m.ZExponents[3] = v
	case slParameters, slH0, slOm0, slObH2, slNs, slSigma8, slTCMB0, slNEff, slIncludeRadiation, slW0, slWa, slHaloOverdensity, slHaloReference, slConcentration, slCA, slCB, slCD, slCA0, slCAInf, slCK, slCP, slCB0, slCB1, slCPivot, slCScatter, slMultiplicity:
		// The fallback below handles these values.
	}
}

func (s *Settings) putSD(sl slot, sd float64) (ConfigErrorKind, bool) {
	p := &s.Parameters
	f := &s.ConcentrationRelation.Form
	if !f.LogLinear {
		switch sl {
		case slCA:
			f.A.StdDev, f.A.HasStdDev = sd, true
			return 0, true
		case slCB:
			f.B.StdDev, f.B.HasStdDev = sd, true
			return 0, true
		case slCD:
			f.D.StdDev, f.D.HasStdDev = sd, true
			return 0, true
		case slParameters, slH0, slOm0, slObH2, slNs, slSigma8, slTCMB0, slNEff, slIncludeRadiation, slW0, slWa, slHaloOverdensity, slHaloReference, slConcentration, slCA0, slCAInf, slCK, slCP, slCB0, slCB1, slCPivot, slCScatter, slMultiplicity, slMA, slMSlope, slMB, slMC, slMZ0, slMZ1, slMZ2, slMZ3:
			// the other slots are handled after the switch
		}
	}
	switch {
	case sl == slH0:
		withSD(&p.H0, sd)
	case sl == slOm0:
		withSD(&p.Om0, sd)
	case sl == slObH2:
		withSD(&p.ObH2, sd)
	case sl == slNs:
		withSD(&p.NS, sd)
	case sl == slSigma8:
		withSD(&p.Sigma8, sd)
	case sl == slTCMB0 && p.HasTCMB0:
		s.TCMB0SD = sd
	case sl == slNEff && p.HasNEff:
		s.NEffSD = sd
	case sl == slW0:
		if math.IsInf(sd, 0) {
			return ConfigNegativeStdDev, false
		}
		s.W0.StdDev = sd
	case sl == slWa:
		if math.IsInf(sd, 0) {
			return ConfigNegativeStdDev, false
		}
		s.Wa.StdDev = sd
	default:
		return ConfigUnknownKey, false
	}
	return 0, true
}

func (s *Settings) selectNamed(sl slot, name string) (ConfigErrorKind, bool) {
	switch sl {
	case slParameters:
		set, err := LookupCosmologySet(name)
		if err != nil {
			return ConfigUnknownSet, false
		}
		s.Parameters, s.TCMB0SD, s.NEffSD = set, 0, 0
		return 0, true
	case slHaloReference:
		switch name {
		case "critical":
			s.HaloReference = HaloReferenceCritical
		case "mean":
			s.HaloReference = HaloReferenceMean
		case "virial_bn98":
			s.HaloReference = HaloReferenceVirialBn98
		default:
			return ConfigUnknownSet, false
		}
		return 0, true
	case slConcentration:
		r, ok := LookupConcentrationRelation(name)
		if !ok {
			return ConfigUnknownSet, false
		}
		s.ConcentrationRelation = r
		return 0, true
	case slH0, slOm0, slObH2, slNs, slSigma8, slTCMB0, slNEff, slIncludeRadiation, slW0, slWa, slHaloOverdensity, slCA, slCB, slCD, slCA0, slCAInf, slCK, slCP, slCB0, slCB1, slCPivot, slCScatter, slMultiplicity, slMA, slMSlope, slMB, slMC, slMZ0, slMZ1, slMZ2, slMZ3:
		// The fallback below handles these values.
	}

	m, ok := LookupMultiplicitySet(name)
	if !ok {
		return ConfigUnknownSet, false
	}
	s.MultiplicityFunction = m
	return 0, true
}

func checkRange(k *settingsKey, v float64) (ConfigErrorKind, bool) {
	if math.IsInf(v, 0) || math.IsNaN(v) {
		return ConfigBadNumber, false
	}
	loOK := v >= k.lo
	if k.loOpen {
		loOK = v > k.lo
	}
	flagOK := k.slot != slIncludeRadiation || v == 0 && !math.Signbit(v) || v == 1
	if loOK && v <= k.hi && flagOK {
		return 0, true
	}
	return ConfigOutOfRange, false
}

func (s *Settings) applyOne(k *settingsKey, isSD bool, val string) (ConfigErrorKind, bool) {
	if isSelect(k.slot) {
		return s.selectNamed(k.slot, val)
	}
	v, ok := parseNum(val)
	if !ok {
		return ConfigBadNumber, false
	}
	if !s.accepts(k.slot) {
		return ConfigUnknownKey, false
	}
	if isSD {
		if v < 0 {
			return ConfigNegativeStdDev, false
		}
		return s.putSD(k.slot, v)
	}
	if kind, ok := checkRange(k, v); !ok {
		return kind, false
	}
	s.putValue(k.slot, v)
	return 0, true
}

func cfgErr(k ConfigErrorKind) *ConfigError { return &ConfigError{Kind: k} }

// Get returns the number of a numeric key, or the index (0, 1, 2) of halo_reference. A key with
// _sd gives the standard deviation. The set fields have no number. It returns a *ConfigError
// with UnknownKey for a key with no value now, and NotSupported for a set field.
func (s *Settings) Get(key string) (float64, error) {
	k, sd, ok := lookupKey(key)
	if !ok {
		return 0, cfgErr(ConfigUnknownKey)
	}
	if k.slot == slParameters || k.slot == slConcentration || k.slot == slMultiplicity {
		return 0, cfgErr(ConfigNotSupported)
	}
	var v float64
	if sd {
		v, ok = s.sdOf(k.slot)
	} else {
		v, ok = s.valueOf(k.slot)
	}
	if !ok {
		return 0, cfgErr(ConfigUnknownKey)
	}
	return v, nil
}

// Set sets a numeric key (key_sd sets its standard deviation). A value makes the standard
// deviation 0. The settings stay unchanged on an error.
func (s *Settings) Set(key string, value float64) error {
	k, sd, ok := lookupKey(key)
	if !ok {
		return cfgErr(ConfigUnknownKey)
	}
	if isSelect(k.slot) {
		return cfgErr(ConfigNotSupported)
	}
	if math.IsInf(value, 0) || math.IsNaN(value) {
		return cfgErr(ConfigBadNumber)
	}
	w := *s
	if !w.accepts(k.slot) {
		return cfgErr(ConfigUnknownKey)
	}
	if sd {
		if value < 0 {
			return cfgErr(ConfigNegativeStdDev)
		}
		if kind, ok := w.putSD(k.slot, value); !ok {
			return cfgErr(kind)
		}
	} else {
		if kind, ok := checkRange(k, value); !ok {
			return cfgErr(kind)
		}
		w.putValue(k.slot, value)
	}
	*s = w
	return nil
}

// SetWithSD sets a numeric key and its standard deviation together. The key must
// support an uncertainty. The settings stay unchanged if either update fails.
func (s *Settings) SetWithSD(key string, value, stdDev float64) error {
	w := *s
	if err := w.Set(key, value); err != nil {
		return err
	}
	if err := w.Set(key+"_sd", stdDev); err != nil {
		return err
	}
	*s = w
	return nil
}

// SetFraction sets a numeric key to the fraction num/den.
func (s *Settings) SetFraction(key string, num, den int64) error {
	if v, ok := Fraction(num, den); ok {
		return s.Set(key, v)
	}
	if _, _, ok := lookupKey(key); !ok {
		return cfgErr(ConfigUnknownKey)
	}
	return cfgErr(ConfigBadNumber)
}

// SetNamed selects a named set or choice: parameters, concentration_relation,
// multiplicity_function or halo_reference.
func (s *Settings) SetNamed(key, name string) error {
	k, sd, ok := lookupKey(key)
	if !ok || sd || !isSelect(k.slot) {
		return cfgErr(ConfigUnknownKey)
	}
	if kind, ok := s.selectNamed(k.slot, name); !ok {
		return cfgErr(kind)
	}
	return nil
}

// Validate checks every value against its range. It returns a *ConfigError with line 0.
func (s *Settings) Validate() error {
	for i := range settingsKeys {
		k := &settingsKeys[i]
		if isSelect(k.slot) {
			continue
		}
		if v, ok := s.valueOf(k.slot); ok {
			if kind, ok := checkRange(k, v); !ok {
				return cfgErr(kind)
			}
		}
		if sd, ok := s.sdOf(k.slot); ok && (math.IsInf(sd, 0) || math.IsNaN(sd) || sd < 0) {
			return cfgErr(ConfigNegativeStdDev)
		}
	}
	return nil
}

// KeyDoc is the documentation of one key, from SettingsInfo.
type KeyDoc struct {
	Key, Unit, Citation, Locator, Text string
	Default                            float64
	HasDefault                         bool
	DefaultName                        string
	Min                                float64
	MinOpen                            bool
	Max                                float64
}

// SettingsInfo returns the documentation of each key: unit, citation, locator, default, range
// and a line of text.
func SettingsInfo() []KeyDoc {
	d := DefaultSettings()
	out := make([]KeyDoc, 0, len(settingsKeys))
	for i := range settingsKeys {
		k := &settingsKeys[i]
		doc := KeyDoc{Key: k.name, Unit: k.unit, Citation: k.cite, Locator: k.loc, Text: k.text, Min: k.lo, MinOpen: k.loOpen, Max: k.hi}
		if !isSelect(k.slot) {
			doc.Default, doc.HasDefault = d.valueOf(k.slot)
		}
		if name, ok := d.nameOf(k.slot); ok {
			doc.DefaultName = name
		}
		out = append(out, doc)
	}
	return out
}

func (s *Settings) nameOf(sl slot) (string, bool) {
	switch sl {
	case slParameters:
		return s.Parameters.Key, true
	case slHaloReference:
		return s.HaloReference.Name(), true
	case slConcentration:
		return s.ConcentrationRelation.Key, true
	case slMultiplicity:
		return s.MultiplicityFunction.Key, true
	case slH0, slOm0, slObH2, slNs, slSigma8, slTCMB0, slNEff, slIncludeRadiation, slW0, slWa, slHaloOverdensity, slCA, slCB, slCD, slCA0, slCAInf, slCK, slCP, slCB0, slCB1, slCPivot, slCScatter, slMA, slMSlope, slMB, slMC, slMZ0, slMZ1, slMZ2, slMZ3:
		// the other slots are handled after the switch
	}
	return "", false
}

func (s *Settings) citeKey(name string) string {
	switch {
	case strings.HasPrefix(name, "parameters"):
		return s.Parameters.Key
	case strings.HasPrefix(name, "concentration_relation"):
		return s.ConcentrationRelation.Key
	case strings.HasPrefix(name, "multiplicity_function"):
		return s.MultiplicityFunction.Key
	}
	return "library_choice"
}

func (s *Settings) applyText(text string, env bool) (int, error) {
	work := *s
	if e := scanText(text, env, 0, func(e *entry) *ConfigError {
		if e.header {
			return nil
		}
		k, ce := fullKey(text, e)
		if ce != nil {
			return ce
		}
		dup := false
		if ce := scanText(text, env, e.line, func(p *entry) *ConfigError {
			if !p.header {
				if k2, ce := fullKey(text, p); ce == nil && k2 == k {
					dup = true
				}
			}
			return nil
		}); ce != nil {
			return ce
		}
		if dup {
			return cerr(ConfigDuplicateKey, e.line, e.ks, e.ke)
		}
		return nil
	}); e != nil {
		return 0, e
	}
	count := 0
	for phase := 1; phase <= 3; phase++ {
		if e := scanText(text, env, 0, func(e *entry) *ConfigError {
			if e.header {
				return nil
			}
			name, ce := fullKey(text, e)
			if ce != nil {
				return ce
			}
			k, sd, ok := lookupKey(name)
			if !ok {
				return cerr(ConfigUnknownKey, e.line, e.ks, e.ke)
			}
			p := 2
			if isSelect(k.slot) {
				p = 1
			} else if sd {
				p = 3
			}
			if p != phase {
				return nil
			}
			if kind, ok := work.applyOne(k, sd, text[e.vs:e.ve]); !ok {
				if kind == ConfigUnknownKey {
					return cerr(kind, e.line, e.ks, e.ke)
				}
				return cerr(kind, e.line, e.vs, e.ve)
			}
			count++
			return nil
		}); e != nil {
			return 0, e
		}
	}
	*s = work
	return count, nil
}

// ApplyYAML applies the section cosmo of .yml text and returns the number of key: value lines
// applied. Nothing changes on an error; the error is a *ConfigError.
func (s *Settings) ApplyYAML(text string) (int, error) { return s.applyText(text, false) }

// ApplyEnvText applies the text of a .env file. Lines whose name does not start with
// RICEMATH_COSMO_ are ignored. Nothing changes on an error.
func (s *Settings) ApplyEnvText(text string) (int, error) { return s.applyText(text, true) }

// ApplyEnvVar applies one environment variable; false when the name is not for this library.
func (s *Settings) ApplyEnvVar(name, value string) (bool, error) {
	rest, ok := strings.CutPrefix(name, envPrefix)
	if !ok {
		return false, nil
	}
	key, ok := envKey([]byte(rest))
	if !ok {
		return false, cfgErr(ConfigUnknownKey)
	}
	k, sd, ok := lookupKey(key)
	if !ok {
		return false, cfgErr(ConfigUnknownKey)
	}
	w := *s
	if kind, ok := w.applyOne(k, sd, strings.TrimSpace(value)); !ok {
		return false, cfgErr(kind)
	}
	*s = w
	return true, nil
}

// SettingsFromYAML returns the defaults with the section cosmo of the text applied.
func SettingsFromYAML(text string) (Settings, error) {
	s := DefaultSettings()
	if _, err := s.ApplyYAML(text); err != nil {
		return Settings{}, err
	}
	return s, nil
}

// SettingsFromEnvText returns the defaults with the text of a .env file applied.
func SettingsFromEnvText(text string) (Settings, error) {
	s := DefaultSettings()
	if _, err := s.ApplyEnvText(text); err != nil {
		return Settings{}, err
	}
	return s, nil
}

// YAML returns the full settings as config text: the section cosmo, each line with a citation
// key. SettingsFromYAML of the text gives the same settings.
func (s *Settings) YAML() string {
	var sb strings.Builder
	sb.WriteString("cosmo:\n")
	for i := range settingsKeys {
		k := &settingsKeys[i]
		cite := s.citeKey(k.name)
		bare, nested := k.name, false
		if _, b, ok := strings.Cut(k.name, "."); ok {
			bare, nested = b, true
		}
		ind := "  "
		if nested {
			ind = "    "
		}
		if n, ok := s.nameOf(k.slot); ok {
			if isSelect(k.slot) && k.slot != slHaloReference {
				sb.WriteString("  " + k.name + ":   # " + cite + "\n")
				sb.WriteString("    set: " + n + "   # " + cite + "\n")
			} else {
				sb.WriteString("  " + k.name + ": " + n + "   # " + cite + "\n")
			}
			continue
		}
		if !s.accepts(k.slot) {
			continue
		}
		v, ok := s.valueOf(k.slot)
		if !ok {
			continue
		}
		sd, hasSD := s.sdOf(k.slot)
		exactSD := !hasSD || sd == 0 || !k.sd
		if p, q, ok := fractionText(v); ok && exactSD {
			sb.WriteString(ind + bare + ": " + strconv.FormatInt(p, 10) + "/" + strconv.FormatInt(q, 10) + "   # " + cite + "\n")
		} else {
			sb.WriteString(ind + bare + ": " + strconv.FormatFloat(v, 'f', -1, 64) + "   # " + cite + "\n")
		}
		if hasSD && sd != 0 && k.sd {
			sb.WriteString(ind + bare + "_sd: " + strconv.FormatFloat(sd, 'f', -1, 64) + "   # " + cite + "\n")
		}
	}
	return sb.String()
}

// Fingerprint returns FNV-1a (64 bit) of the bytes of YAML. It identifies a set of settings in
// a paper or a log. It is not a security hash.
func (s *Settings) Fingerprint() uint64 {
	h := uint64(0xcbf29ce484222325)
	for _, b := range []byte(s.YAML()) {
		h ^= uint64(b)
		h *= 0x100000001b3
	}
	return h
}

func (s *Settings) radiation() (Radiation[float64], error) {
	if !s.IncludeRadiation {
		return NoRadiation[float64](), nil
	}
	if r, ok := s.Parameters.Radiation(); ok {
		return r, nil
	}
	return Radiation[float64]{}, &NoValueError{Reason: "the set has no t_cmb0 or n_eff: set parameters.t_cmb0 and parameters.n_eff, or include_radiation: 0"}
}

func darkEnergyOf[T Float](w0, wa T) DarkEnergy[T] {
	if wa == 0 {
		if w0 == -1 {
			return Lambda[T]()
		}
		return ConstantW(w0)
	}
	return W0Wa(w0, wa)
}

// SettingsCosmology returns the Cosmology of the settings: a flat model.
func SettingsCosmology(s *Settings) (Cosmology[float64], error) {
	r, err := s.radiation()
	if err != nil {
		return Cosmology[float64]{}, err
	}
	return Flat(s.Parameters.H0.Value, s.Parameters.Om0.Value, darkEnergyOf(s.W0.Value, s.Wa.Value), r)
}

// SettingsMeasuredCosmology returns the same model as a MeasuredCosmology, with the standard
// deviations of h0, om0, t_cmb0, n_eff, w0 and wa. Correlated parameters are treated as
// independent.
func SettingsMeasuredCosmology(s *Settings) (*MeasuredCosmology[float64], error) {
	r, err := s.radiation()
	if err != nil {
		return nil, err
	}
	tsd, nsd := 0.0, 0.0
	if s.IncludeRadiation {
		tsd, nsd = s.TCMB0SD, s.NEffSD
	}
	p := &s.Parameters
	var de MeasuredDarkEnergy[float64]
	switch darkEnergyOf(s.W0.Value, s.Wa.Value).Kind {
	case DarkEnergyConstantW:
		de = MeasuredDarkEnergy[float64]{Kind: DarkEnergyConstantW, W: s.W0}
	case DarkEnergyW0Wa:
		de = MeasuredDarkEnergy[float64]{Kind: DarkEnergyW0Wa, W0: s.W0, Wa: s.Wa}
	case DarkEnergyLambda:
		de = MeasuredDarkEnergy[float64]{Kind: DarkEnergyLambda}
	default:
		de = MeasuredDarkEnergy[float64]{Kind: DarkEnergyLambda}
	}
	return FlatMeasuredCosmology(
		Measured[float64]{Value: p.H0.Value, StdDev: setNumberSD(p.H0)},
		Measured[float64]{Value: p.Om0.Value, StdDev: setNumberSD(p.Om0)},
		de,
		MeasuredRadiation[float64]{TCMB0: Measured[float64]{Value: r.TCMB0, StdDev: tsd}, NEff: Measured[float64]{Value: r.NEff, StdDev: nsd}},
	)
}

func withCosmology(s *Settings, f func(*Cosmology[float64]) (float64, error)) (float64, error) {
	c, err := SettingsCosmology(s)
	if err != nil {
		return 0, err
	}
	return f(&c)
}

// ComovingDistanceWith is ComovingDistance for the model of the settings, in Mpc.
func ComovingDistanceWith(s *Settings, z float64) (float64, error) {
	return withCosmology(s, func(c *Cosmology[float64]) (float64, error) { return ComovingDistance(c, z) })
}

// LuminosityDistanceWith is LuminosityDistance for the model of the settings, in Mpc.
func LuminosityDistanceWith(s *Settings, z float64) (float64, error) {
	return withCosmology(s, func(c *Cosmology[float64]) (float64, error) { return LuminosityDistance(c, z) })
}

// AngularDiameterDistanceWith is AngularDiameterDistance for the model of the settings, in Mpc.
func AngularDiameterDistanceWith(s *Settings, z float64) (float64, error) {
	return withCosmology(s, func(c *Cosmology[float64]) (float64, error) { return AngularDiameterDistance(c, z) })
}

// DistanceModulusWith is DistanceModulus for the model of the settings, in mag.
func DistanceModulusWith(s *Settings, z float64) (float64, error) {
	return withCosmology(s, func(c *Cosmology[float64]) (float64, error) { return DistanceModulus(c, z) })
}

// LookbackTimeWith is LookbackTime for the model of the settings, in Gyr.
func LookbackTimeWith(s *Settings, z float64) (float64, error) {
	return withCosmology(s, func(c *Cosmology[float64]) (float64, error) { return LookbackTime(c, z) })
}

// AgeWith is Age for the model of the settings, in Gyr.
func AgeWith(s *Settings, z float64) (float64, error) {
	return withCosmology(s, func(c *Cosmology[float64]) (float64, error) { return Age(c, z) })
}

// ProperKpcPerArcsecWith is ProperKpcPerArcsec for the model of the settings.
func ProperKpcPerArcsecWith(s *Settings, z float64) (float64, error) {
	return withCosmology(s, func(c *Cosmology[float64]) (float64, error) { return ProperKpcPerArcsec(c, z) })
}

// LuminosityErgSWith is LuminosityErgS for the model of the settings.
func LuminosityErgSWith(s *Settings, z, fluxErgSCm2 float64) (float64, error) {
	return withCosmology(s, func(c *Cosmology[float64]) (float64, error) { return LuminosityErgS(c, z, fluxErgSCm2) })
}

func (s *Settings) overdensity(c *Cosmology[float64], z float64) (float64, error) {
	switch s.HaloReference {
	case HaloReferenceMean:
		om, err := OmegaMatter(c, z)
		if err != nil {
			return 0, err
		}
		return s.HaloOverdensity * om, nil
	case HaloReferenceVirialBn98:
		return VirialOverdensityBn98(c, z)
	case HaloReferenceCritical:
		return s.HaloOverdensity, nil
	default:
		// the other slots are handled after the switch
	}
	return s.HaloOverdensity, nil
}

// HaloRadiusKpcWith is HaloRadiusKpc with the overdensity of the settings, mass in solar masses.
func HaloRadiusKpcWith(s *Settings, z, massMsun float64) (float64, error) {
	return withCosmology(s, func(c *Cosmology[float64]) (float64, error) {
		d, err := s.overdensity(c, z)
		if err != nil {
			return 0, err
		}
		return HaloRadiusKpc(c, z, massMsun, d)
	})
}

// HaloMassMsunWith is HaloMassMsun with the overdensity of the settings, radius in kpc.
func HaloMassMsunWith(s *Settings, z, radiusKpc float64) (float64, error) {
	return withCosmology(s, func(c *Cosmology[float64]) (float64, error) {
		d, err := s.overdensity(c, z)
		if err != nil {
			return 0, err
		}
		return HaloMassMsun(c, z, radiusKpc, d)
	})
}

// HaloConcentrationWith is HaloConcentration of the selected relation; the mass is in solar
// masses and is multiplied by h0/100. It returns an InvalidInputError when the definition of
// the relation differs from halo_overdensity and halo_reference.
func HaloConcentrationWith(s *Settings, massMsun, z float64) (float64, error) {
	def := s.ConcentrationRelation.Definition
	same := false
	switch {
	case def.Kind == HaloCritical && s.HaloReference == HaloReferenceCritical,
		def.Kind == HaloMean && s.HaloReference == HaloReferenceMean:
		same = math.Float64bits(def.Delta) == math.Float64bits(s.HaloOverdensity)
	case def.Kind == HaloVirialBn98 && s.HaloReference == HaloReferenceVirialBn98:
		same = true
	}
	if !same {
		return 0, &InvalidInputError{Name: "concentration_relation", Reason: "its definition differs from halo_overdensity and halo_reference"}
	}
	return HaloConcentration(s.ConcentrationRelation, massMsun*s.Parameters.H0.Value/100.0, z)
}

// HaloMultiplicityWith is HaloMultiplicity of the selected multiplicity function.
func HaloMultiplicityWith(s *Settings, sigma, z float64) (float64, error) {
	return HaloMultiplicity(s.MultiplicityFunction, sigma, z)
}

// SettingsFromFile reads a .yml file by its name and returns the defaults with its section
// cosmo applied. Nothing is read when the package starts: the program calls this itself.
func SettingsFromFile(path string) (Settings, error) {
	text, err := readTextFile(path)
	if err != nil {
		return Settings{}, err
	}
	return SettingsFromYAML(text)
}

// SettingsFromEnv returns the defaults with the RICEMATH_COSMO_* variables of the environment
// applied. Nothing is read when the package starts: the program calls this itself.
func SettingsFromEnv() (Settings, error) {
	s := DefaultSettings()
	for _, kv := range environ() {
		name, value, _ := strings.Cut(kv, "=")
		if _, err := s.ApplyEnvVar(name, value); err != nil {
			return Settings{}, err
		}
	}
	return s, nil
}
