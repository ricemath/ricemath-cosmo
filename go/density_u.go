package cosmo

// The U and Propagate forms of the density group, as src/density.rs. U takes the measured
// model and one measured redshift. Propagate takes the eight coordinates (h0, om0, ode0,
// t_cmb0, n_eff, w0, wa, z), their standard deviations and a correlation matrix (nil is the
// identity); its gradient is complete.

// OmegaMatterU propagates the independent uncertainties of the model and z through OmegaMatter.
func OmegaMatterU[T Float](c *MeasuredCosmology[T], z Measured[T]) (Uncertain[T], error) {
	return measuredU(c, z, fnMatter, OmegaMatter[T])
}

// OmegaMatterPropagate propagates linked inputs through OmegaMatter with the full gradient.
func OmegaMatterPropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnMatter, OmegaMatter[T], true)
}

// OmegaDarkEnergyU propagates the independent uncertainties through OmegaDarkEnergy.
func OmegaDarkEnergyU[T Float](c *MeasuredCosmology[T], z Measured[T]) (Uncertain[T], error) {
	return measuredU(c, z, fnDarkEnergy, OmegaDarkEnergy[T])
}

// OmegaDarkEnergyPropagate propagates linked inputs through OmegaDarkEnergy.
func OmegaDarkEnergyPropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnDarkEnergy, OmegaDarkEnergy[T], true)
}

// OmegaPhotonU propagates the independent uncertainties through OmegaPhoton.
func OmegaPhotonU[T Float](c *MeasuredCosmology[T], z Measured[T]) (Uncertain[T], error) {
	return measuredU(c, z, fnPhoton, OmegaPhoton[T])
}

// OmegaPhotonPropagate propagates linked inputs through OmegaPhoton.
func OmegaPhotonPropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnPhoton, OmegaPhoton[T], true)
}

// OmegaNeutrinoU propagates the independent uncertainties through OmegaNeutrino.
func OmegaNeutrinoU[T Float](c *MeasuredCosmology[T], z Measured[T]) (Uncertain[T], error) {
	return measuredU(c, z, fnNeutrino, OmegaNeutrino[T])
}

// OmegaNeutrinoPropagate propagates linked inputs through OmegaNeutrino.
func OmegaNeutrinoPropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnNeutrino, OmegaNeutrino[T], true)
}

// OmegaCurvatureU propagates the independent uncertainties through OmegaCurvature.
func OmegaCurvatureU[T Float](c *MeasuredCosmology[T], z Measured[T]) (Uncertain[T], error) {
	return measuredU(c, z, fnCurvature, OmegaCurvature[T])
}

// OmegaCurvaturePropagate propagates linked inputs through OmegaCurvature.
func OmegaCurvaturePropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnCurvature, OmegaCurvature[T], true)
}

// CriticalDensityU propagates the independent uncertainties through CriticalDensity.
func CriticalDensityU[T Float](c *MeasuredCosmology[T], z Measured[T]) (Uncertain[T], error) {
	return measuredU(c, z, fnCritical, CriticalDensity[T])
}

// CriticalDensityPropagate propagates linked inputs through CriticalDensity.
func CriticalDensityPropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnCritical, CriticalDensity[T], true)
}

// DarkEnergyDensityScaleU propagates the independent uncertainties through DarkEnergyDensityScale.
func DarkEnergyDensityScaleU[T Float](c *MeasuredCosmology[T], z Measured[T]) (Uncertain[T], error) {
	return measuredU(c, z, fnScale, DarkEnergyDensityScale[T])
}

// DarkEnergyDensityScalePropagate propagates linked inputs through DarkEnergyDensityScale.
func DarkEnergyDensityScalePropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnScale, DarkEnergyDensityScale[T], true)
}

// DarkEnergyWU propagates the independent uncertainties through DarkEnergyW.
func DarkEnergyWU[T Float](c *MeasuredCosmology[T], z Measured[T]) (Uncertain[T], error) {
	return measuredU(c, z, fnW, DarkEnergyW[T])
}

// DarkEnergyWPropagate propagates linked inputs through DarkEnergyW.
func DarkEnergyWPropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnW, DarkEnergyW[T], true)
}

// GrowthFactorU propagates the independent uncertainties through GrowthFactor.
func GrowthFactorU[T Float](c *MeasuredCosmology[T], z Measured[T]) (Uncertain[T], error) {
	return measuredU(c, z, fnGrowth, GrowthFactor[T])
}

// GrowthFactorPropagate propagates linked inputs through GrowthFactor.
func GrowthFactorPropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnGrowth, GrowthFactor[T], true)
}

// GrowthRateU propagates the independent uncertainties through GrowthRate.
func GrowthRateU[T Float](c *MeasuredCosmology[T], z Measured[T]) (Uncertain[T], error) {
	return measuredU(c, z, fnRate, GrowthRate[T])
}

// GrowthRatePropagate propagates linked inputs through GrowthRate.
func GrowthRatePropagate[T Float](c *Cosmology[T], values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return propagateCosmo(c, values, stdDev, corr, fnRate, GrowthRate[T], true)
}
