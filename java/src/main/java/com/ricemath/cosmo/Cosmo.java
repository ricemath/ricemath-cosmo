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
}
