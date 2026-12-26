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

var forwardKinds = map[fnKind]fnKind{
	fnInvComoving:        fnComoving,
	fnInvLuminosity:      fnLuminosity,
	fnInvDistanceModulus: fnDistanceModulus,
	fnInvLookback:        fnLookback,
	fnInvAge:             fnAge,
}

var curvatureKinds = map[fnKind]bool{
	fnLuminosity: true, fnTransverse: true, fnVolume: true, fnDifferentialVolume: true,
	fnAngular: true, fnDistanceModulus: true, fnProperKpc: true, fnComovingKpc: true,
}

func (k fnKind) forward() fnKind {
	if f, ok := forwardKinds[k]; ok {
		return f
	}
	return k
}

func (k fnKind) usesCurvature() bool { return curvatureKinds[k.forward()] }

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
	switch c.darkEnergy.Kind {
	case DarkEnergyConstantW:
		w = c.darkEnergy.W
	case DarkEnergyW0Wa:
		w, wa = c.darkEnergy.W0, c.darkEnergy.Wa
	case DarkEnergyLambda: // the cosmological constant has w = -1 and wa = 0
	default:
	}
	return [8]T{c.h0, c.om0, c.ode0, c.radiation.TCMB0, c.radiation.NEff, w, wa, z}
}

// modelFrom builds the model of the template's shape from coordinates.
func modelFrom[T Float](tpl *Cosmology[T], v []T) (Cosmology[T], error) {
	de := Lambda[T]()
	switch tpl.darkEnergy.Kind {
	case DarkEnergyConstantW:
		de = ConstantW(v[5])
	case DarkEnergyW0Wa:
		de = W0Wa(v[5], v[6])
	case DarkEnergyLambda: // the cosmological constant is the starting value
	default:
	}
	r := NewRadiation(v[3], v[4])
	if tpl.flat {
		return Flat(v[0], v[1], de, r)
	}
	return NewCosmology(v[0], v[1], v[2], de, r)
}

// curvatureFunction is sinh(sqrt(q))/sqrt(q) continued to every sign of q.
func curvatureFunction(q dual) dual {
	one := dc(1)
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

// volumeFunction is the comoving volume factor of the curvature argument w.
func volumeFunction(w dual) dual {
	one := dc(1)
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

// evalDensity evaluates the kinds that need no integral; ok is false for any other kind.
func evalDensity(kind fnKind, m *expansion, a, p dual) (y dual, ok bool) {
	one := dc(1)
	switch kind {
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
	case fnInvE:
		y = a.pow(2).div(p.sqrt())
	case fnHubble:
		y = m.h.mul(p.sqrt()).div(a.pow(2))
	case fnGrowth, fnRate, fnComoving, fnLuminosity, fnAngular, fnDistanceModulus, fnProperKpc, fnComovingKpc,
		fnLookback, fnAge, fnInvComoving, fnInvLuminosity, fnInvDistanceModulus, fnInvLookback, fnInvAge,
		fnTransverse, fnHorizon, fnVolume, fnDifferentialVolume:
		return dual{}, false // these kinds need an integral
	default:
		return dual{}, false
	}
	return y, true
}

// evalGrowth evaluates the growth factor and the growth rate.
func evalGrowth(kind fnKind, m *expansion, a, p dual) (dual, error) {
	one := dc(1)
	integral, err := m.integral(a.sqrt(), intGrowth)
	if err != nil {
		return dual{}, err
	}
	if kind == fnGrowth {
		today, err := m.integral(one, intGrowth)
		if err != nil {
			return dual{}, err
		}
		return p.sqrt().mul(integral).div(a.pow(2)).div(m.p(one, 0).sqrt().mul(today)), nil
	}
	dp := m.m.add(dc(2).mul(m.k).mul(a)).add(dc(4).mul(m.de).mul(a.pow(3)))
	return a.mul(dp).div(dc(2).mul(p)).sub(dc(2)).add(a.pow(4).div(p.mul(p.sqrt()).mul(integral))), nil
}

// evalTime evaluates the lookback time, the age and the horizon.
func evalTime(kind fnKind, m *expansion, a, z dual) (dual, error) {
	if kind == fnHorizon {
		x, err := m.integral(a.sqrt(), intHorizon)
		return dc(SpeedOfLightKMS).div(m.h).mul(x), err
	}
	var x dual
	var err error
	if kind == fnLookback {
		x, err = m.integral(dc(1).add(z).ln(), intLookback)
	} else {
		x, err = m.integral(a.sqrt(), intAge)
	}
	return dc(HubbleTimeGyrKMSMpc).div(m.h).mul(x), err
}

// evalDistance evaluates every kind that depends on the comoving distance integral.
func evalDistance(kind fnKind, m *expansion, a, p, z dual) (dual, error) {
	chi, err := m.integral(dc(1).add(z).ln(), intDistance)
	if err != nil {
		return dual{}, err
	}
	dh := dc(SpeedOfLightKMS).div(m.h)
	kpc := dc(1000 * ArcminuteRad)
	f := curvatureFunction(m.k.mul(chi.pow(2)))
	var y dual
	switch kind {
	case fnComoving:
		y = dh.mul(chi)
	case fnTransverse:
		y = dh.mul(chi).mul(f)
	case fnVolume:
		d := dh.mul(chi)
		y = dc(4 * math.Pi / 3).mul(d).mul(d).mul(d).mul(volumeFunction(dc(4).mul(m.k).mul(chi.pow(2))))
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
	case fnAngular, fnMatter, fnDarkEnergy, fnPhoton, fnNeutrino, fnCurvature, fnCritical, fnScale, fnW,
		fnGrowth, fnRate, fnE, fnInvE, fnHubble, fnLookback, fnAge, fnInvComoving, fnInvLuminosity,
		fnInvDistanceModulus, fnInvLookback, fnInvAge, fnHorizon:
		// evaluate sends only fnAngular here; the other kinds are routed elsewhere and give the same formula
		y = dh.mul(chi).mul(f).mul(a)
	default:
		y = dh.mul(chi).mul(f).mul(a)
	}
	return y, nil
}

// evaluate returns the output with its gradient, and the expansion for the warnings.
func evaluate(c *Cosmology[float64], v [8]float64, kind fnKind) (dual, expansion, error) {
	kind = kind.forward()
	m, z := newExpansion(c, v)
	a := dc(1).div(dc(1).add(z))
	p := m.p(a, math.Log(a.v))
	if y, ok := evalDensity(kind, &m, a, p); ok {
		return y, m, nil
	}
	var y dual
	var err error
	switch kind {
	case fnGrowth, fnRate:
		y, err = evalGrowth(kind, &m, a, p)
	case fnLookback, fnAge, fnHorizon:
		y, err = evalTime(kind, &m, a, z)
	case fnComoving, fnLuminosity, fnAngular, fnDistanceModulus, fnProperKpc, fnComovingKpc, fnTransverse,
		fnVolume, fnDifferentialVolume, fnMatter, fnDarkEnergy, fnPhoton, fnNeutrino, fnCurvature, fnCritical,
		fnScale, fnW, fnE, fnInvE, fnHubble, fnInvComoving, fnInvLuminosity, fnInvDistanceModulus,
		fnInvLookback, fnInvAge:
		y, err = evalDistance(kind, &m, a, p, z)
	default:
		y, err = evalDistance(kind, &m, a, p, z)
	}
	return y, m, err
}

// cosmoWarning is the near_limit warning of propagate, as warnings in src/uncertain.rs.
func cosmoWarning(v, s [8]float64, l [][]float64, m *expansion, kind fnKind) (*Warning, error) {
	var w *Warning
	names := kind.names()
	for i := range v {
		if (i <= 4 || i == 7) && (i != 7 || kind != fnInvDistanceModulus) && s[i] > 0 && v[i]-2*s[i] < 0 {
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

// checkStdDev rejects a negative or non-finite standard deviation.
func checkStdDev(s []float64, names *[8]string) error {
	for i := range s {
		if s[i] < 0 || math.IsNaN(s[i]) || math.IsInf(s[i], 0) {
			return &BadStdDevError{Input: names[i]}
		}
	}
	return nil
}

// invertGradient turns the gradient of f(.., z) into the gradient of its inverse z(f, ..).
func invertGradient(g *[8]float64) {
	fz := g[7]
	for i := range g {
		if i == 7 {
			g[i] = 1 / fz
		} else {
			g[i] = -g[i] / fz
		}
	}
}

// cleanGradient reports a non-finite derivative of an input that matters, and zeroes the others.
func cleanGradient(g *[8]float64, s []float64, names *[8]string, full bool) error {
	for i, x := range g {
		if math.IsNaN(x) || math.IsInf(x, 0) {
			if full || s[i] > 0 {
				return unavailable(names[i])
			}
			g[i] = 0
		}
	}
	return nil
}

// propagateCosmo is propagate of src/uncertain.rs. A full call keeps the gradient of exact
// inputs and does not shortcut an all-exact call.
func propagateCosmo[T Float](tpl *Cosmology[T], values, stdDev []T, corr [][]T, kind fnKind, plain func(*Cosmology[T], T) (T, error), full bool) (Propagated[T], error) {
	var none Propagated[T]
	if len(values) != 8 || len(stdDev) != 8 {
		return none, &InvalidInputError{Name: "values", Reason: "need eight coordinates and eight standard deviations"}
	}
	s, names := toF64(stdDev), kind.names()
	if err := checkStdDev(s, &names); err != nil {
		return none, err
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
	if !full && allZero(s) {
		return Propagated[T]{Output: Uncertain[T]{Value: val}, Gradient: make([]T, 8)}, nil
	}
	vin := [8]float64(toF64(values))
	v := vin
	if kind.isInverse() {
		v[7] = float64(val)
	}

	y, m, err := evaluate(cosmology64(&c), v, kind)
	if err != nil {
		return none, err
	}
	if kind.isInverse() {
		invertGradient(&y.g)
	}
	if gerr := cleanGradient(&y.g, s, &names, full); gerr != nil {
		return none, gerr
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
		if w, err = ageWarning(&c, vin[7], s[7], w); err != nil {
			return none, err
		}
	}
	return finish(val, sd, y.g[:], w)
}

// ageWarning is the near_limit warning of an inverse age whose value is near the age today.
func ageWarning[T Float](c *Cosmology[T], value, sd float64, w *Warning) (*Warning, error) {
	now, err := Age(c, 0)
	if err != nil {
		return nil, err
	}
	if sd > 0 && value+2*sd > float64(now) {
		return &Warning{Kind: NearLimit, Input: "value"}, nil
	}
	return w, nil
}

func allZero(s []float64) bool {
	for _, x := range s {
		if x != 0 {
			return false
		}
	}
	return true
}

// cosmology64 is the float64 copy of a checked model that the derivatives use.
func cosmology64[T Float](c *Cosmology[T]) *Cosmology[float64] {
	c64 := Cosmology[float64]{h0: float64(c.h0), om0: float64(c.om0), ode0: float64(c.ode0), darkEnergy: DarkEnergy[float64]{Kind: c.darkEnergy.Kind}, flat: c.flat}
	if c.flat {
		c64.ode0 = 0
	}
	return &c64
}

// measuredU is the measured wrapper of src/uncertain.rs: independent inputs.
func measuredU[T Float](c *MeasuredCosmology[T], z Measured[T], kind fnKind, plain func(*Cosmology[T], T) (T, error)) (Uncertain[T], error) {
	s := c.stdDev
	s[7] = z.StdDev
	v := coordinates(&c.plain, z.Value)
	p, err := propagateCosmo(&c.plain, v[:], s[:], nil, kind, plain, false)
	return p.Output, err
}
