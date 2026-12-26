package com.ricemath.cosmo;

/** FLRW distances, times, densities and redshifts through the C library.
 * All methods are stateless and safe for concurrent calls.
 */
public final class Cosmo {
    private Cosmo() { }
    /** Calls {@code rm_cosmo_model}. See the user page for units.
     * @param params model parameters
     * @return checked model values
     * @throws CosmoException if the C library rejects the call
     */
    public static ModelValues model(Params params) {
        return (ModelValues) NativeLibrary.compute("model", params, false, true);
    }
    /** Calls {@code rm_cosmo_model_f32}. See the user page for units.
     * @param params model parameters
     * @return checked model values
     * @throws CosmoException if the C library rejects the call
     */
    public static ModelValuesF32 model(ParamsF32 params) {
        return (ModelValuesF32) NativeLibrary.compute("model_f32", params, true, true);
    }
    /** Calls {@code rm_cosmo_e_function}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double eFunction(Params params, double z) {
        return NativeLibrary.number("e_function", params, false, false, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_e_function_f32}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float eFunction(ParamsF32 params, float z) {
        return NativeLibrary.number("e_function_f32", params, true, false, z).floatValue();
    }
    /** Calls {@code rm_cosmo_inv_e_function}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double invEFunction(Params params, double z) {
        return NativeLibrary.number("inv_e_function", params, false, false, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_inv_e_function_f32}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float invEFunction(ParamsF32 params, float z) {
        return NativeLibrary.number("inv_e_function_f32", params, true, false, z).floatValue();
    }
    /** Calls {@code rm_cosmo_hubble_parameter}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double hubbleParameter(Params params, double z) {
        return NativeLibrary.number("hubble_parameter", params, false, false, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_hubble_parameter_f32}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float hubbleParameter(ParamsF32 params, float z) {
        return NativeLibrary.number("hubble_parameter_f32", params, true, false, z).floatValue();
    }
    /** Calls {@code rm_cosmo_comoving_distance}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double comovingDistance(Params params, double z) {
        return NativeLibrary.number("comoving_distance", params, false, false, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_comoving_distance_f32}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float comovingDistance(ParamsF32 params, float z) {
        return NativeLibrary.number("comoving_distance_f32", params, true, false, z).floatValue();
    }
    /** Calls {@code rm_cosmo_luminosity_distance}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double luminosityDistance(Params params, double z) {
        return NativeLibrary.number("luminosity_distance", params, false, false, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_luminosity_distance_f32}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float luminosityDistance(ParamsF32 params, float z) {
        return NativeLibrary.number("luminosity_distance_f32", params, true, false, z).floatValue();
    }
    /** Calls {@code rm_cosmo_angular_diameter_distance}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double angularDiameterDistance(Params params, double z) {
        return NativeLibrary.number("angular_diameter_distance", params, false, false, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_angular_diameter_distance_f32}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float angularDiameterDistance(ParamsF32 params, float z) {
        return NativeLibrary.number("angular_diameter_distance_f32", params, true, false, z).floatValue();
    }
    /** Calls {@code rm_cosmo_omega_matter}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double omegaMatter(Params params, double z) {
        return NativeLibrary.number("omega_matter", params, false, false, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_omega_matter_f32}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float omegaMatter(ParamsF32 params, float z) {
        return NativeLibrary.number("omega_matter_f32", params, true, false, z).floatValue();
    }
    /** Calls {@code rm_cosmo_omega_dark_energy}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double omegaDarkEnergy(Params params, double z) {
        return NativeLibrary.number("omega_dark_energy", params, false, false, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_omega_dark_energy_f32}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float omegaDarkEnergy(ParamsF32 params, float z) {
        return NativeLibrary.number("omega_dark_energy_f32", params, true, false, z).floatValue();
    }
    /** Calls {@code rm_cosmo_omega_photon}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double omegaPhoton(Params params, double z) {
        return NativeLibrary.number("omega_photon", params, false, false, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_omega_photon_f32}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float omegaPhoton(ParamsF32 params, float z) {
        return NativeLibrary.number("omega_photon_f32", params, true, false, z).floatValue();
    }
    /** Calls {@code rm_cosmo_omega_neutrino}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double omegaNeutrino(Params params, double z) {
        return NativeLibrary.number("omega_neutrino", params, false, false, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_omega_neutrino_f32}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float omegaNeutrino(ParamsF32 params, float z) {
        return NativeLibrary.number("omega_neutrino_f32", params, true, false, z).floatValue();
    }
    /** Calls {@code rm_cosmo_omega_curvature}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double omegaCurvature(Params params, double z) {
        return NativeLibrary.number("omega_curvature", params, false, false, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_omega_curvature_f32}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float omegaCurvature(ParamsF32 params, float z) {
        return NativeLibrary.number("omega_curvature_f32", params, true, false, z).floatValue();
    }
    /** Calls {@code rm_cosmo_dark_energy_density_scale}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double darkEnergyDensityScale(Params params, double z) {
        return NativeLibrary.number("dark_energy_density_scale", params, false, false, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_dark_energy_density_scale_f32}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float darkEnergyDensityScale(ParamsF32 params, float z) {
        return NativeLibrary.number("dark_energy_density_scale_f32", params, true, false, z).floatValue();
    }
    /** Calls {@code rm_cosmo_dark_energy_w}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double darkEnergyW(Params params, double z) {
        return NativeLibrary.number("dark_energy_w", params, false, false, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_dark_energy_w_f32}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float darkEnergyW(ParamsF32 params, float z) {
        return NativeLibrary.number("dark_energy_w_f32", params, true, false, z).floatValue();
    }
    /** Calls {@code rm_cosmo_critical_density}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double criticalDensity(Params params, double z) {
        return NativeLibrary.number("critical_density", params, false, false, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_critical_density_f32}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float criticalDensity(ParamsF32 params, float z) {
        return NativeLibrary.number("critical_density_f32", params, true, false, z).floatValue();
    }
    /** Calls {@code rm_cosmo_lookback_time}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double lookbackTime(Params params, double z) {
        return NativeLibrary.number("lookback_time", params, false, false, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_lookback_time_f32}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float lookbackTime(ParamsF32 params, float z) {
        return NativeLibrary.number("lookback_time_f32", params, true, false, z).floatValue();
    }
    /** Calls {@code rm_cosmo_age}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double age(Params params, double z) {
        return NativeLibrary.number("age", params, false, false, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_age_f32}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float age(ParamsF32 params, float z) {
        return NativeLibrary.number("age_f32", params, true, false, z).floatValue();
    }
    /** Calls {@code rm_cosmo_transverse_comoving_distance}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double transverseComovingDistance(Params params, double z) {
        return NativeLibrary.number("transverse_comoving_distance", params, false, false, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_transverse_comoving_distance_f32}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float transverseComovingDistance(ParamsF32 params, float z) {
        return NativeLibrary.number("transverse_comoving_distance_f32", params, true, false, z).floatValue();
    }
    /** Calls {@code rm_cosmo_comoving_volume}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double comovingVolume(Params params, double z) {
        return NativeLibrary.number("comoving_volume", params, false, false, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_comoving_volume_f32}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float comovingVolume(ParamsF32 params, float z) {
        return NativeLibrary.number("comoving_volume_f32", params, true, false, z).floatValue();
    }
    /** Calls {@code rm_cosmo_differential_comoving_volume}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double differentialComovingVolume(Params params, double z) {
        return NativeLibrary.number("differential_comoving_volume", params, false, false, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_differential_comoving_volume_f32}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float differentialComovingVolume(ParamsF32 params, float z) {
        return NativeLibrary.number("differential_comoving_volume_f32", params, true, false, z).floatValue();
    }
    /** Calls {@code rm_cosmo_distance_modulus}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double distanceModulus(Params params, double z) {
        return NativeLibrary.number("distance_modulus", params, false, false, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_distance_modulus_f32}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float distanceModulus(ParamsF32 params, float z) {
        return NativeLibrary.number("distance_modulus_f32", params, true, false, z).floatValue();
    }
    /** Calls {@code rm_cosmo_proper_kpc_per_arcmin}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double properKpcPerArcmin(Params params, double z) {
        return NativeLibrary.number("proper_kpc_per_arcmin", params, false, false, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_proper_kpc_per_arcmin_f32}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float properKpcPerArcmin(ParamsF32 params, float z) {
        return NativeLibrary.number("proper_kpc_per_arcmin_f32", params, true, false, z).floatValue();
    }
    /** Calls {@code rm_cosmo_comoving_kpc_per_arcmin}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double comovingKpcPerArcmin(Params params, double z) {
        return NativeLibrary.number("comoving_kpc_per_arcmin", params, false, false, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_comoving_kpc_per_arcmin_f32}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float comovingKpcPerArcmin(ParamsF32 params, float z) {
        return NativeLibrary.number("comoving_kpc_per_arcmin_f32", params, true, false, z).floatValue();
    }
    /** Calls {@code rm_cosmo_hubble_time}. See the user page for units.
     * @param params model parameters
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double hubbleTime(Params params) {
        return NativeLibrary.number("hubble_time", params, false, false).doubleValue();
    }
    /** Calls {@code rm_cosmo_hubble_time_f32}. See the user page for units.
     * @param params model parameters
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float hubbleTime(ParamsF32 params) {
        return NativeLibrary.number("hubble_time_f32", params, true, false).floatValue();
    }
    /** Calls {@code rm_cosmo_hubble_distance}. See the user page for units.
     * @param params model parameters
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double hubbleDistance(Params params) {
        return NativeLibrary.number("hubble_distance", params, false, false).doubleValue();
    }
    /** Calls {@code rm_cosmo_hubble_distance_f32}. See the user page for units.
     * @param params model parameters
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float hubbleDistance(ParamsF32 params) {
        return NativeLibrary.number("hubble_distance_f32", params, true, false).floatValue();
    }
    /** Calls {@code rm_cosmo_comoving_distance_between}. See the user page for units.
     * @param params model parameters
     * @param z1 dimensionless redshift
     * @param z2 dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double comovingDistanceBetween(Params params, double z1, double z2) {
        return NativeLibrary.number("comoving_distance_between", params, false, false, z1, z2).doubleValue();
    }
    /** Calls {@code rm_cosmo_comoving_distance_between_f32}. See the user page for units.
     * @param params model parameters
     * @param z1 dimensionless redshift
     * @param z2 dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float comovingDistanceBetween(ParamsF32 params, float z1, float z2) {
        return NativeLibrary.number("comoving_distance_between_f32", params, true, false, z1, z2).floatValue();
    }
    /** Calls {@code rm_cosmo_angular_diameter_distance_between}. See the user page for units.
     * @param params model parameters
     * @param z1 dimensionless redshift
     * @param z2 dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double angularDiameterDistanceBetween(Params params, double z1, double z2) {
        return NativeLibrary.number("angular_diameter_distance_between", params, false, false, z1, z2).doubleValue();
    }
    /** Calls {@code rm_cosmo_angular_diameter_distance_between_f32}. See the user page for units.
     * @param params model parameters
     * @param z1 dimensionless redshift
     * @param z2 dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float angularDiameterDistanceBetween(ParamsF32 params, float z1, float z2) {
        return NativeLibrary.number("angular_diameter_distance_between_f32", params, true, false, z1, z2).floatValue();
    }
    /** Calls {@code rm_cosmo_redshift_at_comoving_distance}. See the user page for units.
     * @param params model parameters
     * @param value target value in the forward function units
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double redshiftAtComovingDistance(Params params, double value) {
        return NativeLibrary.number("redshift_at_comoving_distance", params, false, false, value).doubleValue();
    }
    /** Calls {@code rm_cosmo_redshift_at_comoving_distance_f32}. See the user page for units.
     * @param params model parameters
     * @param value target value in the forward function units
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float redshiftAtComovingDistance(ParamsF32 params, float value) {
        return NativeLibrary.number("redshift_at_comoving_distance_f32", params, true, false, value).floatValue();
    }
    /** Calls {@code rm_cosmo_redshift_at_luminosity_distance}. See the user page for units.
     * @param params model parameters
     * @param value target value in the forward function units
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double redshiftAtLuminosityDistance(Params params, double value) {
        return NativeLibrary.number("redshift_at_luminosity_distance", params, false, false, value).doubleValue();
    }
    /** Calls {@code rm_cosmo_redshift_at_luminosity_distance_f32}. See the user page for units.
     * @param params model parameters
     * @param value target value in the forward function units
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float redshiftAtLuminosityDistance(ParamsF32 params, float value) {
        return NativeLibrary.number("redshift_at_luminosity_distance_f32", params, true, false, value).floatValue();
    }
    /** Calls {@code rm_cosmo_redshift_at_distance_modulus}. See the user page for units.
     * @param params model parameters
     * @param value target value in the forward function units
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double redshiftAtDistanceModulus(Params params, double value) {
        return NativeLibrary.number("redshift_at_distance_modulus", params, false, false, value).doubleValue();
    }
    /** Calls {@code rm_cosmo_redshift_at_distance_modulus_f32}. See the user page for units.
     * @param params model parameters
     * @param value target value in the forward function units
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float redshiftAtDistanceModulus(ParamsF32 params, float value) {
        return NativeLibrary.number("redshift_at_distance_modulus_f32", params, true, false, value).floatValue();
    }
    /** Calls {@code rm_cosmo_redshift_at_lookback_time}. See the user page for units.
     * @param params model parameters
     * @param value target value in the forward function units
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double redshiftAtLookbackTime(Params params, double value) {
        return NativeLibrary.number("redshift_at_lookback_time", params, false, false, value).doubleValue();
    }
    /** Calls {@code rm_cosmo_redshift_at_lookback_time_f32}. See the user page for units.
     * @param params model parameters
     * @param value target value in the forward function units
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float redshiftAtLookbackTime(ParamsF32 params, float value) {
        return NativeLibrary.number("redshift_at_lookback_time_f32", params, true, false, value).floatValue();
    }
    /** Calls {@code rm_cosmo_redshift_at_age}. See the user page for units.
     * @param params model parameters
     * @param value target value in the forward function units
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double redshiftAtAge(Params params, double value) {
        return NativeLibrary.number("redshift_at_age", params, false, false, value).doubleValue();
    }
    /** Calls {@code rm_cosmo_redshift_at_age_f32}. See the user page for units.
     * @param params model parameters
     * @param value target value in the forward function units
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float redshiftAtAge(ParamsF32 params, float value) {
        return NativeLibrary.number("redshift_at_age_f32", params, true, false, value).floatValue();
    }
    /** Calls {@code rm_cosmo_growth_factor}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double growthFactor(Params params, double z) {
        return NativeLibrary.number("growth_factor", params, false, false, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_growth_factor_f32}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float growthFactor(ParamsF32 params, float z) {
        return NativeLibrary.number("growth_factor_f32", params, true, false, z).floatValue();
    }
    /** Calls {@code rm_cosmo_growth_rate}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double growthRate(Params params, double z) {
        return NativeLibrary.number("growth_rate", params, false, false, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_growth_rate_f32}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float growthRate(ParamsF32 params, float z) {
        return NativeLibrary.number("growth_rate_f32", params, true, false, z).floatValue();
    }
    /** Calls {@code rm_cosmo_particle_horizon}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double particleHorizon(Params params, double z) {
        return NativeLibrary.number("particle_horizon", params, false, false, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_particle_horizon_f32}. See the user page for units.
     * @param params model parameters
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float particleHorizon(ParamsF32 params, float z) {
        return NativeLibrary.number("particle_horizon_f32", params, true, false, z).floatValue();
    }
    /** Calls {@code rm_cosmo_sound_horizon}. See the user page for units.
     * @param params model parameters
     * @param ob0 baryon density fraction
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double soundHorizon(Params params, double ob0, double z) {
        return NativeLibrary.number("sound_horizon", params, false, false, ob0, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_sound_horizon_f32}. See the user page for units.
     * @param params model parameters
     * @param ob0 baryon density fraction
     * @param z dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float soundHorizon(ParamsF32 params, float ob0, float z) {
        return NativeLibrary.number("sound_horizon_f32", params, true, false, ob0, z).floatValue();
    }
    /** Calls {@code rm_cosmo_comoving_volume_between}. See the user page for units.
     * @param params model parameters
     * @param z1 dimensionless redshift
     * @param z2 dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double comovingVolumeBetween(Params params, double z1, double z2) {
        return NativeLibrary.number("comoving_volume_between", params, false, false, z1, z2).doubleValue();
    }
    /** Calls {@code rm_cosmo_comoving_volume_between_f32}. See the user page for units.
     * @param params model parameters
     * @param z1 dimensionless redshift
     * @param z2 dimensionless redshift
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float comovingVolumeBetween(ParamsF32 params, float z1, float z2) {
        return NativeLibrary.number("comoving_volume_between_f32", params, true, false, z1, z2).floatValue();
    }
    /** Calls {@code rm_cosmo_power_spectrum_eh98}. See the user page for units.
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
    public static double powerSpectrumEh98(Params params, double k, double z, double nS, double amplitude, double omegaB, double tCmb) {
        return NativeLibrary.number("power_spectrum_eh98", params, false, false, k, z, nS, amplitude, omegaB, tCmb).doubleValue();
    }
    /** Calls {@code rm_cosmo_power_spectrum_eh98_f32}. See the user page for units.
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
    public static float powerSpectrumEh98(ParamsF32 params, float k, float z, float nS, float amplitude, float omegaB, float tCmb) {
        return NativeLibrary.number("power_spectrum_eh98_f32", params, true, false, k, z, nS, amplitude, omegaB, tCmb).floatValue();
    }
    /** Calls {@code rm_cosmo_sigma8_from_amplitude}. See the user page for units.
     * @param params model parameters
     * @param nS spectral index
     * @param amplitude amplitude in (Mpc/h)^(3+n_s)
     * @param omegaB baryon density fraction
     * @param tCmb CMB temperature in K
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double sigma8FromAmplitude(Params params, double nS, double amplitude, double omegaB, double tCmb) {
        return NativeLibrary.number("sigma8_from_amplitude", params, false, false, nS, amplitude, omegaB, tCmb).doubleValue();
    }
    /** Calls {@code rm_cosmo_sigma8_from_amplitude_f32}. See the user page for units.
     * @param params model parameters
     * @param nS spectral index
     * @param amplitude amplitude in (Mpc/h)^(3+n_s)
     * @param omegaB baryon density fraction
     * @param tCmb CMB temperature in K
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float sigma8FromAmplitude(ParamsF32 params, float nS, float amplitude, float omegaB, float tCmb) {
        return NativeLibrary.number("sigma8_from_amplitude_f32", params, true, false, nS, amplitude, omegaB, tCmb).floatValue();
    }
    /** Calls {@code rm_cosmo_amplitude_from_sigma8}. See the user page for units.
     * @param params model parameters
     * @param nS spectral index
     * @param sigma8 dimensionless sigma8 at z = 0
     * @param omegaB baryon density fraction
     * @param tCmb CMB temperature in K
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double amplitudeFromSigma8(Params params, double nS, double sigma8, double omegaB, double tCmb) {
        return NativeLibrary.number("amplitude_from_sigma8", params, false, false, nS, sigma8, omegaB, tCmb).doubleValue();
    }
    /** Calls {@code rm_cosmo_amplitude_from_sigma8_f32}. See the user page for units.
     * @param params model parameters
     * @param nS spectral index
     * @param sigma8 dimensionless sigma8 at z = 0
     * @param omegaB baryon density fraction
     * @param tCmb CMB temperature in K
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float amplitudeFromSigma8(ParamsF32 params, float nS, float sigma8, float omegaB, float tCmb) {
        return NativeLibrary.number("amplitude_from_sigma8_f32", params, true, false, nS, sigma8, omegaB, tCmb).floatValue();
    }
    /** Calls {@code rm_cosmo_transfer_eh98}. See the user page for units.
     * @param k wave number in h/Mpc
     * @param omegaM matter density fraction
     * @param omegaB baryon density fraction
     * @param h dimensionless Hubble parameter
     * @param tCmb CMB temperature in K
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double transferEh98(double k, double omegaM, double omegaB, double h, double tCmb) {
        return NativeLibrary.plain("transfer_eh98", false, k, omegaM, omegaB, h, tCmb).doubleValue();
    }
    /** Calls {@code rm_cosmo_transfer_eh98_f32}. See the user page for units.
     * @param k wave number in h/Mpc
     * @param omegaM matter density fraction
     * @param omegaB baryon density fraction
     * @param h dimensionless Hubble parameter
     * @param tCmb CMB temperature in K
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float transferEh98(float k, float omegaM, float omegaB, float h, float tCmb) {
        return NativeLibrary.plain("transfer_eh98_f32", true, k, omegaM, omegaB, h, tCmb).floatValue();
    }
    /** Calls {@code rm_cosmo_transfer_eh98_nowiggle}. See the user page for units.
     * @param k wave number in h/Mpc
     * @param omegaM matter density fraction
     * @param omegaB baryon density fraction
     * @param h dimensionless Hubble parameter
     * @param tCmb CMB temperature in K
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double transferEh98Nowiggle(double k, double omegaM, double omegaB, double h, double tCmb) {
        return NativeLibrary.plain("transfer_eh98_nowiggle", false, k, omegaM, omegaB, h, tCmb).doubleValue();
    }
    /** Calls {@code rm_cosmo_transfer_eh98_nowiggle_f32}. See the user page for units.
     * @param k wave number in h/Mpc
     * @param omegaM matter density fraction
     * @param omegaB baryon density fraction
     * @param h dimensionless Hubble parameter
     * @param tCmb CMB temperature in K
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float transferEh98Nowiggle(float k, float omegaM, float omegaB, float h, float tCmb) {
        return NativeLibrary.plain("transfer_eh98_nowiggle_f32", true, k, omegaM, omegaB, h, tCmb).floatValue();
    }
    /** Calls {@code rm_cosmo_recombination_redshift_hs96}. See the user page for units.
     * @param baryonH2 physical baryon density Omega_b h^2
     * @param matterH2 physical matter density Omega_m h^2
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double recombinationRedshiftHs96(double baryonH2, double matterH2) {
        return NativeLibrary.plain("recombination_redshift_hs96", false, baryonH2, matterH2).doubleValue();
    }
    /** Calls {@code rm_cosmo_recombination_redshift_hs96_f32}. See the user page for units.
     * @param baryonH2 physical baryon density Omega_b h^2
     * @param matterH2 physical matter density Omega_m h^2
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float recombinationRedshiftHs96(float baryonH2, float matterH2) {
        return NativeLibrary.plain("recombination_redshift_hs96_f32", true, baryonH2, matterH2).floatValue();
    }
    /** Calls {@code rm_cosmo_drag_redshift_eh98}. See the user page for units.
     * @param baryonH2 physical baryon density Omega_b h^2
     * @param matterH2 physical matter density Omega_m h^2
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double dragRedshiftEh98(double baryonH2, double matterH2) {
        return NativeLibrary.plain("drag_redshift_eh98", false, baryonH2, matterH2).doubleValue();
    }
    /** Calls {@code rm_cosmo_drag_redshift_eh98_f32}. See the user page for units.
     * @param baryonH2 physical baryon density Omega_b h^2
     * @param matterH2 physical matter density Omega_m h^2
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float dragRedshiftEh98(float baryonH2, float matterH2) {
        return NativeLibrary.plain("drag_redshift_eh98_f32", true, baryonH2, matterH2).floatValue();
    }
    // BEGIN GENERATED UNCERTAIN METHODS (tools/java/gen_uncertain_java.py)
    private static Uncertain measured(String name, Params params, Measured... inputs) {
        int model = params == null ? 0 : 7;
        double[] value = new double[model + inputs.length];
        double[] stdDev = new double[model + inputs.length];
        if (params != null) {
            double[] fields = {params.h0(), params.om0(), params.ode0(), params.tCmb0(), params.nEff(), params.w0(), params.wa()};
            System.arraycopy(fields, 0, value, 0, 7);
        }
        for (int i = 0; i < inputs.length; i++) {
            value[model + i] = inputs[i].value();
            stdDev[model + i] = inputs[i].stdDev();
        }
        return NativeLibrary.propagate(name, params, value.length, value, stdDev, null);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_e_function_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param z the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain eFunction(Params params, Measured z) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("e_function", params, z);
    }
    /** Calls {@code rm_cosmo_e_function_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain eFunctionPropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("e_function", params, 8, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_inv_e_function_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param z the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain invEFunction(Params params, Measured z) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("inv_e_function", params, z);
    }
    /** Calls {@code rm_cosmo_inv_e_function_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain invEFunctionPropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("inv_e_function", params, 8, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_hubble_parameter_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param z the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain hubbleParameter(Params params, Measured z) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("hubble_parameter", params, z);
    }
    /** Calls {@code rm_cosmo_hubble_parameter_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain hubbleParameterPropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("hubble_parameter", params, 8, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_comoving_distance_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param z the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain comovingDistance(Params params, Measured z) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("comoving_distance", params, z);
    }
    /** Calls {@code rm_cosmo_comoving_distance_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain comovingDistancePropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("comoving_distance", params, 8, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_luminosity_distance_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param z the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain luminosityDistance(Params params, Measured z) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("luminosity_distance", params, z);
    }
    /** Calls {@code rm_cosmo_luminosity_distance_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain luminosityDistancePropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("luminosity_distance", params, 8, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_angular_diameter_distance_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param z the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain angularDiameterDistance(Params params, Measured z) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("angular_diameter_distance", params, z);
    }
    /** Calls {@code rm_cosmo_angular_diameter_distance_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain angularDiameterDistancePropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("angular_diameter_distance", params, 8, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_omega_matter_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param z the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain omegaMatter(Params params, Measured z) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("omega_matter", params, z);
    }
    /** Calls {@code rm_cosmo_omega_matter_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain omegaMatterPropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("omega_matter", params, 8, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_omega_dark_energy_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param z the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain omegaDarkEnergy(Params params, Measured z) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("omega_dark_energy", params, z);
    }
    /** Calls {@code rm_cosmo_omega_dark_energy_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain omegaDarkEnergyPropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("omega_dark_energy", params, 8, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_omega_photon_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param z the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain omegaPhoton(Params params, Measured z) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("omega_photon", params, z);
    }
    /** Calls {@code rm_cosmo_omega_photon_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain omegaPhotonPropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("omega_photon", params, 8, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_omega_neutrino_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param z the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain omegaNeutrino(Params params, Measured z) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("omega_neutrino", params, z);
    }
    /** Calls {@code rm_cosmo_omega_neutrino_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain omegaNeutrinoPropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("omega_neutrino", params, 8, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_omega_curvature_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param z the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain omegaCurvature(Params params, Measured z) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("omega_curvature", params, z);
    }
    /** Calls {@code rm_cosmo_omega_curvature_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain omegaCurvaturePropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("omega_curvature", params, 8, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_dark_energy_density_scale_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param z the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain darkEnergyDensityScale(Params params, Measured z) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("dark_energy_density_scale", params, z);
    }
    /** Calls {@code rm_cosmo_dark_energy_density_scale_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain darkEnergyDensityScalePropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("dark_energy_density_scale", params, 8, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_dark_energy_w_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param z the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain darkEnergyW(Params params, Measured z) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("dark_energy_w", params, z);
    }
    /** Calls {@code rm_cosmo_dark_energy_w_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain darkEnergyWPropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("dark_energy_w", params, 8, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_critical_density_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param z the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain criticalDensity(Params params, Measured z) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("critical_density", params, z);
    }
    /** Calls {@code rm_cosmo_critical_density_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain criticalDensityPropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("critical_density", params, 8, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_lookback_time_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param z the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain lookbackTime(Params params, Measured z) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("lookback_time", params, z);
    }
    /** Calls {@code rm_cosmo_lookback_time_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain lookbackTimePropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("lookback_time", params, 8, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_age_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param z the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain age(Params params, Measured z) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("age", params, z);
    }
    /** Calls {@code rm_cosmo_age_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain agePropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("age", params, 8, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_transverse_comoving_distance_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param z the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain transverseComovingDistance(Params params, Measured z) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("transverse_comoving_distance", params, z);
    }
    /** Calls {@code rm_cosmo_transverse_comoving_distance_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain transverseComovingDistancePropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("transverse_comoving_distance", params, 8, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_comoving_volume_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param z the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain comovingVolume(Params params, Measured z) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("comoving_volume", params, z);
    }
    /** Calls {@code rm_cosmo_comoving_volume_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain comovingVolumePropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("comoving_volume", params, 8, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_differential_comoving_volume_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param z the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain differentialComovingVolume(Params params, Measured z) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("differential_comoving_volume", params, z);
    }
    /** Calls {@code rm_cosmo_differential_comoving_volume_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain differentialComovingVolumePropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("differential_comoving_volume", params, 8, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_distance_modulus_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param z the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain distanceModulus(Params params, Measured z) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("distance_modulus", params, z);
    }
    /** Calls {@code rm_cosmo_distance_modulus_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain distanceModulusPropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("distance_modulus", params, 8, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_proper_kpc_per_arcmin_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param z the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain properKpcPerArcmin(Params params, Measured z) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("proper_kpc_per_arcmin", params, z);
    }
    /** Calls {@code rm_cosmo_proper_kpc_per_arcmin_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain properKpcPerArcminPropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("proper_kpc_per_arcmin", params, 8, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_comoving_kpc_per_arcmin_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param z the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain comovingKpcPerArcmin(Params params, Measured z) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("comoving_kpc_per_arcmin", params, z);
    }
    /** Calls {@code rm_cosmo_comoving_kpc_per_arcmin_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain comovingKpcPerArcminPropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("comoving_kpc_per_arcmin", params, 8, value, stdDev, corr);
    }
    /** Calls {@code rm_cosmo_hubble_time_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 7 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 7 by 7 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain hubbleTimePropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("hubble_time", params, 7, value, stdDev, corr);
    }
    /** Calls {@code rm_cosmo_hubble_distance_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 7 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 7 by 7 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain hubbleDistancePropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("hubble_distance", params, 7, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_comoving_distance_between_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param z1 the input with its standard deviation
     * @param z2 the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain comovingDistanceBetween(Params params, Measured z1, Measured z2) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("comoving_distance_between", params, z1, z2);
    }
    /** Calls {@code rm_cosmo_comoving_distance_between_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 9 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 9 by 9 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain comovingDistanceBetweenPropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("comoving_distance_between", params, 9, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_angular_diameter_distance_between_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param z1 the input with its standard deviation
     * @param z2 the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain angularDiameterDistanceBetween(Params params, Measured z1, Measured z2) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("angular_diameter_distance_between", params, z1, z2);
    }
    /** Calls {@code rm_cosmo_angular_diameter_distance_between_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 9 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 9 by 9 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain angularDiameterDistanceBetweenPropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("angular_diameter_distance_between", params, 9, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_redshift_at_comoving_distance_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param value the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain redshiftAtComovingDistance(Params params, Measured value) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("redshift_at_comoving_distance", params, value);
    }
    /** Calls {@code rm_cosmo_redshift_at_comoving_distance_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain redshiftAtComovingDistancePropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("redshift_at_comoving_distance", params, 8, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_redshift_at_luminosity_distance_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param value the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain redshiftAtLuminosityDistance(Params params, Measured value) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("redshift_at_luminosity_distance", params, value);
    }
    /** Calls {@code rm_cosmo_redshift_at_luminosity_distance_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain redshiftAtLuminosityDistancePropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("redshift_at_luminosity_distance", params, 8, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_redshift_at_distance_modulus_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param value the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain redshiftAtDistanceModulus(Params params, Measured value) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("redshift_at_distance_modulus", params, value);
    }
    /** Calls {@code rm_cosmo_redshift_at_distance_modulus_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain redshiftAtDistanceModulusPropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("redshift_at_distance_modulus", params, 8, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_redshift_at_lookback_time_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param value the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain redshiftAtLookbackTime(Params params, Measured value) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("redshift_at_lookback_time", params, value);
    }
    /** Calls {@code rm_cosmo_redshift_at_lookback_time_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain redshiftAtLookbackTimePropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("redshift_at_lookback_time", params, 8, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_redshift_at_age_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param value the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain redshiftAtAge(Params params, Measured value) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("redshift_at_age", params, value);
    }
    /** Calls {@code rm_cosmo_redshift_at_age_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain redshiftAtAgePropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("redshift_at_age", params, 8, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_growth_factor_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param z the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain growthFactor(Params params, Measured z) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("growth_factor", params, z);
    }
    /** Calls {@code rm_cosmo_growth_factor_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain growthFactorPropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("growth_factor", params, 8, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_growth_rate_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param z the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain growthRate(Params params, Measured z) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("growth_rate", params, z);
    }
    /** Calls {@code rm_cosmo_growth_rate_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain growthRatePropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("growth_rate", params, 8, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_particle_horizon_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param z the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain particleHorizon(Params params, Measured z) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("particle_horizon", params, z);
    }
    /** Calls {@code rm_cosmo_particle_horizon_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 8 by 8 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain particleHorizonPropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("particle_horizon", params, 8, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_sound_horizon_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param ob0 the input with its standard deviation
     * @param z the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain soundHorizon(Params params, Measured ob0, Measured z) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("sound_horizon", params, ob0, z);
    }
    /** Calls {@code rm_cosmo_sound_horizon_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 9 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 9 by 9 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain soundHorizonPropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("sound_horizon", params, 9, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_comoving_volume_between_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param z1 the input with its standard deviation
     * @param z2 the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain comovingVolumeBetween(Params params, Measured z1, Measured z2) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("comoving_volume_between", params, z1, z2);
    }
    /** Calls {@code rm_cosmo_comoving_volume_between_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 9 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 9 by 9 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain comovingVolumeBetweenPropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("comoving_volume_between", params, 9, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_power_spectrum_eh98_propagate}
     * with independent inputs and exact model fields.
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
    public static Uncertain powerSpectrumEh98(Params params, Measured k, Measured z, Measured nS, Measured amplitude, Measured omegaB, Measured tCmb) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("power_spectrum_eh98", params, k, z, nS, amplitude, omegaB, tCmb);
    }
    /** Calls {@code rm_cosmo_power_spectrum_eh98_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 13 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 13 by 13 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain powerSpectrumEh98Propagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("power_spectrum_eh98", params, 13, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_sigma8_from_amplitude_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param nS the input with its standard deviation
     * @param amplitude the input with its standard deviation
     * @param omegaB the input with its standard deviation
     * @param tCmb the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain sigma8FromAmplitude(Params params, Measured nS, Measured amplitude, Measured omegaB, Measured tCmb) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("sigma8_from_amplitude", params, nS, amplitude, omegaB, tCmb);
    }
    /** Calls {@code rm_cosmo_sigma8_from_amplitude_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 11 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 11 by 11 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain sigma8FromAmplitudePropagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("sigma8_from_amplitude", params, 11, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_amplitude_from_sigma8_propagate}
     * with independent inputs and exact model fields.
     * @param params model parameters
     * @param nS the input with its standard deviation
     * @param sigma8 the input with its standard deviation
     * @param omegaB the input with its standard deviation
     * @param tCmb the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain amplitudeFromSigma8(Params params, Measured nS, Measured sigma8, Measured omegaB, Measured tCmb) {
        java.util.Objects.requireNonNull(params, "params");
        return measured("amplitude_from_sigma8", params, nS, sigma8, omegaB, tCmb);
    }
    /** Calls {@code rm_cosmo_amplitude_from_sigma8_propagate} with arrays and a correlation matrix.
     * @param params model parameters
     * @param value the 11 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 11 by 11 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain amplitudeFromSigma8Propagate(Params params, double[] value, double[] stdDev, double[] corr) {
        java.util.Objects.requireNonNull(params, "params");
        return NativeLibrary.propagate("amplitude_from_sigma8", params, 11, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_transfer_eh98_propagate}
     * with independent inputs and exact model fields.
     * @param k the input with its standard deviation
     * @param omegaM the input with its standard deviation
     * @param omegaB the input with its standard deviation
     * @param h the input with its standard deviation
     * @param tCmb the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain transferEh98(Measured k, Measured omegaM, Measured omegaB, Measured h, Measured tCmb) {
        return measured("transfer_eh98", null, k, omegaM, omegaB, h, tCmb);
    }
    /** Calls {@code rm_cosmo_transfer_eh98_propagate} with arrays and a correlation matrix.
     * @param value the 5 numbers of the C call
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 5 by 5 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain transferEh98Propagate(double[] value, double[] stdDev, double[] corr) {
        return NativeLibrary.propagate("transfer_eh98", null, 5, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_transfer_eh98_nowiggle_propagate}
     * with independent inputs and exact model fields.
     * @param k the input with its standard deviation
     * @param omegaM the input with its standard deviation
     * @param omegaB the input with its standard deviation
     * @param h the input with its standard deviation
     * @param tCmb the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain transferEh98Nowiggle(Measured k, Measured omegaM, Measured omegaB, Measured h, Measured tCmb) {
        return measured("transfer_eh98_nowiggle", null, k, omegaM, omegaB, h, tCmb);
    }
    /** Calls {@code rm_cosmo_transfer_eh98_nowiggle_propagate} with arrays and a correlation matrix.
     * @param value the 5 numbers of the C call
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 5 by 5 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain transferEh98NowigglePropagate(double[] value, double[] stdDev, double[] corr) {
        return NativeLibrary.propagate("transfer_eh98_nowiggle", null, 5, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_recombination_redshift_hs96_propagate}
     * with independent inputs and exact model fields.
     * @param baryonH2 the input with its standard deviation
     * @param matterH2 the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain recombinationRedshiftHs96(Measured baryonH2, Measured matterH2) {
        return measured("recombination_redshift_hs96", null, baryonH2, matterH2);
    }
    /** Calls {@code rm_cosmo_recombination_redshift_hs96_propagate} with arrays and a correlation matrix.
     * @param value the 2 numbers of the C call
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 2 by 2 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain recombinationRedshiftHs96Propagate(double[] value, double[] stdDev, double[] corr) {
        return NativeLibrary.propagate("recombination_redshift_hs96", null, 2, value, stdDev, corr);
    }
    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_drag_redshift_eh98_propagate}
     * with independent inputs and exact model fields.
     * @param baryonH2 the input with its standard deviation
     * @param matterH2 the input with its standard deviation
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     */
    public static Uncertain dragRedshiftEh98(Measured baryonH2, Measured matterH2) {
        return measured("drag_redshift_eh98", null, baryonH2, matterH2);
    }
    /** Calls {@code rm_cosmo_drag_redshift_eh98_propagate} with arrays and a correlation matrix.
     * @param value the 2 numbers of the C call
     * @param stdDev the standard deviations in the same order, zero for an exact input
     * @param corr the 2 by 2 correlation matrix in row-major order, or null for independent inputs
     * @return the plain result, its standard deviation, the gradient and any warnings
     * @throws CosmoException if the C library rejects the call
     * @throws IllegalArgumentException if an array has the wrong length
     */
    public static Uncertain dragRedshiftEh98Propagate(double[] value, double[] stdDev, double[] corr) {
        return NativeLibrary.propagate("drag_redshift_eh98", null, 2, value, stdDev, corr);
    }
    // END GENERATED UNCERTAIN METHODS
    /** Returns the native library version.
     * @return semantic version string
     */
    public static String version() { return NativeLibrary.text("version"); }
    /** Names a C status kind.
     * @param status C status kind
     * @return readable status name
     */
    public static String statusName(int status) { return NativeLibrary.text("status_name", status); }
    /** Decodes a C error code.
     * @param code C error code
     * @return error kind enum
     */
    public static CosmoException.Kind errorKind(int code) { return CosmoException.Kind.of(NativeLibrary.integer("error_kind", code)); }
    /** Names the kind in a C error code.
     * @param code C error code
     * @return readable kind name
     */
    public static String errorKindName(int code) { return NativeLibrary.text("error_kind_name", code); }
    /** Calls {@code rm_cosmo_proper_kpc_per_arcsec}. See the user page for units.
      * @param params model parameters
      * @param z input, see the user page for its unit
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double properKpcPerArcsec(Params params, double z) {
        return NativeLibrary.number("proper_kpc_per_arcsec", params, false, false, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_proper_kpc_per_arcsec_f32}. See the user page for units.
      * @param params model parameters
      * @param z input, see the user page for its unit
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float properKpcPerArcsec(ParamsF32 params, float z) {
        return NativeLibrary.number("proper_kpc_per_arcsec_f32", params, true, false, z).floatValue();
    }
    /** Calls {@code rm_cosmo_lookback_time_between}. See the user page for units.
      * @param params model parameters
      * @param z1 input, see the user page for its unit
      * @param z2 input, see the user page for its unit
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double lookbackTimeBetween(Params params, double z1, double z2) {
        return NativeLibrary.number("lookback_time_between", params, false, false, z1, z2).doubleValue();
    }
    /** Calls {@code rm_cosmo_lookback_time_between_f32}. See the user page for units.
      * @param params model parameters
      * @param z1 input, see the user page for its unit
      * @param z2 input, see the user page for its unit
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float lookbackTimeBetween(ParamsF32 params, float z1, float z2) {
        return NativeLibrary.number("lookback_time_between_f32", params, true, false, z1, z2).floatValue();
    }
    /** Calls {@code rm_cosmo_survey_comoving_volume}. See the user page for units.
      * @param params model parameters
      * @param z1 input, see the user page for its unit
      * @param z2 input, see the user page for its unit
      * @param areaDeg2 input, see the user page for its unit
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double surveyComovingVolume(Params params, double z1, double z2, double areaDeg2) {
        return NativeLibrary.number("survey_comoving_volume", params, false, false, z1, z2, areaDeg2).doubleValue();
    }
    /** Calls {@code rm_cosmo_survey_comoving_volume_f32}. See the user page for units.
      * @param params model parameters
      * @param z1 input, see the user page for its unit
      * @param z2 input, see the user page for its unit
      * @param areaDeg2 input, see the user page for its unit
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float surveyComovingVolume(ParamsF32 params, float z1, float z2, float areaDeg2) {
        return NativeLibrary.number("survey_comoving_volume_f32", params, true, false, z1, z2, areaDeg2).floatValue();
    }
    /** Calls {@code rm_cosmo_virial_overdensity_bn98}. See the user page for units.
      * @param params model parameters
      * @param z input, see the user page for its unit
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double virialOverdensityBn98(Params params, double z) {
        return NativeLibrary.number("virial_overdensity_bn98", params, false, false, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_virial_overdensity_bn98_f32}. See the user page for units.
      * @param params model parameters
      * @param z input, see the user page for its unit
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float virialOverdensityBn98(ParamsF32 params, float z) {
        return NativeLibrary.number("virial_overdensity_bn98_f32", params, true, false, z).floatValue();
    }
    /** Calls {@code rm_cosmo_halo_radius_kpc}. See the user page for units.
      * @param params model parameters
      * @param z input, see the user page for its unit
      * @param massMsun input, see the user page for its unit
      * @param overdensity input, see the user page for its unit
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double haloRadiusKpc(Params params, double z, double massMsun, double overdensity) {
        return NativeLibrary.number("halo_radius_kpc", params, false, false, z, massMsun, overdensity).doubleValue();
    }
    /** Calls {@code rm_cosmo_halo_radius_kpc_f32}. See the user page for units.
      * @param params model parameters
      * @param z input, see the user page for its unit
      * @param massMsun input, see the user page for its unit
      * @param overdensity input, see the user page for its unit
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float haloRadiusKpc(ParamsF32 params, float z, float massMsun, float overdensity) {
        return NativeLibrary.number("halo_radius_kpc_f32", params, true, false, z, massMsun, overdensity).floatValue();
    }
    /** Calls {@code rm_cosmo_halo_mass_msun}. See the user page for units.
      * @param params model parameters
      * @param z input, see the user page for its unit
      * @param radiusKpc input, see the user page for its unit
      * @param overdensity input, see the user page for its unit
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double haloMassMsun(Params params, double z, double radiusKpc, double overdensity) {
        return NativeLibrary.number("halo_mass_msun", params, false, false, z, radiusKpc, overdensity).doubleValue();
    }
    /** Calls {@code rm_cosmo_halo_mass_msun_f32}. See the user page for units.
      * @param params model parameters
      * @param z input, see the user page for its unit
      * @param radiusKpc input, see the user page for its unit
      * @param overdensity input, see the user page for its unit
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float haloMassMsun(ParamsF32 params, float z, float radiusKpc, float overdensity) {
        return NativeLibrary.number("halo_mass_msun_f32", params, true, false, z, radiusKpc, overdensity).floatValue();
    }
    /** Calls {@code rm_cosmo_luminosity_erg_s}. See the user page for units.
      * @param params model parameters
      * @param z input, see the user page for its unit
      * @param fluxErgSCm2 input, see the user page for its unit
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double luminosityErgS(Params params, double z, double fluxErgSCm2) {
        return NativeLibrary.number("luminosity_erg_s", params, false, false, z, fluxErgSCm2).doubleValue();
    }
    /** Calls {@code rm_cosmo_flux_erg_s_cm2}. See the user page for units.
      * @param params model parameters
      * @param z input, see the user page for its unit
      * @param luminosityErgS input, see the user page for its unit
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double fluxErgSCm2(Params params, double z, double luminosityErgS) {
        return NativeLibrary.number("flux_erg_s_cm2", params, false, false, z, luminosityErgS).doubleValue();
    }
    /** Calls {@code rm_cosmo_band_luminosity_erg_s}. See the user page for units.
      * @param params model parameters
      * @param z input, see the user page for its unit
      * @param fluxErgSCm2 input, see the user page for its unit
      * @param photonIndex input, see the user page for its unit
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double bandLuminosityErgS(Params params, double z, double fluxErgSCm2, double photonIndex) {
        return NativeLibrary.number("band_luminosity_erg_s", params, false, false, z, fluxErgSCm2, photonIndex).doubleValue();
    }
    /** Calls {@code rm_cosmo_nfw_density_msun_kpc3}. See the user page for units.
      * @param massMsun input, see the user page for its unit
      * @param radiusKpc input, see the user page for its unit
      * @param concentration input, see the user page for its unit
      * @param rKpc input, see the user page for its unit
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double nfwDensityMsunKpc3(double massMsun, double radiusKpc, double concentration, double rKpc) {
        return NativeLibrary.plain("nfw_density_msun_kpc3", false, massMsun, radiusKpc, concentration, rKpc).doubleValue();
    }
    /** Calls {@code rm_cosmo_nfw_density_msun_kpc3_f32}. See the user page for units.
      * @param massMsun input, see the user page for its unit
      * @param radiusKpc input, see the user page for its unit
      * @param concentration input, see the user page for its unit
      * @param rKpc input, see the user page for its unit
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float nfwDensityMsunKpc3(float massMsun, float radiusKpc, float concentration, float rKpc) {
        return NativeLibrary.plain("nfw_density_msun_kpc3_f32", true, massMsun, radiusKpc, concentration, rKpc).floatValue();
    }
    /** Calls {@code rm_cosmo_nfw_enclosed_mass_msun}. See the user page for units.
      * @param massMsun input, see the user page for its unit
      * @param radiusKpc input, see the user page for its unit
      * @param concentration input, see the user page for its unit
      * @param rKpc input, see the user page for its unit
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double nfwEnclosedMassMsun(double massMsun, double radiusKpc, double concentration, double rKpc) {
        return NativeLibrary.plain("nfw_enclosed_mass_msun", false, massMsun, radiusKpc, concentration, rKpc).doubleValue();
    }
    /** Calls {@code rm_cosmo_nfw_enclosed_mass_msun_f32}. See the user page for units.
      * @param massMsun input, see the user page for its unit
      * @param radiusKpc input, see the user page for its unit
      * @param concentration input, see the user page for its unit
      * @param rKpc input, see the user page for its unit
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float nfwEnclosedMassMsun(float massMsun, float radiusKpc, float concentration, float rKpc) {
        return NativeLibrary.plain("nfw_enclosed_mass_msun_f32", true, massMsun, radiusKpc, concentration, rKpc).floatValue();
    }
    /** Calls {@code rm_cosmo_nfw_circular_velocity_km_s}. See the user page for units.
      * @param massMsun input, see the user page for its unit
      * @param radiusKpc input, see the user page for its unit
      * @param concentration input, see the user page for its unit
      * @param rKpc input, see the user page for its unit
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double nfwCircularVelocityKmS(double massMsun, double radiusKpc, double concentration, double rKpc) {
        return NativeLibrary.plain("nfw_circular_velocity_km_s", false, massMsun, radiusKpc, concentration, rKpc).doubleValue();
    }
    /** Calls {@code rm_cosmo_nfw_circular_velocity_km_s_f32}. See the user page for units.
      * @param massMsun input, see the user page for its unit
      * @param radiusKpc input, see the user page for its unit
      * @param concentration input, see the user page for its unit
      * @param rKpc input, see the user page for its unit
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float nfwCircularVelocityKmS(float massMsun, float radiusKpc, float concentration, float rKpc) {
        return NativeLibrary.plain("nfw_circular_velocity_km_s_f32", true, massMsun, radiusKpc, concentration, rKpc).floatValue();
    }
    /** Calls {@code rm_cosmo_nfw_potential_km2_s2}. See the user page for units.
      * @param massMsun input, see the user page for its unit
      * @param radiusKpc input, see the user page for its unit
      * @param concentration input, see the user page for its unit
      * @param rKpc input, see the user page for its unit
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double nfwPotentialKm2S2(double massMsun, double radiusKpc, double concentration, double rKpc) {
        return NativeLibrary.plain("nfw_potential_km2_s2", false, massMsun, radiusKpc, concentration, rKpc).doubleValue();
    }
    /** Calls {@code rm_cosmo_nfw_potential_km2_s2_f32}. See the user page for units.
      * @param massMsun input, see the user page for its unit
      * @param radiusKpc input, see the user page for its unit
      * @param concentration input, see the user page for its unit
      * @param rKpc input, see the user page for its unit
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float nfwPotentialKm2S2(float massMsun, float radiusKpc, float concentration, float rKpc) {
        return NativeLibrary.plain("nfw_potential_km2_s2_f32", true, massMsun, radiusKpc, concentration, rKpc).floatValue();
    }
    /** Calls {@code rm_cosmo_nfw_convert_concentration}. See the user page for units.
      * @param concentration input, see the user page for its unit
      * @param overdensityFrom input, see the user page for its unit
      * @param overdensityTo input, see the user page for its unit
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double nfwConvertConcentration(double concentration, double overdensityFrom, double overdensityTo) {
        return NativeLibrary.plain("nfw_convert_concentration", false, concentration, overdensityFrom, overdensityTo).doubleValue();
    }
    /** Calls {@code rm_cosmo_nfw_convert_concentration_f32}. See the user page for units.
      * @param concentration input, see the user page for its unit
      * @param overdensityFrom input, see the user page for its unit
      * @param overdensityTo input, see the user page for its unit
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float nfwConvertConcentration(float concentration, float overdensityFrom, float overdensityTo) {
        return NativeLibrary.plain("nfw_convert_concentration_f32", true, concentration, overdensityFrom, overdensityTo).floatValue();
    }
    /** Calls {@code rm_cosmo_halo_concentration}. See the user page for units.
      * @param key name of the record
      * @param massMsunPerH input, see the user page for its unit
      * @param z input, see the user page for its unit
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double haloConcentration(String key, double massMsunPerH, double z) {
        return NativeLibrary.keyed("halo_concentration", false, key, massMsunPerH, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_halo_concentration_f32}. See the user page for units.
      * @param key name of the record
      * @param massMsunPerH input, see the user page for its unit
      * @param z input, see the user page for its unit
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float haloConcentration(String key, float massMsunPerH, float z) {
        return NativeLibrary.keyed("halo_concentration_f32", true, key, massMsunPerH, z).floatValue();
    }
    /** Calls {@code rm_cosmo_halo_multiplicity}. See the user page for units.
      * @param key name of the record
      * @param sigma input, see the user page for its unit
      * @param z input, see the user page for its unit
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double haloMultiplicity(String key, double sigma, double z) {
        return NativeLibrary.keyed("halo_multiplicity", false, key, sigma, z).doubleValue();
    }
    /** Calls {@code rm_cosmo_halo_multiplicity_f32}. See the user page for units.
      * @param key name of the record
      * @param sigma input, see the user page for its unit
      * @param z input, see the user page for its unit
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static float haloMultiplicity(String key, float sigma, float z) {
        return NativeLibrary.keyed("halo_multiplicity_f32", true, key, sigma, z).floatValue();
    }
    /** Calls {@code rm_cosmo_set_count}.
     * @return the number of named parameter sets
     */
    public static int setCount() { return NativeLibrary.setCount(); }
    /** Calls {@code rm_cosmo_set_key}.
     * @param index place of the set, from 0 below {@link #setCount()}
     * @return the key of the set
     * @throws CosmoException if the index is out of range
     */
    public static String setKey(int index) { return NativeLibrary.setKey(index); }
    /** Calls {@code rm_cosmo_set_values_of}. See the user page for the order of the 25 numbers.
     * @param key name of the set
     * @return 25 numbers: for each of h0, om0, ode0, obH2, ocH2, nS and sigma8 the value, the upper and the lower error; then tCmb0, nEff, sumMNuEv and ob0 (NaN when the table gives none)
     * @throws CosmoException if the key is unknown
     */
    public static double[] setValuesOf(String key) { return NativeLibrary.setValues(key); }
    /** Calls {@code rm_cosmo_set_params}.
     * @param key name of the set
     * @param useRadiation true to take the temperature and neutrino number of the set when it has both
     * @return the flat model of the set
     * @throws CosmoException if the key is unknown
     */
    public static Params setParams(String key, boolean useRadiation) { return NativeLibrary.setParams(key, useRadiation); }

    // Settings forms: the model and the constants are in the settings.
    /** Calls {@code rm_cosmo_settings_comoving_distance}: the model and the constants come from the settings.
     * @param z the number in the unit of the user page
     * @param settings the settings
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double comovingDistance(double z, Settings settings) {
        return settings.call("comoving_distance", z);
    }
    /** Calls {@code rm_cosmo_settings_luminosity_distance}: the model and the constants come from the settings.
     * @param z the number in the unit of the user page
     * @param settings the settings
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double luminosityDistance(double z, Settings settings) {
        return settings.call("luminosity_distance", z);
    }
    /** Calls {@code rm_cosmo_settings_angular_diameter_distance}: the model and the constants come from the settings.
     * @param z the number in the unit of the user page
     * @param settings the settings
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double angularDiameterDistance(double z, Settings settings) {
        return settings.call("angular_diameter_distance", z);
    }
    /** Calls {@code rm_cosmo_settings_distance_modulus}: the model and the constants come from the settings.
     * @param z the number in the unit of the user page
     * @param settings the settings
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double distanceModulus(double z, Settings settings) {
        return settings.call("distance_modulus", z);
    }
    /** Calls {@code rm_cosmo_settings_lookback_time}: the model and the constants come from the settings.
     * @param z the number in the unit of the user page
     * @param settings the settings
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double lookbackTime(double z, Settings settings) {
        return settings.call("lookback_time", z);
    }
    /** Calls {@code rm_cosmo_settings_age}: the model and the constants come from the settings.
     * @param z the number in the unit of the user page
     * @param settings the settings
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double age(double z, Settings settings) {
        return settings.call("age", z);
    }
    /** Calls {@code rm_cosmo_settings_proper_kpc_per_arcsec}: the model and the constants come from the settings.
     * @param z the number in the unit of the user page
     * @param settings the settings
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double properKpcPerArcsec(double z, Settings settings) {
        return settings.call("proper_kpc_per_arcsec", z);
    }
    /** Calls {@code rm_cosmo_settings_luminosity_erg_s}: the model and the constants come from the settings.
     * @param z the number in the unit of the user page
     * @param fluxErgSCm2 the number in the unit of the user page
     * @param settings the settings
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double luminosityErgS(double z, double fluxErgSCm2, Settings settings) {
        return settings.call("luminosity_erg_s", z, fluxErgSCm2);
    }
    /** Calls {@code rm_cosmo_settings_halo_radius_kpc}: the model and the constants come from the settings.
     * @param z the number in the unit of the user page
     * @param massMsun the number in the unit of the user page
     * @param settings the settings
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double haloRadiusKpc(double z, double massMsun, Settings settings) {
        return settings.call("halo_radius_kpc", z, massMsun);
    }
    /** Calls {@code rm_cosmo_settings_halo_mass_msun}: the model and the constants come from the settings.
     * @param z the number in the unit of the user page
     * @param radiusKpc the number in the unit of the user page
     * @param settings the settings
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double haloMassMsun(double z, double radiusKpc, Settings settings) {
        return settings.call("halo_mass_msun", z, radiusKpc);
    }
    /** Calls {@code rm_cosmo_settings_halo_concentration}: the model and the constants come from the settings.
     * @param massMsun the number in the unit of the user page
     * @param z the number in the unit of the user page
     * @param settings the settings
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double haloConcentration(double massMsun, double z, Settings settings) {
        return settings.call("halo_concentration", massMsun, z);
    }
    /** Calls {@code rm_cosmo_settings_halo_multiplicity}: the model and the constants come from the settings.
     * @param sigma the number in the unit of the user page
     * @param z the number in the unit of the user page
     * @param settings the settings
     * @return computed value in the units documented on the user page
     * @throws CosmoException if the C library rejects the call
     */
    public static double haloMultiplicity(double sigma, double z, Settings settings) {
        return settings.call("halo_multiplicity", sigma, z);
    }
}
