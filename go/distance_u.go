package cosmo

import "math"

// The U and Propagate forms of the expansion and distance group, as src/uncertain.rs and
// src/uncertain/between.rs. U takes the measured model and one measured redshift. Propagate
// takes the eight coordinates (h0, om0, ode0, t_cmb0, n_eff, w0, wa, z), their standard
// deviations and a correlation matrix (nil is the identity); its gradient is complete.

// EFunctionU propagates the independent uncertainties of the model and z through EFunction.
func EFunctionU[T Float](c *MeasuredCosmology[T], z Measured[T]) (Uncertain[T], error) {
	return measuredU(c, z, fnE, EFunction[T])
}

// EFunctionPropagate propagates linked inputs through EFunction with the full gradient.
func EFunctionPropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnE, EFunction[T], true)
}

// InvEFunctionU propagates the independent uncertainties through InvEFunction.
func InvEFunctionU[T Float](c *MeasuredCosmology[T], z Measured[T]) (Uncertain[T], error) {
	return measuredU(c, z, fnInvE, InvEFunction[T])
}

// InvEFunctionPropagate propagates linked inputs through InvEFunction.
func InvEFunctionPropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnInvE, InvEFunction[T], true)
}

// HubbleParameterU propagates the independent uncertainties through HubbleParameter.
func HubbleParameterU[T Float](c *MeasuredCosmology[T], z Measured[T]) (Uncertain[T], error) {
	return measuredU(c, z, fnHubble, HubbleParameter[T])
}

// HubbleParameterPropagate propagates linked inputs through HubbleParameter.
func HubbleParameterPropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnHubble, HubbleParameter[T], true)
}

// ComovingDistanceU propagates the independent uncertainties through ComovingDistance.
func ComovingDistanceU[T Float](c *MeasuredCosmology[T], z Measured[T]) (Uncertain[T], error) {
	return measuredU(c, z, fnComoving, ComovingDistance[T])
}

// ComovingDistancePropagate propagates linked inputs through ComovingDistance.
func ComovingDistancePropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnComoving, ComovingDistance[T], true)
}

// TransverseComovingDistanceU propagates the independent uncertainties through TransverseComovingDistance.
func TransverseComovingDistanceU[T Float](c *MeasuredCosmology[T], z Measured[T]) (Uncertain[T], error) {
	return measuredU(c, z, fnTransverse, TransverseComovingDistance[T])
}

// TransverseComovingDistancePropagate propagates linked inputs through TransverseComovingDistance.
func TransverseComovingDistancePropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnTransverse, TransverseComovingDistance[T], true)
}

// LuminosityDistanceU propagates the independent uncertainties through LuminosityDistance.
func LuminosityDistanceU[T Float](c *MeasuredCosmology[T], z Measured[T]) (Uncertain[T], error) {
	return measuredU(c, z, fnLuminosity, LuminosityDistance[T])
}

// LuminosityDistancePropagate propagates linked inputs through LuminosityDistance.
func LuminosityDistancePropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnLuminosity, LuminosityDistance[T], true)
}

// AngularDiameterDistanceU propagates the independent uncertainties through AngularDiameterDistance.
func AngularDiameterDistanceU[T Float](c *MeasuredCosmology[T], z Measured[T]) (Uncertain[T], error) {
	return measuredU(c, z, fnAngular, AngularDiameterDistance[T])
}

// AngularDiameterDistancePropagate propagates linked inputs through AngularDiameterDistance.
func AngularDiameterDistancePropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnAngular, AngularDiameterDistance[T], true)
}

// DistanceModulusU propagates the independent uncertainties through DistanceModulus.
func DistanceModulusU[T Float](c *MeasuredCosmology[T], z Measured[T]) (Uncertain[T], error) {
	return measuredU(c, z, fnDistanceModulus, DistanceModulus[T])
}

// DistanceModulusPropagate propagates linked inputs through DistanceModulus.
func DistanceModulusPropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnDistanceModulus, DistanceModulus[T], true)
}

// ProperKpcPerArcminU propagates the independent uncertainties through ProperKpcPerArcmin.
func ProperKpcPerArcminU[T Float](c *MeasuredCosmology[T], z Measured[T]) (Uncertain[T], error) {
	return measuredU(c, z, fnProperKpc, ProperKpcPerArcmin[T])
}

// ProperKpcPerArcminPropagate propagates linked inputs through ProperKpcPerArcmin.
func ProperKpcPerArcminPropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnProperKpc, ProperKpcPerArcmin[T], true)
}

// ComovingKpcPerArcminU propagates the independent uncertainties through ComovingKpcPerArcmin.
func ComovingKpcPerArcminU[T Float](c *MeasuredCosmology[T], z Measured[T]) (Uncertain[T], error) {
	return measuredU(c, z, fnComovingKpc, ComovingKpcPerArcmin[T])
}

// ComovingKpcPerArcminPropagate propagates linked inputs through ComovingKpcPerArcmin.
func ComovingKpcPerArcminPropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnComovingKpc, ComovingKpcPerArcmin[T], true)
}

// The functions of two redshifts: the nine coordinates are the seven of the model, z1, then z2.

var betweenNames = [9]string{"h0", "om0", "ode0", "t_cmb0", "n_eff", "w0", "wa", "z1", "z2"}

// ComovingDistanceBetweenU propagates the independent uncertainties of the model, z1 and z2.
func ComovingDistanceBetweenU[T Float](c *MeasuredCosmology[T], z1, z2 Measured[T]) (Uncertain[T], error) {
	return measuredBetween(c, z1, z2, false, ComovingDistanceBetween[T])
}

// ComovingDistanceBetweenPropagate propagates linked inputs (nine coordinates) with the full gradient.
func ComovingDistanceBetweenPropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateBetween(c, values, stdDev, corr, false, ComovingDistanceBetween[T], true)
}

// AngularDiameterDistanceBetweenU propagates the independent uncertainties of the model, z1 and z2.
func AngularDiameterDistanceBetweenU[T Float](c *MeasuredCosmology[T], z1, z2 Measured[T]) (Uncertain[T], error) {
	return measuredBetween(c, z1, z2, true, AngularDiameterDistanceBetween[T])
}

// AngularDiameterDistanceBetweenPropagate propagates linked inputs (nine coordinates) with the full gradient.
func AngularDiameterDistanceBetweenPropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateBetween(c, values, stdDev, corr, true, AngularDiameterDistanceBetween[T], true)
}

func measuredBetween[T Float](c *MeasuredCosmology[T], z1, z2 Measured[T], angular bool, plain func(*Cosmology[T], T, T) (T, error)) (Uncertain[T], error) {
	k := coordinates(&c.plain, z1.Value)
	values := append(k[:7:7], z1.Value, z2.Value)
	s := append(c.stdDev[:7:7], z1.StdDev, z2.StdDev)
	p, err := propagateBetween(&c.plain, values, s, nil, angular, plain, false)
	return p.Output, err
}

// chiLimit is the distance integral from 0 to z with its gradient, and the expansion at z.
func chiLimit(c *Cosmology[float64], v []float64, z float64) (dual, expansion, error) {
	var x [8]float64
	copy(x[:7], v[:7])
	x[7] = z
	e, zd := newExpansion(c, x)
	i, err := e.integral(dc(1).add(zd).ln(), intDistance)
	return i, e, err
}

func dropZ(d dual) dual {
	d.g[7] = 0
	return d
}

// betweenWarning is the near_limit warning of propagateBetween.
func betweenWarning(v, s []float64, l [][]float64, m *expansion, angular bool) (*Warning, error) {
	var w *Warning
	for i := range v {
		if (i <= 4 || i >= 7) && s[i] > 0 && v[i]-2*s[i] < 0 {
			w = &Warning{Kind: NearLimit, Input: betweenNames[i]}
			break
		}
	}
	pad := func(g [8]float64) []float64 {
		o := make([]float64, 9)
		copy(o, g[:7])
		return o
	}
	if m.flat {
		d, err := deviation(pad(m.de.g), s, l)
		if err != nil {
			return nil, err
		}
		if m.de.v-2*d < 0 {
			w = &Warning{Kind: NearLimit, Input: "om0"}
		}
	}
	if angular {
		d, err := deviation(pad(m.k.g), s, l)
		if err != nil {
			return nil, err
		}
		if d > 0 && math.Abs(m.k.v) <= 2*d {
			w = &Warning{Kind: NearLimit, Input: "ok0"}
		}
	}
	return w, nil
}

// checkBetweenStdDev rejects a negative or non-finite deviation.
func checkBetweenStdDev(s []float64) error {
	for i, x := range s {
		if x < 0 || math.IsNaN(x) || math.IsInf(x, 0) {
			return &BadStdDevError{Input: betweenNames[i]}
		}
	}
	return nil
}

// cleanBetweenGradient zeroes a non-finite derivative of an exact input and rejects the others.
func cleanBetweenGradient(g, s []float64, full bool) error {
	for i, x := range g {
		if math.IsNaN(x) || math.IsInf(x, 0) {
			if full || s[i] > 0 {
				return unavailable(betweenNames[i])
			}
			g[i] = 0
		}
	}
	return nil
}

// betweenInputs checks the lengths and the deviations and factors the correlation matrix.
func betweenInputs[T Float](values, stdDev []T, corr [][]T) (s []float64, l [][]float64, err error) {
	if len(values) != 9 || len(stdDev) != 9 {
		return nil, nil, &InvalidInputError{Name: "values", Reason: "need nine coordinates and nine standard deviations"}
	}
	s = toF64(stdDev)
	err = checkBetweenStdDev(s)
	if err != nil {
		return nil, nil, err
	}
	l, err = cholesky(corr, 9)
	return s, l, err
}

// cleanedDeviation cleans the gradient and gives the deviation of the output.
func cleanedDeviation(g, s []float64, l [][]float64, full bool) (float64, error) {
	if err := cleanBetweenGradient(g, s, full); err != nil {
		return 0, err
	}
	return deviation(g, s, l)
}

// propagateBetween is propagate_between of src/uncertain/between.rs. chi12 is the difference
// of two integrals from 0, so its derivatives are exact; each redshift enters its own limit.
func propagateBetween[T Float](tpl *Cosmology[T], values, stdDev []T, corr [][]T, angular bool, plain func(*Cosmology[T], T, T) (T, error), full bool) (Propagated[T], error) {
	var none Propagated[T]
	s, l, err := betweenInputs(values, stdDev, corr)
	if err != nil {
		return none, err
	}
	c, err := modelFrom(tpl, values[:8])
	if err != nil {
		return none, err
	}
	val, err := plain(&c, values[7], values[8])
	if err != nil {
		return none, err
	}
	if !full && allZero(s) {
		return Propagated[T]{Output: Uncertain[T]{Value: val}, Gradient: make([]T, 9)}, nil
	}
	v := toF64(values)
	c64 := cosmology64(&c)
	i1, _, err := chiLimit(c64, v, v[7])
	if err != nil {
		return none, err
	}
	i2, e, err := chiLimit(c64, v, v[8])
	if err != nil {
		return none, err
	}
	dh := dc(SpeedOfLightKMS).div(e.h)
	scale := func(chi, z2 dual) dual {
		if angular {
			return dh.mul(chi).mul(curvatureFunction(e.k.mul(chi.pow(2)))).div(dc(1).add(z2))
		}
		return dh.mul(chi)
	}
	z2d := dual{v: v[8]}
	z2d.g[7] = 1
	ya := scale(i2.sub(dropZ(i1)), z2d)
	yb := scale(dropZ(i2).sub(i1), dc(v[8]))
	g := make([]float64, 9)
	copy(g, ya.g[:7])
	g[7], g[8] = yb.g[7], ya.g[7]
	sd, err := cleanedDeviation(g, s, l, full)
	if err != nil {
		return none, err
	}
	w, err := betweenWarning(v, s, l, &e, angular)
	if err != nil {
		return none, err
	}
	return finish(val, sd, g, w)
}
