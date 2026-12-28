// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
// Each function calls the Java method of the same name. It does no calculation.
package com.ricemath.cosmo.kotlin

import com.ricemath.cosmo.Cosmo as JavaCosmo

/**
 * Calls `rm_cosmo_model`. See the user page for units.
 *
 * @param params model parameters
 * @return checked model values
 * @throws CosmoException if the C library rejects the call
 */
fun model(params: Params): ModelValues = JavaCosmo.model(params)

/**
 * Calls `rm_cosmo_model_f32`. See the user page for units.
 *
 * @param params model parameters
 * @return checked model values
 * @throws CosmoException if the C library rejects the call
 */
fun model(params: ParamsF32): ModelValuesF32 = JavaCosmo.model(params)

/**
 * Calls `rm_cosmo_e_function`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun eFunction(params: Params, z: Double): Double = JavaCosmo.eFunction(params, z)

/**
 * Calls `rm_cosmo_e_function_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun eFunction(params: ParamsF32, z: Float): Float = JavaCosmo.eFunction(params, z)

/**
 * Calls `rm_cosmo_inv_e_function`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun invEFunction(params: Params, z: Double): Double = JavaCosmo.invEFunction(params, z)

/**
 * Calls `rm_cosmo_inv_e_function_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun invEFunction(params: ParamsF32, z: Float): Float = JavaCosmo.invEFunction(params, z)

/**
 * Calls `rm_cosmo_hubble_parameter`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun hubbleParameter(params: Params, z: Double): Double = JavaCosmo.hubbleParameter(params, z)

/**
 * Calls `rm_cosmo_hubble_parameter_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun hubbleParameter(params: ParamsF32, z: Float): Float = JavaCosmo.hubbleParameter(params, z)

/**
 * Calls `rm_cosmo_comoving_distance`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun comovingDistance(params: Params, z: Double): Double = JavaCosmo.comovingDistance(params, z)

/**
 * Calls `rm_cosmo_comoving_distance_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun comovingDistance(params: ParamsF32, z: Float): Float = JavaCosmo.comovingDistance(params, z)

/**
 * Calls `rm_cosmo_luminosity_distance`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun luminosityDistance(params: Params, z: Double): Double =
    JavaCosmo.luminosityDistance(params, z)

/**
 * Calls `rm_cosmo_luminosity_distance_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun luminosityDistance(params: ParamsF32, z: Float): Float =
    JavaCosmo.luminosityDistance(params, z)

/**
 * Calls `rm_cosmo_angular_diameter_distance`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun angularDiameterDistance(params: Params, z: Double): Double =
    JavaCosmo.angularDiameterDistance(params, z)

/**
 * Calls `rm_cosmo_angular_diameter_distance_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun angularDiameterDistance(params: ParamsF32, z: Float): Float =
    JavaCosmo.angularDiameterDistance(params, z)

/**
 * Calls `rm_cosmo_omega_matter`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun omegaMatter(params: Params, z: Double): Double = JavaCosmo.omegaMatter(params, z)

/**
 * Calls `rm_cosmo_omega_matter_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun omegaMatter(params: ParamsF32, z: Float): Float = JavaCosmo.omegaMatter(params, z)

/**
 * Calls `rm_cosmo_omega_dark_energy`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun omegaDarkEnergy(params: Params, z: Double): Double = JavaCosmo.omegaDarkEnergy(params, z)

/**
 * Calls `rm_cosmo_omega_dark_energy_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun omegaDarkEnergy(params: ParamsF32, z: Float): Float = JavaCosmo.omegaDarkEnergy(params, z)

/**
 * Calls `rm_cosmo_omega_photon`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun omegaPhoton(params: Params, z: Double): Double = JavaCosmo.omegaPhoton(params, z)

/**
 * Calls `rm_cosmo_omega_photon_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun omegaPhoton(params: ParamsF32, z: Float): Float = JavaCosmo.omegaPhoton(params, z)

/**
 * Calls `rm_cosmo_omega_neutrino`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun omegaNeutrino(params: Params, z: Double): Double = JavaCosmo.omegaNeutrino(params, z)

/**
 * Calls `rm_cosmo_omega_neutrino_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun omegaNeutrino(params: ParamsF32, z: Float): Float = JavaCosmo.omegaNeutrino(params, z)

/**
 * Calls `rm_cosmo_omega_curvature`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun omegaCurvature(params: Params, z: Double): Double = JavaCosmo.omegaCurvature(params, z)

/**
 * Calls `rm_cosmo_omega_curvature_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun omegaCurvature(params: ParamsF32, z: Float): Float = JavaCosmo.omegaCurvature(params, z)

/**
 * Calls `rm_cosmo_dark_energy_density_scale`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun darkEnergyDensityScale(params: Params, z: Double): Double =
    JavaCosmo.darkEnergyDensityScale(params, z)

/**
 * Calls `rm_cosmo_dark_energy_density_scale_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun darkEnergyDensityScale(params: ParamsF32, z: Float): Float =
    JavaCosmo.darkEnergyDensityScale(params, z)

/**
 * Calls `rm_cosmo_dark_energy_w`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun darkEnergyW(params: Params, z: Double): Double = JavaCosmo.darkEnergyW(params, z)

/**
 * Calls `rm_cosmo_dark_energy_w_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun darkEnergyW(params: ParamsF32, z: Float): Float = JavaCosmo.darkEnergyW(params, z)

/**
 * Calls `rm_cosmo_critical_density`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun criticalDensity(params: Params, z: Double): Double = JavaCosmo.criticalDensity(params, z)

/**
 * Calls `rm_cosmo_critical_density_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun criticalDensity(params: ParamsF32, z: Float): Float = JavaCosmo.criticalDensity(params, z)

/**
 * Calls `rm_cosmo_lookback_time`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun lookbackTime(params: Params, z: Double): Double = JavaCosmo.lookbackTime(params, z)

/**
 * Calls `rm_cosmo_lookback_time_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun lookbackTime(params: ParamsF32, z: Float): Float = JavaCosmo.lookbackTime(params, z)

/**
 * Calls `rm_cosmo_age`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun age(params: Params, z: Double): Double = JavaCosmo.age(params, z)

/**
 * Calls `rm_cosmo_age_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun age(params: ParamsF32, z: Float): Float = JavaCosmo.age(params, z)

/**
 * Calls `rm_cosmo_transverse_comoving_distance`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun transverseComovingDistance(params: Params, z: Double): Double =
    JavaCosmo.transverseComovingDistance(params, z)

/**
 * Calls `rm_cosmo_transverse_comoving_distance_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun transverseComovingDistance(params: ParamsF32, z: Float): Float =
    JavaCosmo.transverseComovingDistance(params, z)

/**
 * Calls `rm_cosmo_comoving_volume`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun comovingVolume(params: Params, z: Double): Double = JavaCosmo.comovingVolume(params, z)

/**
 * Calls `rm_cosmo_comoving_volume_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun comovingVolume(params: ParamsF32, z: Float): Float = JavaCosmo.comovingVolume(params, z)

/**
 * Calls `rm_cosmo_differential_comoving_volume`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun differentialComovingVolume(params: Params, z: Double): Double =
    JavaCosmo.differentialComovingVolume(params, z)

/**
 * Calls `rm_cosmo_differential_comoving_volume_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun differentialComovingVolume(params: ParamsF32, z: Float): Float =
    JavaCosmo.differentialComovingVolume(params, z)

/**
 * Calls `rm_cosmo_distance_modulus`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun distanceModulus(params: Params, z: Double): Double = JavaCosmo.distanceModulus(params, z)

/**
 * Calls `rm_cosmo_distance_modulus_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun distanceModulus(params: ParamsF32, z: Float): Float = JavaCosmo.distanceModulus(params, z)

/**
 * Calls `rm_cosmo_proper_kpc_per_arcmin`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun properKpcPerArcmin(params: Params, z: Double): Double =
    JavaCosmo.properKpcPerArcmin(params, z)

/**
 * Calls `rm_cosmo_proper_kpc_per_arcmin_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun properKpcPerArcmin(params: ParamsF32, z: Float): Float =
    JavaCosmo.properKpcPerArcmin(params, z)

/**
 * Calls `rm_cosmo_comoving_kpc_per_arcmin`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun comovingKpcPerArcmin(params: Params, z: Double): Double =
    JavaCosmo.comovingKpcPerArcmin(params, z)

/**
 * Calls `rm_cosmo_comoving_kpc_per_arcmin_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun comovingKpcPerArcmin(params: ParamsF32, z: Float): Float =
    JavaCosmo.comovingKpcPerArcmin(params, z)

/**
 * Calls `rm_cosmo_hubble_time`. See the user page for units.
 *
 * @param params model parameters
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun hubbleTime(params: Params): Double = JavaCosmo.hubbleTime(params)

/**
 * Calls `rm_cosmo_hubble_time_f32`. See the user page for units.
 *
 * @param params model parameters
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun hubbleTime(params: ParamsF32): Float = JavaCosmo.hubbleTime(params)

/**
 * Calls `rm_cosmo_hubble_distance`. See the user page for units.
 *
 * @param params model parameters
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun hubbleDistance(params: Params): Double = JavaCosmo.hubbleDistance(params)

/**
 * Calls `rm_cosmo_hubble_distance_f32`. See the user page for units.
 *
 * @param params model parameters
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun hubbleDistance(params: ParamsF32): Float = JavaCosmo.hubbleDistance(params)

/**
 * Calls `rm_cosmo_comoving_distance_between`. See the user page for units.
 *
 * @param params model parameters
 * @param z1 dimensionless redshift
 * @param z2 dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun comovingDistanceBetween(params: Params, z1: Double, z2: Double): Double =
    JavaCosmo.comovingDistanceBetween(params, z1, z2)

/**
 * Calls `rm_cosmo_comoving_distance_between_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z1 dimensionless redshift
 * @param z2 dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun comovingDistanceBetween(params: ParamsF32, z1: Float, z2: Float): Float =
    JavaCosmo.comovingDistanceBetween(params, z1, z2)

/**
 * Calls `rm_cosmo_angular_diameter_distance_between`. See the user page for units.
 *
 * @param params model parameters
 * @param z1 dimensionless redshift
 * @param z2 dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun angularDiameterDistanceBetween(params: Params, z1: Double, z2: Double): Double =
    JavaCosmo.angularDiameterDistanceBetween(params, z1, z2)

/**
 * Calls `rm_cosmo_angular_diameter_distance_between_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z1 dimensionless redshift
 * @param z2 dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun angularDiameterDistanceBetween(params: ParamsF32, z1: Float, z2: Float): Float =
    JavaCosmo.angularDiameterDistanceBetween(params, z1, z2)

/**
 * Calls `rm_cosmo_redshift_at_comoving_distance`. See the user page for units.
 *
 * @param params model parameters
 * @param value target value in the forward function units
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun redshiftAtComovingDistance(params: Params, value: Double): Double =
    JavaCosmo.redshiftAtComovingDistance(params, value)

/**
 * Calls `rm_cosmo_redshift_at_comoving_distance_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param value target value in the forward function units
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun redshiftAtComovingDistance(params: ParamsF32, value: Float): Float =
    JavaCosmo.redshiftAtComovingDistance(params, value)

/**
 * Calls `rm_cosmo_redshift_at_luminosity_distance`. See the user page for units.
 *
 * @param params model parameters
 * @param value target value in the forward function units
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun redshiftAtLuminosityDistance(params: Params, value: Double): Double =
    JavaCosmo.redshiftAtLuminosityDistance(params, value)

/**
 * Calls `rm_cosmo_redshift_at_luminosity_distance_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param value target value in the forward function units
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun redshiftAtLuminosityDistance(params: ParamsF32, value: Float): Float =
    JavaCosmo.redshiftAtLuminosityDistance(params, value)

/**
 * Calls `rm_cosmo_redshift_at_distance_modulus`. See the user page for units.
 *
 * @param params model parameters
 * @param value target value in the forward function units
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun redshiftAtDistanceModulus(params: Params, value: Double): Double =
    JavaCosmo.redshiftAtDistanceModulus(params, value)

/**
 * Calls `rm_cosmo_redshift_at_distance_modulus_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param value target value in the forward function units
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun redshiftAtDistanceModulus(params: ParamsF32, value: Float): Float =
    JavaCosmo.redshiftAtDistanceModulus(params, value)

/**
 * Calls `rm_cosmo_redshift_at_lookback_time`. See the user page for units.
 *
 * @param params model parameters
 * @param value target value in the forward function units
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun redshiftAtLookbackTime(params: Params, value: Double): Double =
    JavaCosmo.redshiftAtLookbackTime(params, value)

/**
 * Calls `rm_cosmo_redshift_at_lookback_time_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param value target value in the forward function units
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun redshiftAtLookbackTime(params: ParamsF32, value: Float): Float =
    JavaCosmo.redshiftAtLookbackTime(params, value)

/**
 * Calls `rm_cosmo_redshift_at_age`. See the user page for units.
 *
 * @param params model parameters
 * @param value target value in the forward function units
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun redshiftAtAge(params: Params, value: Double): Double = JavaCosmo.redshiftAtAge(params, value)

/**
 * Calls `rm_cosmo_redshift_at_age_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param value target value in the forward function units
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun redshiftAtAge(params: ParamsF32, value: Float): Float =
    JavaCosmo.redshiftAtAge(params, value)

/**
 * Calls `rm_cosmo_growth_factor`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun growthFactor(params: Params, z: Double): Double = JavaCosmo.growthFactor(params, z)

/**
 * Calls `rm_cosmo_growth_factor_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun growthFactor(params: ParamsF32, z: Float): Float = JavaCosmo.growthFactor(params, z)

/**
 * Calls `rm_cosmo_growth_rate`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun growthRate(params: Params, z: Double): Double = JavaCosmo.growthRate(params, z)

/**
 * Calls `rm_cosmo_growth_rate_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun growthRate(params: ParamsF32, z: Float): Float = JavaCosmo.growthRate(params, z)

/**
 * Calls `rm_cosmo_particle_horizon`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun particleHorizon(params: Params, z: Double): Double = JavaCosmo.particleHorizon(params, z)

/**
 * Calls `rm_cosmo_particle_horizon_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun particleHorizon(params: ParamsF32, z: Float): Float = JavaCosmo.particleHorizon(params, z)

/**
 * Calls `rm_cosmo_sound_horizon`. See the user page for units.
 *
 * @param params model parameters
 * @param ob0 baryon density fraction
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun soundHorizon(params: Params, ob0: Double, z: Double): Double =
    JavaCosmo.soundHorizon(params, ob0, z)

/**
 * Calls `rm_cosmo_sound_horizon_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param ob0 baryon density fraction
 * @param z dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun soundHorizon(params: ParamsF32, ob0: Float, z: Float): Float =
    JavaCosmo.soundHorizon(params, ob0, z)

/**
 * Calls `rm_cosmo_comoving_volume_between`. See the user page for units.
 *
 * @param params model parameters
 * @param z1 dimensionless redshift
 * @param z2 dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun comovingVolumeBetween(params: Params, z1: Double, z2: Double): Double =
    JavaCosmo.comovingVolumeBetween(params, z1, z2)

/**
 * Calls `rm_cosmo_comoving_volume_between_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z1 dimensionless redshift
 * @param z2 dimensionless redshift
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun comovingVolumeBetween(params: ParamsF32, z1: Float, z2: Float): Float =
    JavaCosmo.comovingVolumeBetween(params, z1, z2)

/**
 * Calls `rm_cosmo_power_spectrum_eh98`. See the user page for units.
 *
 * @param params model parameters
 * @param k wave number in h/Mpc
 * @param z dimensionless redshift
 * @param nS spectral index
 * @param amplitude amplitude in (Mpc/h)^(3+n_s)
 * @param omegaB baryon density fraction
 * @param tCmb CMB temperature in K
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun powerSpectrumEh98(params: Params, k: Double, z: Double, nS: Double, amplitude: Double, omegaB: Double, tCmb: Double): Double =
    JavaCosmo.powerSpectrumEh98(params, k, z, nS, amplitude, omegaB, tCmb)

/**
 * Calls `rm_cosmo_power_spectrum_eh98_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param k wave number in h/Mpc
 * @param z dimensionless redshift
 * @param nS spectral index
 * @param amplitude amplitude in (Mpc/h)^(3+n_s)
 * @param omegaB baryon density fraction
 * @param tCmb CMB temperature in K
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun powerSpectrumEh98(params: ParamsF32, k: Float, z: Float, nS: Float, amplitude: Float, omegaB: Float, tCmb: Float): Float =
    JavaCosmo.powerSpectrumEh98(params, k, z, nS, amplitude, omegaB, tCmb)

/**
 * Calls `rm_cosmo_sigma8_from_amplitude`. See the user page for units.
 *
 * @param params model parameters
 * @param nS spectral index
 * @param amplitude amplitude in (Mpc/h)^(3+n_s)
 * @param omegaB baryon density fraction
 * @param tCmb CMB temperature in K
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun sigma8FromAmplitude(params: Params, nS: Double, amplitude: Double, omegaB: Double, tCmb: Double): Double =
    JavaCosmo.sigma8FromAmplitude(params, nS, amplitude, omegaB, tCmb)

/**
 * Calls `rm_cosmo_sigma8_from_amplitude_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param nS spectral index
 * @param amplitude amplitude in (Mpc/h)^(3+n_s)
 * @param omegaB baryon density fraction
 * @param tCmb CMB temperature in K
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun sigma8FromAmplitude(params: ParamsF32, nS: Float, amplitude: Float, omegaB: Float, tCmb: Float): Float =
    JavaCosmo.sigma8FromAmplitude(params, nS, amplitude, omegaB, tCmb)

/**
 * Calls `rm_cosmo_amplitude_from_sigma8`. See the user page for units.
 *
 * @param params model parameters
 * @param nS spectral index
 * @param sigma8 dimensionless sigma8 at z = 0
 * @param omegaB baryon density fraction
 * @param tCmb CMB temperature in K
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun amplitudeFromSigma8(params: Params, nS: Double, sigma8: Double, omegaB: Double, tCmb: Double): Double =
    JavaCosmo.amplitudeFromSigma8(params, nS, sigma8, omegaB, tCmb)

/**
 * Calls `rm_cosmo_amplitude_from_sigma8_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param nS spectral index
 * @param sigma8 dimensionless sigma8 at z = 0
 * @param omegaB baryon density fraction
 * @param tCmb CMB temperature in K
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun amplitudeFromSigma8(params: ParamsF32, nS: Float, sigma8: Float, omegaB: Float, tCmb: Float): Float =
    JavaCosmo.amplitudeFromSigma8(params, nS, sigma8, omegaB, tCmb)

/**
 * Calls `rm_cosmo_transfer_eh98`. See the user page for units.
 *
 * @param k wave number in h/Mpc
 * @param omegaM matter density fraction
 * @param omegaB baryon density fraction
 * @param h dimensionless Hubble parameter
 * @param tCmb CMB temperature in K
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun transferEh98(k: Double, omegaM: Double, omegaB: Double, h: Double, tCmb: Double): Double =
    JavaCosmo.transferEh98(k, omegaM, omegaB, h, tCmb)

/**
 * Calls `rm_cosmo_transfer_eh98_f32`. See the user page for units.
 *
 * @param k wave number in h/Mpc
 * @param omegaM matter density fraction
 * @param omegaB baryon density fraction
 * @param h dimensionless Hubble parameter
 * @param tCmb CMB temperature in K
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun transferEh98(k: Float, omegaM: Float, omegaB: Float, h: Float, tCmb: Float): Float =
    JavaCosmo.transferEh98(k, omegaM, omegaB, h, tCmb)

/**
 * Calls `rm_cosmo_transfer_eh98_nowiggle`. See the user page for units.
 *
 * @param k wave number in h/Mpc
 * @param omegaM matter density fraction
 * @param omegaB baryon density fraction
 * @param h dimensionless Hubble parameter
 * @param tCmb CMB temperature in K
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun transferEh98Nowiggle(k: Double, omegaM: Double, omegaB: Double, h: Double, tCmb: Double): Double =
    JavaCosmo.transferEh98Nowiggle(k, omegaM, omegaB, h, tCmb)

/**
 * Calls `rm_cosmo_transfer_eh98_nowiggle_f32`. See the user page for units.
 *
 * @param k wave number in h/Mpc
 * @param omegaM matter density fraction
 * @param omegaB baryon density fraction
 * @param h dimensionless Hubble parameter
 * @param tCmb CMB temperature in K
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun transferEh98Nowiggle(k: Float, omegaM: Float, omegaB: Float, h: Float, tCmb: Float): Float =
    JavaCosmo.transferEh98Nowiggle(k, omegaM, omegaB, h, tCmb)

/**
 * Calls `rm_cosmo_recombination_redshift_hs96`. See the user page for units.
 *
 * @param baryonH2 physical baryon density Omega_b h^2
 * @param matterH2 physical matter density Omega_m h^2
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun recombinationRedshiftHs96(baryonH2: Double, matterH2: Double): Double =
    JavaCosmo.recombinationRedshiftHs96(baryonH2, matterH2)

/**
 * Calls `rm_cosmo_recombination_redshift_hs96_f32`. See the user page for units.
 *
 * @param baryonH2 physical baryon density Omega_b h^2
 * @param matterH2 physical matter density Omega_m h^2
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun recombinationRedshiftHs96(baryonH2: Float, matterH2: Float): Float =
    JavaCosmo.recombinationRedshiftHs96(baryonH2, matterH2)

/**
 * Calls `rm_cosmo_drag_redshift_eh98`. See the user page for units.
 *
 * @param baryonH2 physical baryon density Omega_b h^2
 * @param matterH2 physical matter density Omega_m h^2
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun dragRedshiftEh98(baryonH2: Double, matterH2: Double): Double =
    JavaCosmo.dragRedshiftEh98(baryonH2, matterH2)

/**
 * Calls `rm_cosmo_drag_redshift_eh98_f32`. See the user page for units.
 *
 * @param baryonH2 physical baryon density Omega_b h^2
 * @param matterH2 physical matter density Omega_m h^2
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun dragRedshiftEh98(baryonH2: Float, matterH2: Float): Float =
    JavaCosmo.dragRedshiftEh98(baryonH2, matterH2)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_e_function_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param z the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun eFunction(params: Params, z: Measured): Uncertain = JavaCosmo.eFunction(params, z)

/**
 * Calls `rm_cosmo_e_function_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun eFunctionPropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.eFunctionPropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_inv_e_function_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param z the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun invEFunction(params: Params, z: Measured): Uncertain = JavaCosmo.invEFunction(params, z)

/**
 * Calls `rm_cosmo_inv_e_function_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun invEFunctionPropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.invEFunctionPropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_hubble_parameter_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param z the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun hubbleParameter(params: Params, z: Measured): Uncertain =
    JavaCosmo.hubbleParameter(params, z)

/**
 * Calls `rm_cosmo_hubble_parameter_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun hubbleParameterPropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.hubbleParameterPropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_comoving_distance_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param z the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun comovingDistance(params: Params, z: Measured): Uncertain =
    JavaCosmo.comovingDistance(params, z)

/**
 * Calls `rm_cosmo_comoving_distance_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun comovingDistancePropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.comovingDistancePropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_luminosity_distance_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param z the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun luminosityDistance(params: Params, z: Measured): Uncertain =
    JavaCosmo.luminosityDistance(params, z)

/**
 * Calls `rm_cosmo_luminosity_distance_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun luminosityDistancePropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.luminosityDistancePropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_angular_diameter_distance_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param z the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun angularDiameterDistance(params: Params, z: Measured): Uncertain =
    JavaCosmo.angularDiameterDistance(params, z)

/**
 * Calls `rm_cosmo_angular_diameter_distance_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun angularDiameterDistancePropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.angularDiameterDistancePropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_omega_matter_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param z the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun omegaMatter(params: Params, z: Measured): Uncertain = JavaCosmo.omegaMatter(params, z)

/**
 * Calls `rm_cosmo_omega_matter_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun omegaMatterPropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.omegaMatterPropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_omega_dark_energy_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param z the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun omegaDarkEnergy(params: Params, z: Measured): Uncertain =
    JavaCosmo.omegaDarkEnergy(params, z)

/**
 * Calls `rm_cosmo_omega_dark_energy_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun omegaDarkEnergyPropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.omegaDarkEnergyPropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_omega_photon_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param z the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun omegaPhoton(params: Params, z: Measured): Uncertain = JavaCosmo.omegaPhoton(params, z)

/**
 * Calls `rm_cosmo_omega_photon_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun omegaPhotonPropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.omegaPhotonPropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_omega_neutrino_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param z the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun omegaNeutrino(params: Params, z: Measured): Uncertain = JavaCosmo.omegaNeutrino(params, z)

/**
 * Calls `rm_cosmo_omega_neutrino_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun omegaNeutrinoPropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.omegaNeutrinoPropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_omega_curvature_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param z the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun omegaCurvature(params: Params, z: Measured): Uncertain = JavaCosmo.omegaCurvature(params, z)

/**
 * Calls `rm_cosmo_omega_curvature_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun omegaCurvaturePropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.omegaCurvaturePropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_dark_energy_density_scale_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param z the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun darkEnergyDensityScale(params: Params, z: Measured): Uncertain =
    JavaCosmo.darkEnergyDensityScale(params, z)

/**
 * Calls `rm_cosmo_dark_energy_density_scale_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun darkEnergyDensityScalePropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.darkEnergyDensityScalePropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_dark_energy_w_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param z the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun darkEnergyW(params: Params, z: Measured): Uncertain = JavaCosmo.darkEnergyW(params, z)

/**
 * Calls `rm_cosmo_dark_energy_w_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun darkEnergyWPropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.darkEnergyWPropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_critical_density_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param z the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun criticalDensity(params: Params, z: Measured): Uncertain =
    JavaCosmo.criticalDensity(params, z)

/**
 * Calls `rm_cosmo_critical_density_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun criticalDensityPropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.criticalDensityPropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_lookback_time_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param z the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun lookbackTime(params: Params, z: Measured): Uncertain = JavaCosmo.lookbackTime(params, z)

/**
 * Calls `rm_cosmo_lookback_time_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun lookbackTimePropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.lookbackTimePropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_age_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param z the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun age(params: Params, z: Measured): Uncertain = JavaCosmo.age(params, z)

/**
 * Calls `rm_cosmo_age_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun agePropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.agePropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_transverse_comoving_distance_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param z the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun transverseComovingDistance(params: Params, z: Measured): Uncertain =
    JavaCosmo.transverseComovingDistance(params, z)

/**
 * Calls `rm_cosmo_transverse_comoving_distance_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun transverseComovingDistancePropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.transverseComovingDistancePropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_comoving_volume_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param z the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun comovingVolume(params: Params, z: Measured): Uncertain = JavaCosmo.comovingVolume(params, z)

/**
 * Calls `rm_cosmo_comoving_volume_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun comovingVolumePropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.comovingVolumePropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_differential_comoving_volume_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param z the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun differentialComovingVolume(params: Params, z: Measured): Uncertain =
    JavaCosmo.differentialComovingVolume(params, z)

/**
 * Calls `rm_cosmo_differential_comoving_volume_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun differentialComovingVolumePropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.differentialComovingVolumePropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_distance_modulus_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param z the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun distanceModulus(params: Params, z: Measured): Uncertain =
    JavaCosmo.distanceModulus(params, z)

/**
 * Calls `rm_cosmo_distance_modulus_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun distanceModulusPropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.distanceModulusPropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_proper_kpc_per_arcmin_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param z the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun properKpcPerArcmin(params: Params, z: Measured): Uncertain =
    JavaCosmo.properKpcPerArcmin(params, z)

/**
 * Calls `rm_cosmo_proper_kpc_per_arcmin_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun properKpcPerArcminPropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.properKpcPerArcminPropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_comoving_kpc_per_arcmin_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param z the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun comovingKpcPerArcmin(params: Params, z: Measured): Uncertain =
    JavaCosmo.comovingKpcPerArcmin(params, z)

/**
 * Calls `rm_cosmo_comoving_kpc_per_arcmin_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun comovingKpcPerArcminPropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.comovingKpcPerArcminPropagate(params, value, stdDev, corr)

/**
 * Calls `rm_cosmo_hubble_time_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 7 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 7 by 7 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun hubbleTimePropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.hubbleTimePropagate(params, value, stdDev, corr)

/**
 * Calls `rm_cosmo_hubble_distance_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 7 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 7 by 7 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun hubbleDistancePropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.hubbleDistancePropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_comoving_distance_between_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param z1 the input with its standard deviation
 * @param z2 the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun comovingDistanceBetween(params: Params, z1: Measured, z2: Measured): Uncertain =
    JavaCosmo.comovingDistanceBetween(params, z1, z2)

/**
 * Calls `rm_cosmo_comoving_distance_between_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 9 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 9 by 9 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun comovingDistanceBetweenPropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.comovingDistanceBetweenPropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_angular_diameter_distance_between_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param z1 the input with its standard deviation
 * @param z2 the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun angularDiameterDistanceBetween(params: Params, z1: Measured, z2: Measured): Uncertain =
    JavaCosmo.angularDiameterDistanceBetween(params, z1, z2)

/**
 * Calls `rm_cosmo_angular_diameter_distance_between_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 9 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 9 by 9 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun angularDiameterDistanceBetweenPropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.angularDiameterDistanceBetweenPropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_redshift_at_comoving_distance_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param value the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun redshiftAtComovingDistance(params: Params, value: Measured): Uncertain =
    JavaCosmo.redshiftAtComovingDistance(params, value)

/**
 * Calls `rm_cosmo_redshift_at_comoving_distance_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun redshiftAtComovingDistancePropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.redshiftAtComovingDistancePropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_redshift_at_luminosity_distance_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param value the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun redshiftAtLuminosityDistance(params: Params, value: Measured): Uncertain =
    JavaCosmo.redshiftAtLuminosityDistance(params, value)

/**
 * Calls `rm_cosmo_redshift_at_luminosity_distance_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun redshiftAtLuminosityDistancePropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.redshiftAtLuminosityDistancePropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_redshift_at_distance_modulus_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param value the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun redshiftAtDistanceModulus(params: Params, value: Measured): Uncertain =
    JavaCosmo.redshiftAtDistanceModulus(params, value)

/**
 * Calls `rm_cosmo_redshift_at_distance_modulus_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun redshiftAtDistanceModulusPropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.redshiftAtDistanceModulusPropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_redshift_at_lookback_time_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param value the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun redshiftAtLookbackTime(params: Params, value: Measured): Uncertain =
    JavaCosmo.redshiftAtLookbackTime(params, value)

/**
 * Calls `rm_cosmo_redshift_at_lookback_time_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun redshiftAtLookbackTimePropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.redshiftAtLookbackTimePropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_redshift_at_age_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param value the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun redshiftAtAge(params: Params, value: Measured): Uncertain =
    JavaCosmo.redshiftAtAge(params, value)

/**
 * Calls `rm_cosmo_redshift_at_age_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun redshiftAtAgePropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.redshiftAtAgePropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_growth_factor_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param z the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun growthFactor(params: Params, z: Measured): Uncertain = JavaCosmo.growthFactor(params, z)

/**
 * Calls `rm_cosmo_growth_factor_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun growthFactorPropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.growthFactorPropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_growth_rate_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param z the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun growthRate(params: Params, z: Measured): Uncertain = JavaCosmo.growthRate(params, z)

/**
 * Calls `rm_cosmo_growth_rate_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun growthRatePropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.growthRatePropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_particle_horizon_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param z the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun particleHorizon(params: Params, z: Measured): Uncertain =
    JavaCosmo.particleHorizon(params, z)

/**
 * Calls `rm_cosmo_particle_horizon_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun particleHorizonPropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.particleHorizonPropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_sound_horizon_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param ob0 the input with its standard deviation
 * @param z the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun soundHorizon(params: Params, ob0: Measured, z: Measured): Uncertain =
    JavaCosmo.soundHorizon(params, ob0, z)

/**
 * Calls `rm_cosmo_sound_horizon_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 9 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 9 by 9 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun soundHorizonPropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.soundHorizonPropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_comoving_volume_between_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param z1 the input with its standard deviation
 * @param z2 the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun comovingVolumeBetween(params: Params, z1: Measured, z2: Measured): Uncertain =
    JavaCosmo.comovingVolumeBetween(params, z1, z2)

/**
 * Calls `rm_cosmo_comoving_volume_between_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 9 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 9 by 9 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun comovingVolumeBetweenPropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.comovingVolumeBetweenPropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_power_spectrum_eh98_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param k the input with its standard deviation
 * @param z the input with its standard deviation
 * @param nS the input with its standard deviation
 * @param amplitude the input with its standard deviation
 * @param omegaB the input with its standard deviation
 * @param tCmb the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun powerSpectrumEh98(params: Params, k: Measured, z: Measured, nS: Measured, amplitude: Measured, omegaB: Measured, tCmb: Measured): Uncertain =
    JavaCosmo.powerSpectrumEh98(params, k, z, nS, amplitude, omegaB, tCmb)

/**
 * Calls `rm_cosmo_power_spectrum_eh98_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 13 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 13 by 13 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun powerSpectrumEh98Propagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.powerSpectrumEh98Propagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_sigma8_from_amplitude_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param nS the input with its standard deviation
 * @param amplitude the input with its standard deviation
 * @param omegaB the input with its standard deviation
 * @param tCmb the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun sigma8FromAmplitude(params: Params, nS: Measured, amplitude: Measured, omegaB: Measured, tCmb: Measured): Uncertain =
    JavaCosmo.sigma8FromAmplitude(params, nS, amplitude, omegaB, tCmb)

/**
 * Calls `rm_cosmo_sigma8_from_amplitude_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 11 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 11 by 11 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun sigma8FromAmplitudePropagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.sigma8FromAmplitudePropagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_amplitude_from_sigma8_propagate` with independent inputs and exact model fields.
 *
 * @param params model parameters
 * @param nS the input with its standard deviation
 * @param sigma8 the input with its standard deviation
 * @param omegaB the input with its standard deviation
 * @param tCmb the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun amplitudeFromSigma8(params: Params, nS: Measured, sigma8: Measured, omegaB: Measured, tCmb: Measured): Uncertain =
    JavaCosmo.amplitudeFromSigma8(params, nS, sigma8, omegaB, tCmb)

/**
 * Calls `rm_cosmo_amplitude_from_sigma8_propagate` with arrays and a correlation matrix.
 *
 * @param params model parameters
 * @param value the 11 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 11 by 11 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun amplitudeFromSigma8Propagate(params: Params, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.amplitudeFromSigma8Propagate(params, value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_transfer_eh98_propagate` with independent inputs and exact model fields.
 *
 * @param k the input with its standard deviation
 * @param omegaM the input with its standard deviation
 * @param omegaB the input with its standard deviation
 * @param h the input with its standard deviation
 * @param tCmb the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun transferEh98(k: Measured, omegaM: Measured, omegaB: Measured, h: Measured, tCmb: Measured): Uncertain =
    JavaCosmo.transferEh98(k, omegaM, omegaB, h, tCmb)

/**
 * Calls `rm_cosmo_transfer_eh98_propagate` with arrays and a correlation matrix.
 *
 * @param value the 5 numbers of the C call
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 5 by 5 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun transferEh98Propagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.transferEh98Propagate(value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_transfer_eh98_nowiggle_propagate` with independent inputs and exact model fields.
 *
 * @param k the input with its standard deviation
 * @param omegaM the input with its standard deviation
 * @param omegaB the input with its standard deviation
 * @param h the input with its standard deviation
 * @param tCmb the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun transferEh98Nowiggle(k: Measured, omegaM: Measured, omegaB: Measured, h: Measured, tCmb: Measured): Uncertain =
    JavaCosmo.transferEh98Nowiggle(k, omegaM, omegaB, h, tCmb)

/**
 * Calls `rm_cosmo_transfer_eh98_nowiggle_propagate` with arrays and a correlation matrix.
 *
 * @param value the 5 numbers of the C call
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 5 by 5 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun transferEh98NowigglePropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.transferEh98NowigglePropagate(value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_recombination_redshift_hs96_propagate` with independent inputs and exact model fields.
 *
 * @param baryonH2 the input with its standard deviation
 * @param matterH2 the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun recombinationRedshiftHs96(baryonH2: Measured, matterH2: Measured): Uncertain =
    JavaCosmo.recombinationRedshiftHs96(baryonH2, matterH2)

/**
 * Calls `rm_cosmo_recombination_redshift_hs96_propagate` with arrays and a correlation matrix.
 *
 * @param value the 2 numbers of the C call
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 2 by 2 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun recombinationRedshiftHs96Propagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.recombinationRedshiftHs96Propagate(value, stdDev, corr)

/**
 * Same as the plain method with every real input measured; calls `rm_cosmo_drag_redshift_eh98_propagate` with independent inputs and exact model fields.
 *
 * @param baryonH2 the input with its standard deviation
 * @param matterH2 the input with its standard deviation
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 */
fun dragRedshiftEh98(baryonH2: Measured, matterH2: Measured): Uncertain =
    JavaCosmo.dragRedshiftEh98(baryonH2, matterH2)

/**
 * Calls `rm_cosmo_drag_redshift_eh98_propagate` with arrays and a correlation matrix.
 *
 * @param value the 2 numbers of the C call
 * @param stdDev the standard deviations in the same order, zero for an exact input
 * @param corr the 2 by 2 correlation matrix in row-major order, or null for independent inputs
 * @return the plain result, its standard deviation, the gradient and any warnings
 * @throws CosmoException if the C library rejects the call
 * @throws IllegalArgumentException if an array has the wrong length
 */
fun dragRedshiftEh98Propagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Uncertain =
    JavaCosmo.dragRedshiftEh98Propagate(value, stdDev, corr)

/**
 * Returns the native library version.
 *
 * @return semantic version string
 */
fun version(): String = JavaCosmo.version()

/**
 * Names a C status kind.
 *
 * @param status C status kind
 * @return readable status name
 */
fun statusName(status: Int): String = JavaCosmo.statusName(status)

/**
 * Decodes a C error code.
 *
 * @param code C error code
 * @return error kind enum
 */
fun errorKind(code: Int): com.ricemath.cosmo.CosmoException.Kind = JavaCosmo.errorKind(code)

/**
 * Names the kind in a C error code.
 *
 * @param code C error code
 * @return readable kind name
 */
fun errorKindName(code: Int): String = JavaCosmo.errorKindName(code)

/**
 * Calls `rm_cosmo_proper_kpc_per_arcsec`. See the user page for units.
 *
 * @param params model parameters
 * @param z input, see the user page for its unit
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun properKpcPerArcsec(params: Params, z: Double): Double =
    JavaCosmo.properKpcPerArcsec(params, z)

/**
 * Calls `rm_cosmo_proper_kpc_per_arcsec_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z input, see the user page for its unit
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun properKpcPerArcsec(params: ParamsF32, z: Float): Float =
    JavaCosmo.properKpcPerArcsec(params, z)

/**
 * Calls `rm_cosmo_lookback_time_between`. See the user page for units.
 *
 * @param params model parameters
 * @param z1 input, see the user page for its unit
 * @param z2 input, see the user page for its unit
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun lookbackTimeBetween(params: Params, z1: Double, z2: Double): Double =
    JavaCosmo.lookbackTimeBetween(params, z1, z2)

/**
 * Calls `rm_cosmo_lookback_time_between_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z1 input, see the user page for its unit
 * @param z2 input, see the user page for its unit
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun lookbackTimeBetween(params: ParamsF32, z1: Float, z2: Float): Float =
    JavaCosmo.lookbackTimeBetween(params, z1, z2)

/**
 * Calls `rm_cosmo_survey_comoving_volume`. See the user page for units.
 *
 * @param params model parameters
 * @param z1 input, see the user page for its unit
 * @param z2 input, see the user page for its unit
 * @param areaDeg2 input, see the user page for its unit
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun surveyComovingVolume(params: Params, z1: Double, z2: Double, areaDeg2: Double): Double =
    JavaCosmo.surveyComovingVolume(params, z1, z2, areaDeg2)

/**
 * Calls `rm_cosmo_survey_comoving_volume_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z1 input, see the user page for its unit
 * @param z2 input, see the user page for its unit
 * @param areaDeg2 input, see the user page for its unit
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun surveyComovingVolume(params: ParamsF32, z1: Float, z2: Float, areaDeg2: Float): Float =
    JavaCosmo.surveyComovingVolume(params, z1, z2, areaDeg2)

/**
 * Calls `rm_cosmo_virial_overdensity_bn98`. See the user page for units.
 *
 * @param params model parameters
 * @param z input, see the user page for its unit
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun virialOverdensityBn98(params: Params, z: Double): Double =
    JavaCosmo.virialOverdensityBn98(params, z)

/**
 * Calls `rm_cosmo_virial_overdensity_bn98_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z input, see the user page for its unit
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun virialOverdensityBn98(params: ParamsF32, z: Float): Float =
    JavaCosmo.virialOverdensityBn98(params, z)

/**
 * Calls `rm_cosmo_halo_radius_kpc`. See the user page for units.
 *
 * @param params model parameters
 * @param z input, see the user page for its unit
 * @param massMsun input, see the user page for its unit
 * @param overdensity input, see the user page for its unit
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun haloRadiusKpc(params: Params, z: Double, massMsun: Double, overdensity: Double): Double =
    JavaCosmo.haloRadiusKpc(params, z, massMsun, overdensity)

/**
 * Calls `rm_cosmo_halo_radius_kpc_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z input, see the user page for its unit
 * @param massMsun input, see the user page for its unit
 * @param overdensity input, see the user page for its unit
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun haloRadiusKpc(params: ParamsF32, z: Float, massMsun: Float, overdensity: Float): Float =
    JavaCosmo.haloRadiusKpc(params, z, massMsun, overdensity)

/**
 * Calls `rm_cosmo_halo_mass_msun`. See the user page for units.
 *
 * @param params model parameters
 * @param z input, see the user page for its unit
 * @param radiusKpc input, see the user page for its unit
 * @param overdensity input, see the user page for its unit
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun haloMassMsun(params: Params, z: Double, radiusKpc: Double, overdensity: Double): Double =
    JavaCosmo.haloMassMsun(params, z, radiusKpc, overdensity)

/**
 * Calls `rm_cosmo_halo_mass_msun_f32`. See the user page for units.
 *
 * @param params model parameters
 * @param z input, see the user page for its unit
 * @param radiusKpc input, see the user page for its unit
 * @param overdensity input, see the user page for its unit
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun haloMassMsun(params: ParamsF32, z: Float, radiusKpc: Float, overdensity: Float): Float =
    JavaCosmo.haloMassMsun(params, z, radiusKpc, overdensity)

/**
 * Calls `rm_cosmo_luminosity_erg_s`. See the user page for units.
 *
 * @param params model parameters
 * @param z input, see the user page for its unit
 * @param fluxErgSCm2 input, see the user page for its unit
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun luminosityErgS(params: Params, z: Double, fluxErgSCm2: Double): Double =
    JavaCosmo.luminosityErgS(params, z, fluxErgSCm2)

/**
 * Calls `rm_cosmo_flux_erg_s_cm2`. See the user page for units.
 *
 * @param params model parameters
 * @param z input, see the user page for its unit
 * @param luminosityErgS input, see the user page for its unit
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun fluxErgSCm2(params: Params, z: Double, luminosityErgS: Double): Double =
    JavaCosmo.fluxErgSCm2(params, z, luminosityErgS)

/**
 * Calls `rm_cosmo_band_luminosity_erg_s`. See the user page for units.
 *
 * @param params model parameters
 * @param z input, see the user page for its unit
 * @param fluxErgSCm2 input, see the user page for its unit
 * @param photonIndex input, see the user page for its unit
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun bandLuminosityErgS(params: Params, z: Double, fluxErgSCm2: Double, photonIndex: Double): Double =
    JavaCosmo.bandLuminosityErgS(params, z, fluxErgSCm2, photonIndex)

/**
 * Calls `rm_cosmo_nfw_density_msun_kpc3`. See the user page for units.
 *
 * @param massMsun input, see the user page for its unit
 * @param radiusKpc input, see the user page for its unit
 * @param concentration input, see the user page for its unit
 * @param rKpc input, see the user page for its unit
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun nfwDensityMsunKpc3(massMsun: Double, radiusKpc: Double, concentration: Double, rKpc: Double): Double =
    JavaCosmo.nfwDensityMsunKpc3(massMsun, radiusKpc, concentration, rKpc)

/**
 * Calls `rm_cosmo_nfw_density_msun_kpc3_f32`. See the user page for units.
 *
 * @param massMsun input, see the user page for its unit
 * @param radiusKpc input, see the user page for its unit
 * @param concentration input, see the user page for its unit
 * @param rKpc input, see the user page for its unit
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun nfwDensityMsunKpc3(massMsun: Float, radiusKpc: Float, concentration: Float, rKpc: Float): Float =
    JavaCosmo.nfwDensityMsunKpc3(massMsun, radiusKpc, concentration, rKpc)

/**
 * Calls `rm_cosmo_nfw_enclosed_mass_msun`. See the user page for units.
 *
 * @param massMsun input, see the user page for its unit
 * @param radiusKpc input, see the user page for its unit
 * @param concentration input, see the user page for its unit
 * @param rKpc input, see the user page for its unit
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun nfwEnclosedMassMsun(massMsun: Double, radiusKpc: Double, concentration: Double, rKpc: Double): Double =
    JavaCosmo.nfwEnclosedMassMsun(massMsun, radiusKpc, concentration, rKpc)

/**
 * Calls `rm_cosmo_nfw_enclosed_mass_msun_f32`. See the user page for units.
 *
 * @param massMsun input, see the user page for its unit
 * @param radiusKpc input, see the user page for its unit
 * @param concentration input, see the user page for its unit
 * @param rKpc input, see the user page for its unit
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun nfwEnclosedMassMsun(massMsun: Float, radiusKpc: Float, concentration: Float, rKpc: Float): Float =
    JavaCosmo.nfwEnclosedMassMsun(massMsun, radiusKpc, concentration, rKpc)

/**
 * Calls `rm_cosmo_nfw_circular_velocity_km_s`. See the user page for units.
 *
 * @param massMsun input, see the user page for its unit
 * @param radiusKpc input, see the user page for its unit
 * @param concentration input, see the user page for its unit
 * @param rKpc input, see the user page for its unit
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun nfwCircularVelocityKmS(massMsun: Double, radiusKpc: Double, concentration: Double, rKpc: Double): Double =
    JavaCosmo.nfwCircularVelocityKmS(massMsun, radiusKpc, concentration, rKpc)

/**
 * Calls `rm_cosmo_nfw_circular_velocity_km_s_f32`. See the user page for units.
 *
 * @param massMsun input, see the user page for its unit
 * @param radiusKpc input, see the user page for its unit
 * @param concentration input, see the user page for its unit
 * @param rKpc input, see the user page for its unit
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun nfwCircularVelocityKmS(massMsun: Float, radiusKpc: Float, concentration: Float, rKpc: Float): Float =
    JavaCosmo.nfwCircularVelocityKmS(massMsun, radiusKpc, concentration, rKpc)

/**
 * Calls `rm_cosmo_nfw_potential_km2_s2`. See the user page for units.
 *
 * @param massMsun input, see the user page for its unit
 * @param radiusKpc input, see the user page for its unit
 * @param concentration input, see the user page for its unit
 * @param rKpc input, see the user page for its unit
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun nfwPotentialKm2S2(massMsun: Double, radiusKpc: Double, concentration: Double, rKpc: Double): Double =
    JavaCosmo.nfwPotentialKm2S2(massMsun, radiusKpc, concentration, rKpc)

/**
 * Calls `rm_cosmo_nfw_potential_km2_s2_f32`. See the user page for units.
 *
 * @param massMsun input, see the user page for its unit
 * @param radiusKpc input, see the user page for its unit
 * @param concentration input, see the user page for its unit
 * @param rKpc input, see the user page for its unit
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun nfwPotentialKm2S2(massMsun: Float, radiusKpc: Float, concentration: Float, rKpc: Float): Float =
    JavaCosmo.nfwPotentialKm2S2(massMsun, radiusKpc, concentration, rKpc)

/**
 * Calls `rm_cosmo_nfw_convert_concentration`. See the user page for units.
 *
 * @param concentration input, see the user page for its unit
 * @param overdensityFrom input, see the user page for its unit
 * @param overdensityTo input, see the user page for its unit
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun nfwConvertConcentration(concentration: Double, overdensityFrom: Double, overdensityTo: Double): Double =
    JavaCosmo.nfwConvertConcentration(concentration, overdensityFrom, overdensityTo)

/**
 * Calls `rm_cosmo_nfw_convert_concentration_f32`. See the user page for units.
 *
 * @param concentration input, see the user page for its unit
 * @param overdensityFrom input, see the user page for its unit
 * @param overdensityTo input, see the user page for its unit
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun nfwConvertConcentration(concentration: Float, overdensityFrom: Float, overdensityTo: Float): Float =
    JavaCosmo.nfwConvertConcentration(concentration, overdensityFrom, overdensityTo)

/**
 * Calls `rm_cosmo_halo_concentration`. See the user page for units.
 *
 * @param key name of the record
 * @param massMsunPerH input, see the user page for its unit
 * @param z input, see the user page for its unit
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun haloConcentration(key: String, massMsunPerH: Double, z: Double): Double =
    JavaCosmo.haloConcentration(key, massMsunPerH, z)

/**
 * Calls `rm_cosmo_halo_concentration_f32`. See the user page for units.
 *
 * @param key name of the record
 * @param massMsunPerH input, see the user page for its unit
 * @param z input, see the user page for its unit
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun haloConcentration(key: String, massMsunPerH: Float, z: Float): Float =
    JavaCosmo.haloConcentration(key, massMsunPerH, z)

/**
 * Calls `rm_cosmo_halo_multiplicity`. See the user page for units.
 *
 * @param key name of the record
 * @param sigma input, see the user page for its unit
 * @param z input, see the user page for its unit
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun haloMultiplicity(key: String, sigma: Double, z: Double): Double =
    JavaCosmo.haloMultiplicity(key, sigma, z)

/**
 * Calls `rm_cosmo_halo_multiplicity_f32`. See the user page for units.
 *
 * @param key name of the record
 * @param sigma input, see the user page for its unit
 * @param z input, see the user page for its unit
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun haloMultiplicity(key: String, sigma: Float, z: Float): Float =
    JavaCosmo.haloMultiplicity(key, sigma, z)

/**
 * Calls `rm_cosmo_set_count`.
 *
 * @return the number of named parameter sets
 */
fun setCount(): Int = JavaCosmo.setCount()

/**
 * Calls `rm_cosmo_set_key`.
 *
 * @param index place of the set, from 0 below #setCount()
 * @return the key of the set
 * @throws CosmoException if the index is out of range
 */
fun setKey(index: Int): String = JavaCosmo.setKey(index)

/**
 * Calls `rm_cosmo_set_values_of`. See the user page for the order of the 25 numbers.
 *
 * @param key name of the set
 * @return 25 numbers: for each of h0, om0, ode0, obH2, ocH2, nS and sigma8 the value, the upper and the lower error; then tCmb0, nEff, sumMNuEv and ob0 (NaN when the table gives none)
 * @throws CosmoException if the key is unknown
 */
fun setValuesOf(key: String): DoubleArray = JavaCosmo.setValuesOf(key)

/**
 * Calls `rm_cosmo_set_params`.
 *
 * @param key name of the set
 * @param useRadiation true to take the temperature and neutrino number of the set when it has both
 * @return the flat model of the set
 * @throws CosmoException if the key is unknown
 */
fun setParams(key: String, useRadiation: Boolean): Params =
    JavaCosmo.setParams(key, useRadiation)

/**
 * Calls `rm_cosmo_settings_comoving_distance`: the model and the constants come from the settings.
 *
 * @param z the number in the unit of the user page
 * @param settings the settings
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun comovingDistance(z: Double, settings: Settings): Double =
    JavaCosmo.comovingDistance(z, settings)

/**
 * Calls `rm_cosmo_settings_luminosity_distance`: the model and the constants come from the settings.
 *
 * @param z the number in the unit of the user page
 * @param settings the settings
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun luminosityDistance(z: Double, settings: Settings): Double =
    JavaCosmo.luminosityDistance(z, settings)

/**
 * Calls `rm_cosmo_settings_angular_diameter_distance`: the model and the constants come from the settings.
 *
 * @param z the number in the unit of the user page
 * @param settings the settings
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun angularDiameterDistance(z: Double, settings: Settings): Double =
    JavaCosmo.angularDiameterDistance(z, settings)

/**
 * Calls `rm_cosmo_settings_distance_modulus`: the model and the constants come from the settings.
 *
 * @param z the number in the unit of the user page
 * @param settings the settings
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun distanceModulus(z: Double, settings: Settings): Double =
    JavaCosmo.distanceModulus(z, settings)

/**
 * Calls `rm_cosmo_settings_lookback_time`: the model and the constants come from the settings.
 *
 * @param z the number in the unit of the user page
 * @param settings the settings
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun lookbackTime(z: Double, settings: Settings): Double = JavaCosmo.lookbackTime(z, settings)

/**
 * Calls `rm_cosmo_settings_age`: the model and the constants come from the settings.
 *
 * @param z the number in the unit of the user page
 * @param settings the settings
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun age(z: Double, settings: Settings): Double = JavaCosmo.age(z, settings)

/**
 * Calls `rm_cosmo_settings_proper_kpc_per_arcsec`: the model and the constants come from the settings.
 *
 * @param z the number in the unit of the user page
 * @param settings the settings
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun properKpcPerArcsec(z: Double, settings: Settings): Double =
    JavaCosmo.properKpcPerArcsec(z, settings)

/**
 * Calls `rm_cosmo_settings_luminosity_erg_s`: the model and the constants come from the settings.
 *
 * @param z the number in the unit of the user page
 * @param fluxErgSCm2 the number in the unit of the user page
 * @param settings the settings
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun luminosityErgS(z: Double, fluxErgSCm2: Double, settings: Settings): Double =
    JavaCosmo.luminosityErgS(z, fluxErgSCm2, settings)

/**
 * Calls `rm_cosmo_settings_halo_radius_kpc`: the model and the constants come from the settings.
 *
 * @param z the number in the unit of the user page
 * @param massMsun the number in the unit of the user page
 * @param settings the settings
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun haloRadiusKpc(z: Double, massMsun: Double, settings: Settings): Double =
    JavaCosmo.haloRadiusKpc(z, massMsun, settings)

/**
 * Calls `rm_cosmo_settings_halo_mass_msun`: the model and the constants come from the settings.
 *
 * @param z the number in the unit of the user page
 * @param radiusKpc the number in the unit of the user page
 * @param settings the settings
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun haloMassMsun(z: Double, radiusKpc: Double, settings: Settings): Double =
    JavaCosmo.haloMassMsun(z, radiusKpc, settings)

/**
 * Calls `rm_cosmo_settings_halo_concentration`: the model and the constants come from the settings.
 *
 * @param massMsun the number in the unit of the user page
 * @param z the number in the unit of the user page
 * @param settings the settings
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun haloConcentration(massMsun: Double, z: Double, settings: Settings): Double =
    JavaCosmo.haloConcentration(massMsun, z, settings)

/**
 * Calls `rm_cosmo_settings_halo_multiplicity`: the model and the constants come from the settings.
 *
 * @param sigma the number in the unit of the user page
 * @param z the number in the unit of the user page
 * @param settings the settings
 * @return computed value in the units documented on the user page
 * @throws CosmoException if the C library rejects the call
 */
fun haloMultiplicity(sigma: Double, z: Double, settings: Settings): Double =
    JavaCosmo.haloMultiplicity(sigma, z, settings)
