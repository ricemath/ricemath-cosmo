package cosmo

import "math"

// The U and Propagate forms of the spectrum and horizon group, as src/uncertain/spectrum.rs
// and the pair and transfer parts of src/uncertain.rs. U takes the measured model (where the
// plain call takes a model) and one measured number for each real input in the order of the
// plain call. Propagate takes the values, their standard deviations and a correlation matrix
// (nil is the identity); its gradient is complete. The derivatives are exact and use the
// dual numbers of uncertain_cosmo.go.

var (
	namesPower    = []string{"h0", "om0", "ode0", "t_cmb0", "n_eff", "w0", "wa", "k", "z", "n_s", "amplitude", "omega_b", "t_cmb"}
	namesSigma    = []string{"h0", "om0", "ode0", "t_cmb0", "n_eff", "w0", "wa", "n_s", "amplitude", "omega_b", "t_cmb"}
	namesAmp      = []string{"h0", "om0", "ode0", "t_cmb0", "n_eff", "w0", "wa", "n_s", "sigma8", "omega_b", "t_cmb"}
	namesSound    = []string{"h0", "om0", "ode0", "t_cmb0", "n_eff", "w0", "wa", "ob0", "z"}
	namesTransfer = []string{"k", "omega_m", "omega_b", "h", "t_cmb"}
	namesPair     = []string{"baryon_h2", "matter_h2"}
)

func (a dual) powd(e dual) dual { return a.ln().mul(e).exp() }
func (a dual) sin() dual        { return a.mapd(math.Sin(a.v), math.Cos(a.v)) }

// localVar is the dual number that is the variable i of a local list.
func localVar(i int, v float64) dual {
	d := dual{v: v}
	d.g[i] = 1
	return d
}

// localSetup holds the checked standard deviations and the Cholesky factor of the correlation.
type localSetup struct {
	s []float64
	l [][]float64
}

func newLocal[T Float](std []T, corr [][]T, names []string) (*localSetup, error) {
	if len(std) != len(names) {
		return nil, &InvalidInputError{Name: "values", Reason: "the standard deviations do not match the inputs"}
	}
	s := toF64(std)
	for i, x := range s {
		if x < 0 || math.IsNaN(x) || math.IsInf(x, 0) {
			return nil, &BadStdDevError{Input: names[i]}
		}
	}
	l, err := cholesky(corr, len(names))
	if err != nil {
		return nil, err
	}
	return &localSetup{s: s, l: l}, nil
}

func checkLength[T Float](values []T, n int) error {
	if len(values) != n {
		return &InvalidInputError{Name: "values", Reason: "the number of values does not match the function"}
	}
	return nil
}

func zeroResult[T Float](value T, n int) Propagated[T] {
	return Propagated[T]{Output: Uncertain[T]{Value: value}, Gradient: make([]T, n)}
}

// limitWarning is limit_warning of src/uncertain/spectrum.rs.
func (st *localSetup) limitWarning(v []float64, names []string, lower []int, big, small int, flatDE *dual, lift func(*[8]float64) []float64) (*Warning, error) {
	var w *Warning
	for _, i := range lower {
		if st.s[i] > 0 && v[i]-2*st.s[i] < 0 {
			w = &Warning{Kind: NearLimit, Input: names[i]}
			break
		}
	}
	d := make([]float64, len(v))
	d[big], d[small] = 1, -1
	sd, err := deviation(d, st.s, st.l)
	if err != nil {
		return nil, err
	}
	if sd > 0 && v[big]-v[small]-2*sd < 0 {
		w = &Warning{Kind: NearLimit, Input: names[small]}
	}
	if flatDE != nil {
		sd, err = deviation(lift(&flatDE.g), st.s, st.l)
		if err != nil {
			return nil, err
		}
		if sd > 0 && flatDE.v-2*sd < 0 {
			w = &Warning{Kind: NearLimit, Input: "om0"}
		}
	}
	return w, nil
}

// localFinish is finish of src/uncertain/spectrum.rs: a corner step is added to the deviation.
func localFinish[T Float](value T, g []float64, seam float64, st *localSetup, names []string, w *Warning, full bool) (Propagated[T], error) {
	for i, x := range g {
		if math.IsNaN(x) || math.IsInf(x, 0) {
			if full || st.s[i] > 0 {
				return Propagated[T]{}, unavailable(names[i])
			}
			g[i] = 0
		}
	}
	sd, err := deviation(g, st.s, st.l)
	if err != nil {
		return Propagated[T]{}, err
	}
	if seam > 0 {
		sd += seam
		if w == nil {
			w = &Warning{Kind: NearLimit, Input: names[0]}
		}
	}
	return finish(value, sd, g, w)
}

// assembleLocal puts the seven model coordinates and the measured rest into one list.
func assembleLocal[T Float](c *MeasuredCosmology[T], n int, rest ...Measured[T]) (v, s []T) {
	k := coordinates(&c.plain, 0)
	v, s = make([]T, n), make([]T, n)
	for i := 0; i < 7; i++ {
		v[i], s[i] = k[i], c.stdDev[i]
	}
	for j, m := range rest {
		v[7+j], s[7+j] = m.Value, m.StdDev
	}
	return v, s
}

// localModels is the plain model of the template with the first seven values, and its float64 copy.
func localModels[T Float](tpl *Cosmology[T], v []T) (model Cosmology[T], model64 *Cosmology[float64], err error) {
	c, err := modelFrom(tpl, append(append([]T(nil), v[:7]...), 0))
	if err != nil {
		return c, nil, err
	}
	c64 := cosmology64(&c)
	return c, c64, nil
}

// ---- transfer functions ----

// t0Dual is the zero-baryon part of equations 19 and 20 in dual numbers.
func t0Dual(q, alpha, beta dual) dual {
	c, one := dc, dc(1)
	l := c(math.E).add(c(1.8).mul(beta).mul(q)).ln()
	cc := c(14.2).div(alpha).add(c(386).div(one.add(c(69.9).mul(q.pow(1.08)))))
	return l.div(l.add(cc.mul(q).mul(q)))
}

// ehCDMDual is the cold dark matter transfer function of equations 17 to 20.
func ehCDMDual(q, ks, wm, fb dual) dual {
	c, one := dc, dc(1)
	fc := one.sub(fb)
	a1 := c(46.9).mul(wm).pow(0.670).mul(one.add(c(32.1).mul(wm).pow(-0.532)))
	a2 := c(12.0).mul(wm).pow(0.424).mul(one.add(c(45.0).mul(wm).pow(-0.582)))
	alphaC := a1.powd(c(0).sub(fb)).mul(a2.powd(c(0).sub(fb.mul(fb).mul(fb))))
	cb1 := c(0.944).div(one.add(c(458).mul(wm).pow(-0.708)))
	cb2 := c(0.395).mul(wm).pow(-0.0266)
	betaC := one.div(one.add(cb1.mul(fc.powd(cb2).sub(one))))
	f := one.div(one.add(ks.div(c(5.4)).pow(4)))
	return f.mul(t0Dual(q, one, betaC)).add(one.sub(f).mul(t0Dual(q, alphaC, betaC)))
}

// ehScales holds the redshifts, the ratios and the sound horizon scale of the wiggle form.
type ehScales struct{ zEq, kEq, zD, rD, s dual }

func newEHScales(wm, wb, th2 dual) ehScales {
	c, one := dc, dc(1)
	th4 := th2.mul(th2)
	zEq := c(2.50e4).mul(wm).div(th4)
	kEq := c(7.46e-2).mul(wm).div(th2)
	b1 := c(0.313).mul(wm.pow(-0.419)).mul(one.add(c(0.607).mul(wm.pow(0.674))))
	b2 := c(0.238).mul(wm.pow(0.223))
	zD := c(1291).mul(wm.pow(0.251)).div(one.add(c(0.659).mul(wm.pow(0.828)))).mul(one.add(b1.mul(wb.powd(b2))))
	r := func(z dual) dual { return c(31.5).mul(wb).div(th4).mul(c(1000)).div(z) }
	rD, rEq := r(zD), r(zEq)
	s := c(2).div(c(3).mul(kEq)).mul(c(6).div(rEq).sqrt()).
		mul(one.add(rD).sqrt().add(rD.add(rEq).sqrt()).div(one.add(rEq.sqrt())).ln())
	return ehScales{zEq, kEq, zD, rD, s}
}

// transferNoWiggleDual is the zero-baryon-oscillation form (equations 26 to 31).
func transferNoWiggleDual(k, om, ob, h, th2 dual) dual {
	c, one := dc, dc(1)
	wm := om.mul(h).mul(h)
	wb := ob.mul(h).mul(h)
	fb := ob.div(om)
	s := c(44.5).mul(c(9.83).div(wm).ln()).div(one.add(c(10).mul(wb.pow(0.75))).sqrt())
	alphaG := one.sub(c(0.328).mul(c(431).mul(wm).ln()).mul(fb)).add(c(0.38).mul(c(22.3).mul(wm).ln()).mul(fb).mul(fb))
	ks := k.mul(h).mul(s)
	gamma := om.mul(h).mul(alphaG.add(one.sub(alphaG).div(one.add(c(0.43).mul(ks).pow(4)))))
	q := k.mul(th2).div(gamma)
	l0 := c(2 * math.E).add(c(1.8).mul(q)).ln()
	c0 := c(14.2).add(c(731).div(one.add(c(62.5).mul(q))))
	return l0.div(l0.add(c0.mul(q).mul(q)))
}

// transferDual is the dual-number form of the Eisenstein and Hu (1998) transfer function. The
// second result is the step of the corner at x = 1e-8 (zero when there is no corner).
func transferDual(inp *[5]dual, wiggle bool) (transfer dual, cornerStep float64) {
	k, om, ob, h, tcmb := inp[0], inp[1], inp[2], inp[3], inp[4]
	c, one := dc, dc(1)
	theta := tcmb.div(c(2.7))
	th2 := theta.mul(theta)
	if !wiggle {
		return transferNoWiggleDual(k, om, ob, h, th2), 0
	}
	wm := om.mul(h).mul(h)
	wb := ob.mul(h).mul(h)
	fb := ob.div(om)
	fc := one.sub(fb)
	kk := k.mul(h)
	sc := newEHScales(wm, wb, th2)
	zEq, kEq, zD, rD, s := sc.zEq, sc.kEq, sc.zD, sc.rD, sc.s
	kSilk := c(1.6).mul(wb.pow(0.52)).mul(wm.pow(0.73)).mul(one.add(c(10.4).mul(wm).pow(-0.95)))
	q := kk.div(c(13.41).mul(kEq))
	ks := kk.mul(s)
	tc := ehCDMDual(q, ks, wm, fb)
	y := one.add(zEq).div(one.add(zD))
	sy := one.add(y).sqrt()
	g := y.mul(c(-6).mul(sy).add(c(2).add(c(3).mul(y)).mul(sy.add(one).div(sy.sub(one)).ln())))
	alphaB := c(2.07).mul(kEq).mul(s).mul(one.add(rD).pow(-0.75)).mul(g)
	betaNode := c(8.41).mul(wm.pow(0.435))
	sTilde := s.div(one.add(betaNode.div(ks).pow(3)).pow(1.0 / 3.0))
	betaB := c(0.5).add(fb).add(c(3).sub(c(2).mul(fb)).mul(c(17.2).mul(wm).pow(2).add(one).sqrt()))
	x := kk.mul(sTilde)
	silk := c(0).sub(kk.div(kSilk).pow(1.4)).exp()
	pre := t0Dual(q, one, one).div(one.add(ks.div(c(5.2)).pow(2))).
		add(alphaB.div(one.add(betaB.div(ks).pow(3))).mul(silk))
	// The plain code switches sin(x)/x to 1 at x = 1e-8: a corner whose step is added.
	j0 := x.sin().div(x)
	if x.v < 1e-8 {
		j0 = one.sub(x.mul(x).div(c(6)))
	}
	seam := 0.0
	if x.v < 2e-8 {
		seam = 1.7e-17 * math.Abs(fb.mul(pre).v)
	}
	return fb.mul(pre.mul(j0)).add(fc.mul(tc)), seam
}

func transferPropagate[T Float](values, std []T, corr [][]T, wiggle, full bool) (Propagated[T], error) {
	var none Propagated[T]
	if err := checkLength(values, 5); err != nil {
		return none, err
	}
	st, err := newLocal(std, corr, namesTransfer)
	if err != nil {
		return none, err
	}
	plain := TransferEH98NoWiggle[T]
	if wiggle {
		plain = TransferEH98[T]
	}
	val, err := plain(values[0], values[1], values[2], values[3], values[4])
	if err != nil {
		return none, err
	}
	if !full && allZero(st.s) {
		return zeroResult(val, 5), nil
	}
	v := toF64(values)
	var in [5]dual
	for i := range in {
		in[i] = localVar(i, v[i])
	}
	y, seam := transferDual(&in, wiggle)
	var w *Warning
	for i := range v {
		if st.s[i] > 0 && v[i]-2*st.s[i] < 0 {
			w = &Warning{Kind: NearLimit, Input: namesTransfer[i]}
			break
		}
	}
	return localFinish(val, y.g[:5], seam, st, namesTransfer, w, full)
}

func transferInputs[T Float](k, omegaM, omegaB, h, tCMB Measured[T]) (v, s []T) {
	return []T{k.Value, omegaM.Value, omegaB.Value, h.Value, tCMB.Value},
		[]T{k.StdDev, omegaM.StdDev, omegaB.StdDev, h.StdDev, tCMB.StdDev}
}

// TransferEH98U propagates the independent uncertainties through TransferEH98. The inputs
// are k, omegaM, omegaB, h and tCMB in the order of the plain call.
func TransferEH98U[T Float](k, omegaM, omegaB, h, tCMB Measured[T]) (Uncertain[T], error) {
	v, s := transferInputs(k, omegaM, omegaB, h, tCMB)
	p, err := transferPropagate(v, s, nil, true, false)
	return p.Output, err
}

// TransferEH98Propagate propagates linked inputs (k, omega_m, omega_b, h, t_cmb) through
// TransferEH98 with the full gradient.
func TransferEH98Propagate[T Float](values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return transferPropagate(values, stdDev, corr, true, true)
}

// TransferEH98NoWiggleU propagates the independent uncertainties through TransferEH98NoWiggle.
func TransferEH98NoWiggleU[T Float](k, omegaM, omegaB, h, tCMB Measured[T]) (Uncertain[T], error) {
	v, s := transferInputs(k, omegaM, omegaB, h, tCMB)
	p, err := transferPropagate(v, s, nil, false, false)
	return p.Output, err
}

// TransferEH98NoWigglePropagate propagates linked inputs through TransferEH98NoWiggle.
func TransferEH98NoWigglePropagate[T Float](values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return transferPropagate(values, stdDev, corr, false, true)
}

// ---- recombination and drag redshift ----

// pairDual is the recombination or drag redshift with its derivatives in the two densities.
func pairDual(v [2]float64, drag bool) dual {
	b, m := localVar(0, v[0]), localVar(1, v[1])
	c, one := dc, dc(1)
	if drag {
		b1 := c(0.313).mul(m.pow(-0.419)).mul(one.add(c(0.607).mul(m.pow(0.674))))
		b2 := c(0.238).mul(m.pow(0.223))
		return c(1291).mul(m.pow(0.251)).div(one.add(c(0.659).mul(m.pow(0.828)))).mul(one.add(b1.mul(b.powd(b2))))
	}
	g1 := c(0.0783).mul(b.pow(-0.238)).div(one.add(c(39.5).mul(b.pow(0.763))))
	g2 := c(0.560).div(one.add(c(21.1).mul(b.pow(1.81))))
	return c(1048).mul(one.add(c(0.00124).mul(b.pow(-0.738)))).mul(one.add(g1.mul(m.powd(g2))))
}

func pairPropagate[T Float](values, std []T, corr [][]T, drag bool, plain func(T, T) (T, error), full bool) (Propagated[T], error) {
	var none Propagated[T]
	if err := checkLength(values, 2); err != nil {
		return none, err
	}
	st, err := newLocal(std, corr, namesPair)
	if err != nil {
		return none, err
	}
	val, err := plain(values[0], values[1])
	if err != nil {
		return none, err
	}
	if !full && allZero(st.s) {
		return zeroResult(val, 2), nil
	}
	v := toF64(values)
	pd := pairDual([2]float64{v[0], v[1]}, drag)
	g := pd.g[:2]
	upper := 0.64
	if drag {
		upper = 0.25
	}
	limits := [2][2]float64{{0.0025, 0.25}, {0.025, upper}}
	var w *Warning
	for i, lim := range limits {
		if st.s[i] > 0 && (v[i]-2*st.s[i] < lim[0] || v[i]+2*st.s[i] > lim[1]) {
			w = &Warning{Kind: NearLimit, Input: namesPair[i]}
			break
		}
	}
	if w == nil {
		sd, err := deviation([]float64{-1, 1}, st.s, st.l)
		if err != nil {
			return none, err
		}
		if v[1]-v[0]-2*sd < 0 {
			w = &Warning{Kind: NearLimit, Input: "baryon_h2"}
		}
	}
	return localFinish(val, g, 0, st, namesPair, w, full)
}

// RecombinationRedshiftHS96U propagates the independent uncertainties of baryonH2 and
// matterH2 through RecombinationRedshiftHS96.
func RecombinationRedshiftHS96U[T Float](baryonH2, matterH2 Measured[T]) (Uncertain[T], error) {
	p, err := pairPropagate([]T{baryonH2.Value, matterH2.Value}, []T{baryonH2.StdDev, matterH2.StdDev}, nil, false, RecombinationRedshiftHS96[T], false)
	return p.Output, err
}

// RecombinationRedshiftHS96Propagate propagates linked inputs (baryon_h2, matter_h2) with the full gradient.
func RecombinationRedshiftHS96Propagate[T Float](values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return pairPropagate(values, stdDev, corr, false, RecombinationRedshiftHS96[T], true)
}

// DragRedshiftEH98U propagates the independent uncertainties of baryonH2 and matterH2
// through DragRedshiftEH98.
func DragRedshiftEH98U[T Float](baryonH2, matterH2 Measured[T]) (Uncertain[T], error) {
	p, err := pairPropagate([]T{baryonH2.Value, matterH2.Value}, []T{baryonH2.StdDev, matterH2.StdDev}, nil, true, DragRedshiftEH98[T], false)
	return p.Output, err
}

// DragRedshiftEH98Propagate propagates linked inputs (baryon_h2, matter_h2) with the full gradient.
func DragRedshiftEH98Propagate[T Float](values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return pairPropagate(values, stdDev, corr, true, DragRedshiftEH98[T], true)
}

// ---- particle horizon ----

// ParticleHorizonU propagates the independent uncertainties of the model and z through ParticleHorizon.
func ParticleHorizonU[T Float](c *MeasuredCosmology[T], z Measured[T]) (Uncertain[T], error) {
	return measuredU(c, z, fnHorizon, ParticleHorizon[T])
}

// ParticleHorizonPropagate propagates linked inputs through ParticleHorizon with the full gradient.
func ParticleHorizonPropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnHorizon, ParticleHorizon[T], true)
}

// ---- power spectrum ----

// kPower is k^n and its slopes in k and n; at k = 0 the slope in k follows the exponent.
func kPower(k, n float64) (kn, slopeK, slopeN float64) {
	if k > 0 {
		kn = math.Pow(k, n)
		return kn, n * math.Pow(k, n-1), kn * math.Log(k)
	}
	switch {
	case n > 1:
		slopeK = 0
	case n == 1:
		slopeK = 1
	default:
		slopeK = math.Inf(1)
	}
	return 0, slopeK, 0
}

// powerGradient is the product rule over growth, transfer and power law. It returns the
// gradient in the 13 inputs and k^n.
func powerGradient(v []float64, td, dg dual) (gradient []float64, kPowN float64) {
	k, n, amp := v[7], v[9], v[10]
	kn, slopeK, slopeN := kPower(k, n)
	tv, dv := td.v, dg.v
	base := amp * kn
	g := make([]float64, 13)
	for j := range g {
		viaD := 0.0
		if j < 7 {
			viaD = base * tv * tv * 2 * dv * dg.g[j]
		}
		switch j {
		case 0:
			g[j] = viaD + base*dv*dv*2*tv*td.g[3]/100
		case 1:
			g[j] = viaD + base*dv*dv*2*tv*td.g[1]
		case 2, 3, 4, 5, 6:
			g[j] = viaD
		case 7:
			g[j] = amp * dv * dv * (slopeK*tv*tv + kn*2*tv*td.g[0])
		case 8:
			g[j] = base * tv * tv * 2 * dv * dg.g[7]
		case 9:
			g[j] = amp * slopeN * tv * tv * dv * dv
		case 10:
			g[j] = kn * tv * tv * dv * dv
		case 11:
			g[j] = base * dv * dv * 2 * tv * td.g[2]
		default:
			g[j] = base * dv * dv * 2 * tv * td.g[4]
		}
	}
	return g, kn
}

func powerPropagate[T Float](tpl *Cosmology[T], values, std []T, corr [][]T, full bool) (Propagated[T], error) {
	var none Propagated[T]
	if err := checkLength(values, 13); err != nil {
		return none, err
	}
	st, err := newLocal(std, corr, namesPower)
	if err != nil {
		return none, err
	}
	c, c64, err := localModels(tpl, values)
	if err != nil {
		return none, err
	}
	val, err := PowerSpectrumEH98(&c, values[7], values[8], values[9], values[10], values[11], values[12])
	if err != nil {
		return none, err
	}
	if !full && allZero(st.s) {
		return zeroResult(val, 13), nil
	}
	v := toF64(values)
	k, z, amp, ob, tc := v[7], v[8], v[10], v[11], v[12]
	v8 := [8]float64{v[0], v[1], float64(c.ode0), v[3], v[4], v[5], v[6], z}
	dg, growthExpansion, err := evaluate(c64, v8, fnGrowth)
	if err != nil {
		return none, err
	}
	if st.s[3] > 0 {
		return none, unavailable("t_cmb0: growth requires no radiation")
	}
	td, seamT := transferDual(&[5]dual{localVar(0, k), localVar(1, v[1]), localVar(2, ob), localVar(3, v[0]/100), localVar(4, tc)}, true)
	g, kn := powerGradient(v, td, dg)
	tv, dv := td.v, dg.v
	base := amp * kn
	seam := 2 * math.Abs(tv) * seamT * math.Abs(base*dv*dv)
	lift := func(g8 *[8]float64) []float64 {
		out := make([]float64, 13)
		copy(out, g8[:7])
		out[8] = g8[7]
		return out
	}
	var de *dual
	if c.flat {
		de = &growthExpansion.de
	}
	w, err := st.limitWarning(v, namesPower, []int{0, 1, 2, 3, 4, 7, 8, 10, 11, 12}, 1, 11, de, lift)
	if err != nil {
		return none, err
	}
	return localFinish(val, g, seam, st, namesPower, w, full)
}

// PowerSpectrumEH98U propagates the independent uncertainties of the model, k, z, nS,
// amplitude, omegaB and tCMB through PowerSpectrumEH98.
func PowerSpectrumEH98U[T Float](c *MeasuredCosmology[T], k, z, nS, amplitude, omegaB, tCMB Measured[T]) (Uncertain[T], error) {
	v, s := assembleLocal(c, 13, k, z, nS, amplitude, omegaB, tCMB)
	p, err := powerPropagate(&c.plain, v, s, nil, false)
	return p.Output, err
}

// PowerSpectrumEH98Propagate propagates linked inputs through PowerSpectrumEH98. The values
// are h0, om0, ode0, t_cmb0, n_eff, w0, wa, k, z, n_s, amplitude, omega_b and t_cmb. The
// growth factor needs t_cmb0 without uncertainty.
func PowerSpectrumEH98Propagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return powerPropagate(c, values, stdDev, corr, true)
}

// ---- sigma8 and amplitude ----

func windowTopHat(x float64) float64 {
	if x < 0.5 {
		y := x * x
		return 1 - y*(1.0/10.0-y*(1.0/280.0-y*(1.0/15120.0-y*(1.0/1330560.0-y*(1.0/172972800.0)))))
	}
	return 3 * (math.Sin(x) - x*math.Cos(x)) / (x * x * x)
}

// gaussLegendre24 gives the nodes and weights of the 24-point rule on [-1, 1] by Newton's method.
func gaussLegendre24() [24][2]float64 {
	var rule [24][2]float64
	for i := range rule {
		n := 24.0
		x := math.Cos(math.Pi * (float64(i) + 0.75) / (n + 0.5))
		dp := 1.0
		for it := 0; it < 100; it++ {
			p0, p1 := 1.0, x
			for k := 2; k <= 24; k++ {
				kf := float64(k)
				p0, p1 = p1, ((2*kf-1)*x*p1-(kf-1)*p0)/kf
			}
			dp = n * (x*p1 - p0) / (x*x - 1)
			dx := p1 / dp
			x -= dx
			if math.Abs(dx) < 1e-16 {
				break
			}
		}
		rule[i] = [2]float64{x, 2 / ((1 - x*x) * dp * dp)}
	}
	return rule
}

// varianceGradient holds the derivatives of the variance for amplitude 1 in om, omega_b, h,
// t_cmb and n_s. The same pieces as the plain value use a fixed 24-point rule, because the
// derivative of the integrand has no fixed sign.
func varianceGradient(om, ob, h, tc, n float64) [5]float64 {
	rule := gaussLegendre24()
	lo, hi := math.Log(psKMin), math.Log(psKMax)
	step := (hi - lo) / float64(psPieces)
	var out [5]float64
	for i := 0; i < psPieces; i++ {
		mid := lo + step*(float64(i)+0.5)
		for _, nw := range rule {
			u := mid + 0.5*step*nw[0]
			k := math.Exp(u)
			win := windowTopHat(k * psRadius)
			td, _ := transferDual(&[5]dual{dc(k), localVar(1, om), localVar(2, ob), localVar(3, h), localVar(4, tc)}, true)
			common := 0.5 * step * nw[1] * math.Pow(k, n+3) * win * win
			for j := range out {
				if j == 4 {
					out[j] += common * td.v * td.v * u
				} else {
					out[j] += common * 2 * td.v * td.g[j+1]
				}
			}
		}
	}
	for j := range out {
		out[j] /= 2 * math.Pi * math.Pi
	}
	return out
}

func sigmaPropagate[T Float](tpl *Cosmology[T], values, std []T, corr [][]T, inverse, full bool) (Propagated[T], error) {
	var none Propagated[T]
	names := namesSigma
	if inverse {
		names = namesAmp
	}
	if err := checkLength(values, 11); err != nil {
		return none, err
	}
	st, err := newLocal(std, corr, names)
	if err != nil {
		return none, err
	}
	c, _, err := localModels(tpl, values)
	if err != nil {
		return none, err
	}
	var val T
	if inverse {
		val, err = AmplitudeFromSigma8(&c, values[7], values[8], values[9], values[10])
	} else {
		val, err = Sigma8FromAmplitude(&c, values[7], values[8], values[9], values[10])
	}
	if err != nil {
		return none, err
	}
	if !full && allZero(st.s) {
		return zeroResult(val, 11), nil
	}
	v := toF64(values)
	om, h, n, x, ob, tc := v[1], v[0]/100, v[7], v[8], v[9], v[10]
	unit, err := unitVariance(&c, values[7], values[9], values[10])
	if err != nil {
		return none, err
	}
	var1 := float64(unit)
	dv := varianceGradient(om, ob, h, tc, n)
	y := float64(val)
	var dV, dX float64
	if inverse {
		dV, dX = -x*x/(var1*var1), 2*x/var1
	} else {
		dV, dX = x/(2*y), var1/(2*y)
	}
	g := make([]float64, 11)
	g[0], g[1], g[7], g[8], g[9], g[10] = dV*dv[2]/100, dV*dv[0], dV*dv[4], dX, dV*dv[1], dV*dv[3]
	w, err := st.limitWarning(v, names, []int{0, 1, 3, 4, 8, 9, 10}, 1, 9, nil, nil)
	if err != nil {
		return none, err
	}
	return localFinish(val, g, 0, st, names, w, full)
}

// Sigma8FromAmplitudeU propagates the independent uncertainties of the model (h0 and om0
// matter), nS, amplitude, omegaB and tCMB through Sigma8FromAmplitude.
func Sigma8FromAmplitudeU[T Float](c *MeasuredCosmology[T], nS, amplitude, omegaB, tCMB Measured[T]) (Uncertain[T], error) {
	v, s := assembleLocal(c, 11, nS, amplitude, omegaB, tCMB)
	p, err := sigmaPropagate(&c.plain, v, s, nil, false, false)
	return p.Output, err
}

// Sigma8FromAmplitudePropagate propagates linked inputs (h0, om0, ode0, t_cmb0, n_eff, w0,
// wa, n_s, amplitude, omega_b, t_cmb) through Sigma8FromAmplitude with the full gradient.
func Sigma8FromAmplitudePropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return sigmaPropagate(c, values, stdDev, corr, false, true)
}

// AmplitudeFromSigma8U propagates the independent uncertainties of the model (h0 and om0
// matter), nS, sigma8, omegaB and tCMB through AmplitudeFromSigma8.
func AmplitudeFromSigma8U[T Float](c *MeasuredCosmology[T], nS, sigma8, omegaB, tCMB Measured[T]) (Uncertain[T], error) {
	v, s := assembleLocal(c, 11, nS, sigma8, omegaB, tCMB)
	p, err := sigmaPropagate(&c.plain, v, s, nil, true, false)
	return p.Output, err
}

// AmplitudeFromSigma8Propagate propagates linked inputs (h0, om0, ode0, t_cmb0, n_eff, w0,
// wa, n_s, sigma8, omega_b, t_cmb) through AmplitudeFromSigma8 with the full gradient.
func AmplitudeFromSigma8Propagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return sigmaPropagate(c, values, stdDev, corr, true, true)
}

// ---- sound horizon ----

// soundIntegrand is the integrand of the sound horizon in s = sqrt(a), with its derivatives.
func soundIntegrand(e *expansion, ob dual) func(float64) dual {
	r0 := dc(3).mul(ob).div(dc(4).mul(e.photon))
	return func(x float64) dual {
		a := dc(x * x)
		p := e.p(a, math.Log(a.v))
		return dc(2 * x).div(p.sqrt().mul(dc(3).mul(dc(1).add(r0.mul(a))).sqrt()))
	}
}

// soundIntegral integrates the value and each derivative of f over [0, hi].
func soundIntegral(f func(float64) dual, hi float64) (dual, error) {
	var out dual
	var err error
	if out.v, err = integrate(func(x float64) float64 { return f(x).v }, 0, hi); err != nil {
		return dual{}, err
	}
	for i := range out.g {
		if out.g[i], err = integrate(func(x float64) float64 { return f(x).g[i] }, 0, hi); err != nil {
			return dual{}, err
		}
	}
	return out, nil
}

func soundPropagate[T Float](tpl *Cosmology[T], values, std []T, corr [][]T, full bool) (Propagated[T], error) {
	var none Propagated[T]
	if err := checkLength(values, 9); err != nil {
		return none, err
	}
	st, err := newLocal(std, corr, namesSound)
	if err != nil {
		return none, err
	}
	c, c64, err := localModels(tpl, values)
	if err != nil {
		return none, err
	}
	val, err := SoundHorizon(&c, values[7], values[8])
	if err != nil {
		return none, err
	}
	if !full && allZero(st.s) {
		return zeroResult(val, 9), nil
	}
	v := toF64(values)
	// Local index 7 is the baryon density; the redshift only sets the upper limit.
	e, ob := newExpansion(c64, [8]float64{v[0], v[1], float64(c.ode0), v[3], v[4], v[5], v[6], v[7]})
	z := v[8]
	hi := 1 / math.Sqrt(1+z)
	f := soundIntegrand(&e, ob)
	integral, err := soundIntegral(f, hi)
	if err != nil {
		return none, err
	}
	dh := dc(SpeedOfLightKMS).div(e.h)
	y := dh.mul(integral)
	g := make([]float64, 9)
	copy(g, y.g[:8])
	g[8] = dh.v * f(hi).v * (-0.5 * math.Pow(1+z, -1.5))
	lift := func(g8 *[8]float64) []float64 {
		out := make([]float64, 9)
		copy(out, g8[:7])
		return out
	}
	var de *dual
	if c.flat {
		de = &e.de
	}
	w, err := st.limitWarning(v, namesSound, []int{0, 1, 2, 3, 4, 7, 8}, 1, 7, de, lift)
	if err != nil {
		return none, err
	}
	return localFinish(val, g, 0, st, namesSound, w, full)
}

// SoundHorizonU propagates the independent uncertainties of the model, ob0 and z through SoundHorizon.
func SoundHorizonU[T Float](c *MeasuredCosmology[T], ob0, z Measured[T]) (Uncertain[T], error) {
	v, s := assembleLocal(c, 9, ob0, z)
	p, err := soundPropagate(&c.plain, v, s, nil, false)
	return p.Output, err
}

// SoundHorizonPropagate propagates linked inputs (h0, om0, ode0, t_cmb0, n_eff, w0, wa, ob0,
// z) through SoundHorizon with the full gradient.
func SoundHorizonPropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return soundPropagate(c, values, stdDev, corr, true)
}
