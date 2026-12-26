package cosmo

import "math"

// Native Go port of the eight-coordinate propagation of src/uncertain.rs: forward-mode
// derivatives in the constructor coordinates (h0, om0, ode0, t_cmb0, n_eff, w0, wa, z).

var coordNames = [8]string{"h0", "om0", "ode0", "t_cmb0", "n_eff", "w0", "wa", "z"}

// MeasuredDarkEnergy is a dark energy model whose parameters are measured.
type MeasuredDarkEnergy[T Float] struct {
	Kind      DarkEnergyKind
	W, W0, Wa Measured[T]
}

// MeasuredRadiation holds the measured CMB temperature in K and neutrino count.
type MeasuredRadiation[T Float] struct{ TCMB0, NEff Measured[T] }

// MeasuredCosmology is a checked model with uncertainties in its constructor parameters.
type MeasuredCosmology[T Float] struct {
	plain  Cosmology[T]
	stdDev [8]T
}

// ExactCosmology makes every parameter of a checked model exact.
func ExactCosmology[T Float](c Cosmology[T]) *MeasuredCosmology[T] {
	return &MeasuredCosmology[T]{plain: c}
}

func measuredDE[T Float](d MeasuredDarkEnergy[T]) (de DarkEnergy[T], sw, swa T) {
	switch d.Kind {
	case DarkEnergyConstantW:
		return ConstantW(d.W.Value), d.W.StdDev, 0
	case DarkEnergyW0Wa:
		return W0Wa(d.W0.Value, d.Wa.Value), d.W0.StdDev, d.Wa.StdDev
	case DarkEnergyLambda:
		return Lambda[T](), 0, 0
	default:
		return Lambda[T](), 0, 0
	}
}

// NewMeasuredCosmology checks measured inputs of a curved model in the plain constructor's
// order. It returns the errors of NewCosmology for the nominal values.
func NewMeasuredCosmology[T Float](h0, om0, ode0 Measured[T], de MeasuredDarkEnergy[T], rad MeasuredRadiation[T]) (*MeasuredCosmology[T], error) {
	d, w, wa := measuredDE(de)
	c, err := NewCosmology(h0.Value, om0.Value, ode0.Value, d, NewRadiation(rad.TCMB0.Value, rad.NEff.Value))
	if err != nil {
		return nil, err
	}
	s := [8]T{h0.StdDev, om0.StdDev, ode0.StdDev, rad.TCMB0.StdDev, rad.NEff.StdDev, w, wa, 0}
	return &MeasuredCosmology[T]{plain: c, stdDev: s}, nil
}

// FlatMeasuredCosmology is NewMeasuredCosmology for a flat model; ode0 is derived.
func FlatMeasuredCosmology[T Float](h0, om0 Measured[T], de MeasuredDarkEnergy[T], rad MeasuredRadiation[T]) (*MeasuredCosmology[T], error) {
	d, w, wa := measuredDE(de)
	c, err := Flat(h0.Value, om0.Value, d, NewRadiation(rad.TCMB0.Value, rad.NEff.Value))
	if err != nil {
		return nil, err
	}
	s := [8]T{h0.StdDev, om0.StdDev, 0, rad.TCMB0.StdDev, rad.NEff.StdDev, w, wa, 0}
	return &MeasuredCosmology[T]{plain: c, stdDev: s}, nil
}

// dual is a value with its gradient in the eight coordinates.
type dual struct {
	v float64
	g [8]float64
}

func dc(v float64) dual { return dual{v: v} }
func (a dual) mapd(v, slope float64) dual {
	r := dual{v: v}
	for i, x := range a.g {
		r.g[i] = x * slope
	}
	return r
}
func (a dual) exp() dual { v := math.Exp(a.v); return a.mapd(v, v) }
func (a dual) ln() dual  { return a.mapd(math.Log(a.v), 1/a.v) }
func (a dual) sqrt() dual {
	v := math.Sqrt(a.v)
	return a.mapd(v, 0.5/v)
}

func (a dual) pow(n float64) dual {
	return a.mapd(math.Pow(a.v, n), n*math.Pow(a.v, n-1))
}

func (a dual) add(b dual) dual {
	r := dual{v: a.v + b.v}
	for i := range r.g {
		r.g[i] = a.g[i] + b.g[i]
	}
	return r
}
func (a dual) sub(b dual) dual { return a.add(b.mul(dc(-1))) }
func (a dual) mul(b dual) dual {
	r := dual{v: a.v * b.v}
	for i := range r.g {
		r.g[i] = a.g[i]*b.v + b.g[i]*a.v
	}
	return r
}
func (a dual) div(b dual) dual { return a.mul(b.mapd(1/b.v, -1/(b.v*b.v))) }

type integrand int

const (
	intGrowth integrand = iota
	intDistance
	intLookback
	intAge
	intHorizon
)

type expansion struct {
	flat                                 bool
	h, m, de, photon, neutrino, k, w, wa dual
}

func newExpansion(c *Cosmology[float64], v [8]float64) (expansion, dual) {
	var x [8]dual
	for i := range x {
		x[i] = dual{v: v[i]}
		x[i].g[i] = 1
	}
	h, m, de, t, n, w, wa, z := x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7]
	photon := dc(PhotonDensityH2PerK4).mul(t.pow(4)).div(h.pow(2))
	neutrino := dc(NeutrinoDensityPerPhotonDensity).mul(n).mul(photon)
	k := dc(0)
	if c.flat {
		de = dc(1).sub(m).sub(photon).sub(neutrino)
	} else {
		k = dc(1).sub(m).sub(de).sub(photon).sub(neutrino)
	}
	switch c.darkEnergy.Kind {
	case DarkEnergyLambda:
		w, wa = dc(-1), dc(0)
	case DarkEnergyConstantW:
		wa = dc(0)
	case DarkEnergyW0Wa: // the w0-wa model keeps both coordinates
	default:
	}
	return expansion{c.flat, h, m, de, photon, neutrino, k, w, wa}, z
}

func (e *expansion) term(a dual) dual {
	return dc(1).sub(dc(3).mul(e.w.add(e.wa))).mul(a.ln()).sub(dc(3).mul(e.wa).mul(dc(1).sub(a))).exp()
}

// p is P(a) with the stable constructor derivatives of the Rust code near a = 1.
func (e *expansion) p(a dual, loga float64) dual {
	term := e.term(a)
	p := e.photon.add(e.neutrino).add(e.m.mul(a)).add(e.k.mul(a.pow(2))).add(e.de.mul(term))
	logterm := (1-3*(e.w.v+e.wa.v))*loga + 3*e.wa.v*math.Expm1(loga)
	rad := -math.Expm1(2 * loga)
	if e.flat {
		rad = -math.Expm1(logterm)
	}
	for i := 0; i < 5; i++ {
		switch {
		case i == 1 && e.flat:
			p.g[i] = -a.v * math.Expm1(logterm-loga)
		case i == 1:
			p.g[i] = -a.v * math.Expm1(loga)
		case i == 2 && e.flat:
			p.g[i] = 0
		case i == 2:
			p.g[i] = a.v * a.v * math.Expm1(logterm-2*loga)
		default:
			p.g[i] = (e.photon.g[i] + e.neutrino.g[i]) * rad
		}
	}
	return p
}

func (e *expansion) integral(hi dual, kind integrand) (dual, error) {
	f := func(x float64) dual {
		xd := dc(x)
		switch kind {
		case intGrowth:
			a := xd.pow(2)
			p := e.p(a, math.Log(a.v))
			return dc(2).mul(xd.pow(7)).div(p.mul(p.sqrt()))
		case intDistance:
			a := xd.mul(dc(-1)).exp()
			return a.div(e.p(a, -x).sqrt())
		case intLookback:
			a := xd.mul(dc(-1)).exp()
			return a.mul(a).div(e.p(a, -x).sqrt())
		case intAge:
			a := xd.pow(2)
			return dc(2).mul(xd).mul(a).div(e.p(a, math.Log(a.v)).sqrt())
		case intHorizon:
			a := xd.pow(2)
			return dc(2).mul(xd).div(e.p(a, math.Log(a.v)).sqrt())
		default: // the horizon integrand
			a := xd.pow(2)
			return dc(2).mul(xd).div(e.p(a, math.Log(a.v)).sqrt())
		}
	}
	var out dual
	var err error
	if out.v, err = integrate(func(x float64) float64 { return f(x).v }, 0, hi.v); err != nil {
		return dual{}, err
	}
	edge := f(hi.v).v
	for i := range out.g {
		if out.g[i], err = integrate(func(x float64) float64 { return f(x).g[i] }, 0, hi.v); err != nil {
			return dual{}, err
		}
		out.g[i] += edge * hi.g[i]
	}
	return out, nil
}
