package cosmo

// HaloDefinitionKind says how a halo overdensity is measured.
type HaloDefinitionKind int

// The kinds of halo definition.
const (
	// HaloCritical is a multiple of the critical density.
	HaloCritical HaloDefinitionKind = iota
	// HaloMean is a multiple of the mean matter density.
	HaloMean
	// HaloVirialBn98 is the virial overdensity of Bryan and Norman (1998).
	HaloVirialBn98
)

// HaloDefinition is the overdensity definition of a relation. Delta is the multiple for
// HaloCritical and HaloMean and is zero for HaloVirialBn98.
type HaloDefinition struct {
	Kind  HaloDefinitionKind
	Delta float64
}

// Coefficient is a fit coefficient with an optional standard deviation.
type Coefficient struct {
	Value     float64
	StdDev    float64
	HasStdDev bool
}

// ConcentrationForm is the formula of a concentration relation: the power law
// a (M/pivot)^b (1+z)^d, or the log-linear form of Dutton and Maccio (2014).
type ConcentrationForm struct {
	LogLinear bool
	// The power law: A, B, D.
	A, B, D Coefficient
	// The log-linear form.
	A0, AInf, K, P, B0, B1 float64
}

// ConcentrationRelation is a named concentration-mass relation.
type ConcentrationRelation struct {
	Key               string
	Citation          string
	Form              ConcentrationForm
	PivotMassMsunPerH float64
	ZRange            [2]float64 // valid when HasZRange
	HasZRange         bool
	Definition        HaloDefinition
	ScatterLog10C     float64 // valid when HasScatterLog10C
	HasScatterLog10C  bool
}

// MultiplicitySet is a named set of coefficients of a halo multiplicity function.
type MultiplicitySet struct {
	Key        string
	Citation   string
	AAmp       float64
	ASlope     float64
	BScale     float64
	CCut       float64
	ZExponents [4]float64
	ZRange     [2]float64 // valid when HasZRange
	HasZRange  bool
	Definition HaloDefinition
}

func coef(value, sd float64) Coefficient {
	return Coefficient{Value: value, StdDev: sd, HasStdDev: true}
}

var (
	duffy2008 = ConcentrationRelation{
		Key:      "duffy2008_200c_full_z0_2",
		Citation: "Duffy, Schaye, Kay & Dalla Vecchia 2008, MNRAS 390, L64, arXiv:0804.2486, Table 1",
		Form: ConcentrationForm{
			A: coef(5.71, 0.12),    // cited: Duffy et al. 2008, Table 1, row F, A200 block
			B: coef(-0.084, 0.006), // cited: Duffy et al. 2008, Table 1, row F, A200 block
			D: coef(-0.47, 0.04),   // cited: Duffy et al. 2008, Table 1, row F, A200 block
		},
		PivotMassMsunPerH: 2.0e12,
		ZRange:            [2]float64{0.0, 2.0},
		HasZRange:         true,
		Definition:        HaloDefinition{Kind: HaloCritical, Delta: 200.0},
		ScatterLog10C:     0.15, // cited: Duffy et al. 2008, Table 1, row F, A200 block
		HasScatterLog10C:  true,
	}
	duttonMaccio200c = ConcentrationRelation{
		Key:      "duttonmaccio2014_nfw_200c",
		Citation: "Dutton & Maccio 2014, MNRAS 441, 3359, arXiv:1402.7073, Eqs. 8, 10, 11",
		Form: ConcentrationForm{
			LogLinear: true,
			A0:        0.905,  // cited: Dutton & Maccio 2014, Eqs. 8, 10, 11
			AInf:      0.520,  // cited: Dutton & Maccio 2014, Eqs. 8, 10, 11
			K:         0.617,  // cited: Dutton & Maccio 2014, Eqs. 8, 10, 11
			P:         1.21,   // cited: Dutton & Maccio 2014, Eqs. 8, 10, 11
			B0:        -0.101, // cited: Dutton & Maccio 2014, Eqs. 8, 10, 11
			B1:        0.026,  // cited: Dutton & Maccio 2014, Eqs. 8, 10, 11
		},
		PivotMassMsunPerH: 1.0e12,
		Definition:        HaloDefinition{Kind: HaloCritical, Delta: 200.0},
	}
	duttonMaccioVir = ConcentrationRelation{
		Key:      "duttonmaccio2014_nfw_vir",
		Citation: "Dutton & Maccio 2014, MNRAS 441, 3359, arXiv:1402.7073, Eqs. 9, 12, 13",
		Form: ConcentrationForm{
			LogLinear: true,
			A0:        1.025,  // cited: Dutton & Maccio 2014, Eqs. 9, 12, 13
			AInf:      0.537,  // cited: Dutton & Maccio 2014, Eqs. 9, 12, 13
			K:         0.718,  // cited: Dutton & Maccio 2014, Eqs. 9, 12, 13
			P:         1.08,   // cited: Dutton & Maccio 2014, Eqs. 9, 12, 13
			B0:        -0.097, // cited: Dutton & Maccio 2014, Eqs. 9, 12, 13
			B1:        0.024,  // cited: Dutton & Maccio 2014, Eqs. 9, 12, 13
		},
		PivotMassMsunPerH: 1.0e12,
		Definition:        HaloDefinition{Kind: HaloVirialBn98},
	}
	tinker2008 = MultiplicitySet{
		Key:      "tinker2008_table2_delta200",
		Citation: "Tinker et al. 2008, ApJ 688, 709, arXiv:0803.2706, Table 2 and Eqs. 2, 3, 5-8",
		AAmp:     0.186, // cited: Tinker et al. 2008, Table 2 row 200
		ASlope:   1.47,  // cited: Tinker et al. 2008, Table 2 row 200
		BScale:   2.57,  // cited: Tinker et al. 2008, Table 2 row 200
		CCut:     1.19,  // cited: Tinker et al. 2008, Table 2 row 200
		ZExponents: [4]float64{
			-0.14, // cited: Tinker et al. 2008, Eqs. 5-8
			-0.06, // cited: Tinker et al. 2008, Eqs. 5-8
			-0.010_675_628_652_295_906,
			0.0,
		},
		ZRange:     [2]float64{0.0, 2.5},
		HasZRange:  true,
		Definition: HaloDefinition{Kind: HaloMean, Delta: 200.0},
	}
)

// ConcentrationRelationKeys returns the keys of the concentration relations.
func ConcentrationRelationKeys() []string {
	return []string{duffy2008.Key, duttonMaccio200c.Key, duttonMaccioVir.Key}
}

// LookupConcentrationRelation returns the relation with the key, and false if there is none.
func LookupConcentrationRelation(key string) (ConcentrationRelation, bool) {
	rels := [...]ConcentrationRelation{duffy2008, duttonMaccio200c, duttonMaccioVir}
	for i := range rels {
		if rels[i].Key == key {
			return rels[i], true
		}
	}
	return ConcentrationRelation{}, false
}

// MultiplicitySetKeys returns the keys of the multiplicity sets.
func MultiplicitySetKeys() []string { return []string{tinker2008.Key} }

// LookupMultiplicitySet returns the set with the key, and false if there is none.
func LookupMultiplicitySet(key string) (MultiplicitySet, bool) {
	if key == tinker2008.Key {
		return tinker2008, true
	}
	return MultiplicitySet{}, false
}

// HaloConcentration returns the concentration of a halo of mass_msun_per_h (in solar
// masses per h) at redshift z, by the relation.
func HaloConcentration[T Float](r ConcentrationRelation, massMsunPerH, z T) (T, error) {
	if !isFinite(massMsunPerH) || massMsunPerH <= 0 {
		return 0, &InvalidInputError{Name: "mass_msun_per_h", Reason: "must be finite and above 0"}
	}
	if !isFinite(z) || z < 0 {
		return 0, &InvalidInputError{Name: "z", Reason: "must be finite and at least 0"}
	}
	ratio := massMsunPerH / fromF64[T](r.PivotMassMsunPerH)
	opz := 1 + z
	var c T
	if !r.Form.LogLinear {
		f := r.Form
		c = T(T(fromF64[T](f.A.Value)*powf(ratio, fromF64[T](f.B.Value))) * powf(opz, fromF64[T](f.D.Value)))
	} else {
		f := r.Form
		aZ := fromF64[T](f.AInf) + T(fromF64[T](f.A0-f.AInf)*exp(-T(fromF64[T](f.K)*powf(z, fromF64[T](f.P)))))
		bZ := fromF64[T](f.B0) + T(fromF64[T](f.B1)*z)
		c = powf(fromF64[T](10.0), aZ+T(bZ*log10(ratio)))
	}
	if !isFinite(c) {
		return 0, &NoValueError{Reason: "the concentration is not finite"}
	}
	return c, nil
}

// HaloMultiplicity returns the multiplicity function f(sigma) at redshift z for the set.
func HaloMultiplicity[T Float](s MultiplicitySet, sigma, z T) (T, error) {
	if !isFinite(sigma) || sigma <= 0 {
		return 0, &InvalidInputError{Name: "sigma", Reason: "must be finite and above 0"}
	}
	if !isFinite(z) || z < 0 {
		return 0, &InvalidInputError{Name: "z", Reason: "must be finite and at least 0"}
	}
	opz := 1 + z
	at := func(v, e float64) T { return T(fromF64[T](v) * powf(opz, fromF64[T](e))) }
	amp := at(s.AAmp, s.ZExponents[0])
	slope := at(s.ASlope, s.ZExponents[1])
	scale := at(s.BScale, s.ZExponents[2])
	cut := at(s.CCut, s.ZExponents[3])
	arg := cut / T(sigma*sigma)
	if arg > fromF64[T](800.0) {
		return 0, nil
	}
	shape := powf(sigma/scale, -slope) + 1
	f := T(T(amp*shape) * exp(-arg))
	if !isFinite(f) {
		return 0, &NoValueError{Reason: "the multiplicity is not finite"}
	}
	return f, nil
}
