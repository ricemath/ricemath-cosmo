package cosmo

import "math"

// fnKind selects the function that propagate differentiates, as Function in src/uncertain.rs.
type fnKind int

const (
	fnMatter fnKind = iota
	fnDarkEnergy
	fnPhoton
	fnNeutrino
	fnCurvature
	fnCritical
	fnScale
	fnW
	fnGrowth
	fnRate
	fnComoving
	fnLuminosity
	fnAngular
	fnE
	fnInvE
	fnHubble
	fnDistanceModulus
	fnProperKpc
	fnComovingKpc
	fnLookback
	fnAge
	fnInvComoving
	fnInvLuminosity
	fnInvDistanceModulus
	fnInvLookback
	fnInvAge
	fnTransverse
	fnHorizon
	fnVolume
	fnDifferentialVolume
)

func (k fnKind) isInverse() bool { return k >= fnInvComoving && k <= fnInvAge }

func (k fnKind) forward() fnKind {
	switch k { //nolint:exhaustive // other kinds use the default branch
	case fnInvComoving:
		return fnComoving
	case fnInvLuminosity:
		return fnLuminosity
	case fnInvDistanceModulus:
		return fnDistanceModulus
	case fnInvLookback:
		return fnLookback
	case fnInvAge:
		return fnAge
	}
	return k
}

func (k fnKind) usesCurvature() bool {
	switch k.forward() { //nolint:exhaustive // other kinds use the default branch
	case fnLuminosity, fnTransverse, fnVolume, fnDifferentialVolume, fnAngular, fnDistanceModulus, fnProperKpc, fnComovingKpc:
		return true
	}
	return false
}

func (k fnKind) names() [8]string {
	n := coordNames
	if k.isInverse() {
		n[7] = "value"
	}
	return n
}

// coordinates returns the eight constructor coordinates of a model and a redshift.
func coordinates[T Float](c *Cosmology[T], z T) [8]T {
	w, wa := T(-1), T(0)
	switch c.darkEnergy.Kind { //nolint:exhaustive // other kinds use the default branch
	case DarkEnergyConstantW:
		w = c.darkEnergy.W
	case DarkEnergyW0Wa:
		w, wa = c.darkEnergy.W0, c.darkEnergy.Wa
	}
	return [8]T{c.h0, c.om0, c.ode0, c.radiation.TCMB0, c.radiation.NEff, w, wa, z}
}

// modelFrom builds the model of the template's shape from coordinates.
func modelFrom[T Float](tpl *Cosmology[T], v []T) (Cosmology[T], error) {
	de := Lambda[T]()
	switch tpl.darkEnergy.Kind { //nolint:exhaustive // other kinds use the default branch
	case DarkEnergyConstantW:
		de = ConstantW(v[5])
	case DarkEnergyW0Wa:
		de = W0Wa(v[5], v[6])
	}
	r := NewRadiation(v[3], v[4])
	if tpl.flat {
		return Flat(v[0], v[1], de, r)
	}
	return NewCosmology(v[0], v[1], v[2], de, r)
}

// evaluate returns the output with its gradient, and the expansion for the warnings.
func evaluate(c *Cosmology[float64], v [8]float64, kind fnKind) (dual, expansion, error) { //nolint:gocyclo,funlen // one table-driven dispatch over every function kind
	kind = kind.forward()
	m, z := newExpansion(c, v)
	one := dc(1)
	a := one.div(one.add(z))
	p := m.p(a, math.Log(a.v))
	curv := func(q dual) dual {
		if math.Abs(q.v) < 0.01 {
			term, sum := one, one
			for n := 1; n <= 10; n++ {
				term = term.mul(q).div(dc(float64((2 * n) * (2*n + 1))))
				sum = sum.add(term)
			}
			return sum
		}
		if q.v > 0 {
			t := q.sqrt()
			return t.mapd(math.Sinh(t.v), math.Cosh(t.v)).div(t)
		}
		t := q.mul(dc(-1)).sqrt()
		return t.mapd(math.Sin(t.v), math.Cos(t.v)).div(t)
	}
	volume := func(w dual) dual {
		if math.Abs(w.v) <= 4 {
			term, sum := one, one
			for n := 0; n < 40; n++ {
				term = term.mul(w).div(dc(float64((2*n + 4) * (2*n + 5))))
				sum = sum.add(term)
			}
			return sum
		}
		if w.v > 4 {
			t := w.sqrt()
			return dc(6).mul(t.mapd(math.Sinh(t.v), math.Cosh(t.v)).div(t).sub(one)).div(w)
		}
		t := w.mul(dc(-1)).sqrt()
		return dc(6).mul(t.mapd(math.Sin(t.v), math.Cos(t.v)).div(t).sub(one)).div(w)
	}
	var y dual
	var err error
	switch kind { //nolint:exhaustive // other kinds use the default branch
	case fnMatter:
		y = m.m.mul(a).div(p)
	case fnDarkEnergy:
		y = m.de.mul(m.term(a)).div(p)
	case fnPhoton:
		y = m.photon.div(p)
	case fnNeutrino:
		y = m.neutrino.div(p)
	case fnCurvature:
		y = m.k.mul(a.pow(2)).div(p)
	case fnCritical:
		y = dc(CriticalDensityKGM3PerH2).mul(m.h.pow(2)).mul(p).div(a.pow(4))
	case fnScale:
		y = m.term(a).div(a.pow(4))
	case fnW:
		y = m.w.add(m.wa.mul(one.sub(a)))
	case fnE:
		y = p.sqrt().div(a.pow(2))
	case fnGrowth, fnRate:
		var integral dual
		if integral, err = m.integral(a.sqrt(), intGrowth); err != nil {
			return dual{}, m, err
		}
		if kind == fnGrowth {
			var today dual
			if today, err = m.integral(one, intGrowth); err != nil {
				return dual{}, m, err
			}
			y = p.sqrt().mul(integral).div(a.pow(2)).div(m.p(one, 0).sqrt().mul(today))
		} else {
			dp := m.m.add(dc(2).mul(m.k).mul(a)).add(dc(4).mul(m.de).mul(a.pow(3)))
			y = a.mul(dp).div(dc(2).mul(p)).sub(dc(2)).add(a.pow(4).div(p.mul(p.sqrt()).mul(integral)))
		}
	case fnInvE:
		y = a.pow(2).div(p.sqrt())
	case fnHubble:
		y = m.h.mul(p.sqrt()).div(a.pow(2))
	case fnLookback, fnAge:
		ht := dc(HubbleTimeGyrKMSMpc).div(m.h)
		var x dual
		if kind == fnLookback {
			x, err = m.integral(one.add(z).ln(), intLookback)
		} else {
			x, err = m.integral(a.sqrt(), intAge)
		}
		y = ht.mul(x)
	case fnHorizon:
		var x dual
		x, err = m.integral(a.sqrt(), intHorizon)
		y = dc(SpeedOfLightKMS).div(m.h).mul(x)
	default:
		var chi dual
		if chi, err = m.integral(one.add(z).ln(), intDistance); err != nil {
			return dual{}, m, err
		}
		dh := dc(SpeedOfLightKMS).div(m.h)
		kpc := dc(1000 * ArcminuteRad)
		f := curv(m.k.mul(chi.pow(2)))
		switch kind { //nolint:exhaustive // other kinds use the default branch
		case fnComoving:
			y = dh.mul(chi)
		case fnTransverse:
			y = dh.mul(chi).mul(f)
		case fnVolume:
			d := dh.mul(chi)
			y = dc(4 * math.Pi / 3).mul(d).mul(d).mul(d).mul(volume(dc(4).mul(m.k).mul(chi.pow(2))))
		case fnDifferentialVolume:
			mm := dh.mul(chi.mul(f))
			y = dh.mul(mm).mul(mm).mul(a).mul(a).div(p.sqrt())
		case fnLuminosity:
			y = dh.mul(chi).mul(f).div(a)
		case fnDistanceModulus:
			y = dc(5 / math.Ln10).mul(dh.mul(chi).mul(f).div(a).ln()).add(dc(25))
		case fnProperKpc:
			y = dh.mul(chi).mul(f).mul(a).mul(kpc)
		case fnComovingKpc:
			y = dh.mul(chi).mul(f).mul(kpc)
		default:
			y = dh.mul(chi).mul(f).mul(a)
		}
	}
	return y, m, err
}

// cosmoWarning is the near_limit warning of propagate, as warnings in src/uncertain.rs.
func cosmoWarning(v, s [8]float64, l [][]float64, m *expansion, kind fnKind) (*Warning, error) {
	var w *Warning
	names := kind.names()
	for i := range v {
		if (i <= 4 || i == 7) && !(i == 7 && kind == fnInvDistanceModulus) && s[i] > 0 && v[i]-2*s[i] < 0 { //nolint:staticcheck // De Morgan form is less readable here
			w = &Warning{Kind: NearLimit, Input: names[i]}
			break
		}
	}
	if m.flat {
		d, err := deviation(m.de.g[:], s[:], l)
		if err != nil {
			return nil, err
		}
		if m.de.v-2*d < 0 {
			w = &Warning{Kind: NearLimit, Input: "om0"}
		}
	}
	if kind.usesCurvature() {
		d, err := deviation(m.k.g[:], s[:], l)
		if err != nil {
			return nil, err
		}
		if d > 0 && math.Abs(m.k.v) <= 2*d {
			w = &Warning{Kind: NearLimit, Input: "ok0"}
		}
	}
	return w, nil
}

// propagateCosmo is propagate of src/uncertain.rs. A full call keeps the gradient of exact
// inputs and does not shortcut an all-exact call.
func propagateCosmo[T Float](tpl *Cosmology[T], values, stdDev []T, corr [][]T, kind fnKind, plain func(*Cosmology[T], T) (T, error), full bool) (Propagated[T], error) { //nolint:gocyclo,funlen // one table-driven dispatch over every function kind
	var none Propagated[T]
	if len(values) != 8 || len(stdDev) != 8 {
		return none, &InvalidInputError{Name: "values", Reason: "need eight coordinates and eight standard deviations"}
	}
	s, names := toF64(stdDev), kind.names()
	for i := range s {
		if s[i] < 0 || math.IsNaN(s[i]) || math.IsInf(s[i], 0) {
			return none, &BadStdDevError{Input: names[i]}
		}
	}
	l, err := cholesky(corr, 8)
	if err != nil {
		return none, err
	}
	c, err := modelFrom(tpl, values)
	if err != nil {
		return none, err
	}
	val, err := plain(&c, values[7])
	if err != nil {
		return none, err
	}
	exact := true
	for _, x := range s {
		exact = exact && x == 0
	}
	if !full && exact {
		return Propagated[T]{Output: Uncertain[T]{Value: val}, Gradient: make([]T, 8)}, nil
	}
	vin := [8]float64(toF64(values))
	v := vin
	if kind.isInverse() {
		v[7] = float64(val)
	}
	c64 := Cosmology[float64]{h0: float64(c.h0), om0: float64(c.om0), ode0: float64(c.ode0), darkEnergy: DarkEnergy[float64]{Kind: c.darkEnergy.Kind}, flat: c.flat}
	if c.flat {
		c64.ode0 = 0
	}
	y, m, err := evaluate(&c64, v, kind)
	if err != nil {
		return none, err
	}
	if kind.isInverse() {
		fz := y.g[7]
		for i := range y.g {
			if i == 7 {
				y.g[i] = 1 / fz
			} else {
				y.g[i] = -y.g[i] / fz
			}
		}
	}
	for i, g := range y.g {
		if math.IsNaN(g) || math.IsInf(g, 0) {
			if full || s[i] > 0 {
				return none, unavailable(names[i])
			}
			y.g[i] = 0
		}
	}
	if (kind == fnGrowth || kind == fnRate) && s[3] > 0 {
		return none, unavailable("t_cmb0: growth requires no radiation")
	}
	sd, err := deviation(y.g[:], s, l)
	if err != nil {
		return none, err
	}
	w, err := cosmoWarning(vin, [8]float64(s), l, &m, kind)
	if err != nil {
		return none, err
	}
	if kind == fnInvAge {
		now, aerr := Age(&c, 0)
		if aerr != nil {
			return none, aerr
		}
		if s[7] > 0 && vin[7]+2*s[7] > float64(now) {
			w = &Warning{Kind: NearLimit, Input: "value"}
		}
	}
	return finish(val, sd, y.g[:], w)
}

// measuredU is the measured wrapper of src/uncertain.rs: independent inputs.
func measuredU[T Float](c *MeasuredCosmology[T], z Measured[T], kind fnKind, plain func(*Cosmology[T], T) (T, error)) (Uncertain[T], error) {
	s := c.stdDev
	s[7] = z.StdDev
	v := coordinates(&c.plain, z.Value)
	p, err := propagateCosmo(&c.plain, v[:], s[:], nil, kind, plain, false)
	return p.Output, err
}
