package cosmo

import "math"

// The U and Propagate forms of the time, volume and inverse group, as src/uncertain.rs and
// src/uncertain/between.rs. U takes the measured model and one measured input (a redshift,
// or the value for an inverse). Propagate takes the eight coordinates (h0, om0, ode0, t_cmb0,
// n_eff, w0, wa, and z or the value), their standard deviations and a correlation matrix
// (nil is the identity); its gradient is complete.

// LookbackTimeU propagates the independent uncertainties of the model and z through LookbackTime.
func LookbackTimeU[T Float](c *MeasuredCosmology[T], z Measured[T]) (Uncertain[T], error) {
	return measuredU(c, z, fnLookback, LookbackTime[T])
}

// LookbackTimePropagate propagates linked inputs through LookbackTime with the full gradient.
func LookbackTimePropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnLookback, LookbackTime[T], true)
}

// AgeU propagates the independent uncertainties through Age.
func AgeU[T Float](c *MeasuredCosmology[T], z Measured[T]) (Uncertain[T], error) {
	return measuredU(c, z, fnAge, Age[T])
}

// AgePropagate propagates linked inputs through Age.
func AgePropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnAge, Age[T], true)
}

// ComovingVolumeU propagates the independent uncertainties through ComovingVolume.
func ComovingVolumeU[T Float](c *MeasuredCosmology[T], z Measured[T]) (Uncertain[T], error) {
	return measuredU(c, z, fnVolume, ComovingVolume[T])
}

// ComovingVolumePropagate propagates linked inputs through ComovingVolume.
func ComovingVolumePropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnVolume, ComovingVolume[T], true)
}

// DifferentialComovingVolumeU propagates the independent uncertainties through DifferentialComovingVolume.
func DifferentialComovingVolumeU[T Float](c *MeasuredCosmology[T], z Measured[T]) (Uncertain[T], error) {
	return measuredU(c, z, fnDifferentialVolume, DifferentialComovingVolume[T])
}

// DifferentialComovingVolumePropagate propagates linked inputs through DifferentialComovingVolume.
func DifferentialComovingVolumePropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnDifferentialVolume, DifferentialComovingVolume[T], true)
}

// RedshiftAtComovingDistanceU propagates the independent uncertainties of the model and the distance.
func RedshiftAtComovingDistanceU[T Float](c *MeasuredCosmology[T], value Measured[T]) (Uncertain[T], error) {
	return measuredU(c, value, fnInvComoving, RedshiftAtComovingDistance[T])
}

// RedshiftAtComovingDistancePropagate propagates linked inputs; the last coordinate is the distance.
func RedshiftAtComovingDistancePropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnInvComoving, RedshiftAtComovingDistance[T], true)
}

// RedshiftAtLuminosityDistanceU propagates the independent uncertainties of the model and the distance.
func RedshiftAtLuminosityDistanceU[T Float](c *MeasuredCosmology[T], value Measured[T]) (Uncertain[T], error) {
	return measuredU(c, value, fnInvLuminosity, RedshiftAtLuminosityDistance[T])
}

// RedshiftAtLuminosityDistancePropagate propagates linked inputs; the last coordinate is the distance.
func RedshiftAtLuminosityDistancePropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnInvLuminosity, RedshiftAtLuminosityDistance[T], true)
}

// RedshiftAtDistanceModulusU propagates the independent uncertainties of the model and the modulus.
func RedshiftAtDistanceModulusU[T Float](c *MeasuredCosmology[T], value Measured[T]) (Uncertain[T], error) {
	return measuredU(c, value, fnInvDistanceModulus, RedshiftAtDistanceModulus[T])
}

// RedshiftAtDistanceModulusPropagate propagates linked inputs; the last coordinate is the modulus.
func RedshiftAtDistanceModulusPropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnInvDistanceModulus, RedshiftAtDistanceModulus[T], true)
}

// RedshiftAtLookbackTimeU propagates the independent uncertainties of the model and the time.
func RedshiftAtLookbackTimeU[T Float](c *MeasuredCosmology[T], value Measured[T]) (Uncertain[T], error) {
	return measuredU(c, value, fnInvLookback, RedshiftAtLookbackTime[T])
}

// RedshiftAtLookbackTimePropagate propagates linked inputs; the last coordinate is the time.
func RedshiftAtLookbackTimePropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnInvLookback, RedshiftAtLookbackTime[T], true)
}

// RedshiftAtAgeU propagates the independent uncertainties of the model and the age.
func RedshiftAtAgeU[T Float](c *MeasuredCosmology[T], value Measured[T]) (Uncertain[T], error) {
	return measuredU(c, value, fnInvAge, RedshiftAtAge[T])
}

// RedshiftAtAgePropagate propagates linked inputs; the last coordinate is the age.
func RedshiftAtAgePropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnInvAge, RedshiftAtAge[T], true)
}

// ComovingVolumeBetweenU propagates the independent uncertainties of the model, z1 and z2.
func ComovingVolumeBetweenU[T Float](c *MeasuredCosmology[T], z1, z2 Measured[T]) (Uncertain[T], error) {
	k := coordinates(&c.plain, z1.Value)
	values := append(k[:7:7], z1.Value, z2.Value)
	s := append(c.stdDev[:7:7], z1.StdDev, z2.StdDev)
	p, err := propagateVolumeBetween(&c.plain, values, s, nil, false)
	return p.Output, err
}

// ComovingVolumeBetweenPropagate propagates linked inputs (nine coordinates) with the full gradient.
func ComovingVolumeBetweenPropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateVolumeBetween(c, values, stdDev, corr, true)
}

// volumeEnd propagates the enclosed volume of one end; end is the index (7 or 8) of its redshift.
func volumeEnd[T Float](tpl *Cosmology[T], values, stdDev []T, corr [][]T, end int) (Propagated[T], error) {
	pick := func(i int) int {
		if i < 7 {
			return i
		}
		return end
	}
	v, s := make([]T, 8), make([]T, 8)
	for i := range v {
		v[i], s[i] = values[pick(i)], stdDev[pick(i)]
	}
	var r [][]T
	if corr != nil {
		r = make([][]T, 8)
		for i := range r {
			r[i] = make([]T, 8)
			for j := range r[i] {
				r[i][j] = corr[pick(i)][pick(j)]
			}
		}
	}
	return propagateCosmo(tpl, v, s, r, fnVolume, ComovingVolume[T], true)
}

// propagateVolumeBetween is propagate_volume_between of src/uncertain/between.rs: the volume
// is the difference of two enclosed volumes, so its gradient is the difference of their gradients.
func propagateVolumeBetween[T Float](tpl *Cosmology[T], values, stdDev []T, corr [][]T, full bool) (Propagated[T], error) {
	var none Propagated[T]
	s, l, err := betweenInputs(values, stdDev, corr)
	if err != nil {
		return none, err
	}
	c, err := modelFrom(tpl, values[:8])
	if err != nil {
		return none, err
	}
	val, err := ComovingVolumeBetween(&c, values[7], values[8])
	if err != nil {
		return none, err
	}
	if !full && allZero(s) {
		return Propagated[T]{Output: Uncertain[T]{Value: val}, Gradient: make([]T, 9)}, nil
	}
	p1, err := volumeEnd(tpl, values, stdDev, corr, 7)
	if err != nil {
		return none, err
	}
	p2, err := volumeEnd(tpl, values, stdDev, corr, 8)
	if err != nil {
		return none, err
	}
	g := make([]float64, 9)
	for i := 0; i < 7; i++ {
		g[i] = float64(p2.Gradient[i]) - float64(p1.Gradient[i])
	}
	g[7], g[8] = -float64(p1.Gradient[7]), float64(p2.Gradient[7])
	for i, x := range g {
		if math.IsNaN(x) || math.IsInf(x, 0) {
			return none, unavailable(betweenNames[i])
		}
	}
	sd, err := deviation(g, s, l)
	if err != nil {
		return none, err
	}
	w := p1.Output.Warning
	if w == nil {
		w = p2.Output.Warning
	}
	v := toF64(values)
	for i := range v {
		if (i <= 4 || i >= 7) && s[i] > 0 && v[i]-2*s[i] < 0 {
			w = &Warning{Kind: NearLimit, Input: betweenNames[i]}
			break
		}
	}
	return finish(val, sd, g, w)
}
