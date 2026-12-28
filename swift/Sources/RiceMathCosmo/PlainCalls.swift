// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.
// Plain calls with Double and Float numbers.
import CRiceMathCosmo

extension Cosmo {
    /// Calls `rm_cosmo_model`. Throws `CosmoError` when the call fails.
    public static func model(_ params: Params) throws -> ModelValues {
        var cParams = params.c
        var cOut = rm_cosmo_model_values()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_model(&cParams, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return ModelValues(cOut)
    }

    /// Calls `rm_cosmo_model_f32`. Throws `CosmoError` when the call fails.
    public static func model(_ params: ParamsF32) throws -> ModelValuesF32 {
        var cParams = params.c
        var cOut = rm_cosmo_model_values_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_model_f32(&cParams, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return ModelValuesF32(cOut)
    }

    /// Calls `rm_cosmo_e_function`. Throws `CosmoError` when the call fails.
    public static func eFunction(_ params: Params, _ z: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_e_function(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_e_function_f32`. Throws `CosmoError` when the call fails.
    public static func eFunction(_ params: ParamsF32, _ z: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_e_function_f32(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_inv_e_function`. Throws `CosmoError` when the call fails.
    public static func invEFunction(_ params: Params, _ z: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_inv_e_function(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_inv_e_function_f32`. Throws `CosmoError` when the call fails.
    public static func invEFunction(_ params: ParamsF32, _ z: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_inv_e_function_f32(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_hubble_parameter`. Throws `CosmoError` when the call fails.
    public static func hubbleParameter(_ params: Params, _ z: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_hubble_parameter(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_hubble_parameter_f32`. Throws `CosmoError` when the call fails.
    public static func hubbleParameter(_ params: ParamsF32, _ z: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_hubble_parameter_f32(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_comoving_distance`. Throws `CosmoError` when the call fails.
    public static func comovingDistance(_ params: Params, _ z: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_distance(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_comoving_distance_f32`. Throws `CosmoError` when the call fails.
    public static func comovingDistance(_ params: ParamsF32, _ z: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_distance_f32(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_luminosity_distance`. Throws `CosmoError` when the call fails.
    public static func luminosityDistance(_ params: Params, _ z: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_luminosity_distance(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_luminosity_distance_f32`. Throws `CosmoError` when the call fails.
    public static func luminosityDistance(_ params: ParamsF32, _ z: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_luminosity_distance_f32(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_angular_diameter_distance`. Throws `CosmoError` when the call fails.
    public static func angularDiameterDistance(_ params: Params, _ z: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_angular_diameter_distance(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_angular_diameter_distance_f32`. Throws `CosmoError` when the call fails.
    public static func angularDiameterDistance(_ params: ParamsF32, _ z: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_angular_diameter_distance_f32(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_omega_matter`. Throws `CosmoError` when the call fails.
    public static func omegaMatter(_ params: Params, _ z: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_matter(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_omega_matter_f32`. Throws `CosmoError` when the call fails.
    public static func omegaMatter(_ params: ParamsF32, _ z: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_matter_f32(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_omega_dark_energy`. Throws `CosmoError` when the call fails.
    public static func omegaDarkEnergy(_ params: Params, _ z: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_dark_energy(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_omega_dark_energy_f32`. Throws `CosmoError` when the call fails.
    public static func omegaDarkEnergy(_ params: ParamsF32, _ z: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_dark_energy_f32(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_omega_photon`. Throws `CosmoError` when the call fails.
    public static func omegaPhoton(_ params: Params, _ z: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_photon(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_omega_photon_f32`. Throws `CosmoError` when the call fails.
    public static func omegaPhoton(_ params: ParamsF32, _ z: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_photon_f32(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_omega_neutrino`. Throws `CosmoError` when the call fails.
    public static func omegaNeutrino(_ params: Params, _ z: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_neutrino(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_omega_neutrino_f32`. Throws `CosmoError` when the call fails.
    public static func omegaNeutrino(_ params: ParamsF32, _ z: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_neutrino_f32(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_omega_curvature`. Throws `CosmoError` when the call fails.
    public static func omegaCurvature(_ params: Params, _ z: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_curvature(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_omega_curvature_f32`. Throws `CosmoError` when the call fails.
    public static func omegaCurvature(_ params: ParamsF32, _ z: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_curvature_f32(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_dark_energy_density_scale`. Throws `CosmoError` when the call fails.
    public static func darkEnergyDensityScale(_ params: Params, _ z: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_dark_energy_density_scale(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_dark_energy_density_scale_f32`. Throws `CosmoError` when the call fails.
    public static func darkEnergyDensityScale(_ params: ParamsF32, _ z: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_dark_energy_density_scale_f32(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_dark_energy_w`. Throws `CosmoError` when the call fails.
    public static func darkEnergyW(_ params: Params, _ z: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_dark_energy_w(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_dark_energy_w_f32`. Throws `CosmoError` when the call fails.
    public static func darkEnergyW(_ params: ParamsF32, _ z: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_dark_energy_w_f32(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_critical_density`. Throws `CosmoError` when the call fails.
    public static func criticalDensity(_ params: Params, _ z: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_critical_density(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_critical_density_f32`. Throws `CosmoError` when the call fails.
    public static func criticalDensity(_ params: ParamsF32, _ z: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_critical_density_f32(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_lookback_time`. Throws `CosmoError` when the call fails.
    public static func lookbackTime(_ params: Params, _ z: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_lookback_time(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_lookback_time_f32`. Throws `CosmoError` when the call fails.
    public static func lookbackTime(_ params: ParamsF32, _ z: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_lookback_time_f32(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_age`. Throws `CosmoError` when the call fails.
    public static func age(_ params: Params, _ z: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_age(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_age_f32`. Throws `CosmoError` when the call fails.
    public static func age(_ params: ParamsF32, _ z: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_age_f32(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_transverse_comoving_distance`. Throws `CosmoError` when the call fails.
    public static func transverseComovingDistance(_ params: Params, _ z: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_transverse_comoving_distance(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_transverse_comoving_distance_f32`. Throws `CosmoError` when the call fails.
    public static func transverseComovingDistance(_ params: ParamsF32, _ z: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_transverse_comoving_distance_f32(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_comoving_volume`. Throws `CosmoError` when the call fails.
    public static func comovingVolume(_ params: Params, _ z: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_volume(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_comoving_volume_f32`. Throws `CosmoError` when the call fails.
    public static func comovingVolume(_ params: ParamsF32, _ z: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_volume_f32(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_differential_comoving_volume`. Throws `CosmoError` when the call fails.
    public static func differentialComovingVolume(_ params: Params, _ z: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_differential_comoving_volume(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_differential_comoving_volume_f32`. Throws `CosmoError` when the call fails.
    public static func differentialComovingVolume(_ params: ParamsF32, _ z: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_differential_comoving_volume_f32(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_distance_modulus`. Throws `CosmoError` when the call fails.
    public static func distanceModulus(_ params: Params, _ z: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_distance_modulus(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_distance_modulus_f32`. Throws `CosmoError` when the call fails.
    public static func distanceModulus(_ params: ParamsF32, _ z: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_distance_modulus_f32(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_proper_kpc_per_arcmin`. Throws `CosmoError` when the call fails.
    public static func properKpcPerArcmin(_ params: Params, _ z: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_proper_kpc_per_arcmin(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_proper_kpc_per_arcmin_f32`. Throws `CosmoError` when the call fails.
    public static func properKpcPerArcmin(_ params: ParamsF32, _ z: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_proper_kpc_per_arcmin_f32(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_comoving_kpc_per_arcmin`. Throws `CosmoError` when the call fails.
    public static func comovingKpcPerArcmin(_ params: Params, _ z: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_kpc_per_arcmin(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_comoving_kpc_per_arcmin_f32`. Throws `CosmoError` when the call fails.
    public static func comovingKpcPerArcmin(_ params: ParamsF32, _ z: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_kpc_per_arcmin_f32(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_hubble_time`. Throws `CosmoError` when the call fails.
    public static func hubbleTime(_ params: Params) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_hubble_time(&cParams, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_hubble_time_f32`. Throws `CosmoError` when the call fails.
    public static func hubbleTime(_ params: ParamsF32) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_hubble_time_f32(&cParams, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_hubble_distance`. Throws `CosmoError` when the call fails.
    public static func hubbleDistance(_ params: Params) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_hubble_distance(&cParams, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_hubble_distance_f32`. Throws `CosmoError` when the call fails.
    public static func hubbleDistance(_ params: ParamsF32) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_hubble_distance_f32(&cParams, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_comoving_distance_between`. Throws `CosmoError` when the call fails.
    public static func comovingDistanceBetween(_ params: Params, _ z1: Double, _ z2: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_distance_between(&cParams, z1, z2, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_comoving_distance_between_f32`. Throws `CosmoError` when the call fails.
    public static func comovingDistanceBetween(_ params: ParamsF32, _ z1: Float, _ z2: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_distance_between_f32(&cParams, z1, z2, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_angular_diameter_distance_between`. Throws `CosmoError` when the call fails.
    public static func angularDiameterDistanceBetween(_ params: Params, _ z1: Double, _ z2: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_angular_diameter_distance_between(&cParams, z1, z2, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_angular_diameter_distance_between_f32`. Throws `CosmoError` when the call fails.
    public static func angularDiameterDistanceBetween(_ params: ParamsF32, _ z1: Float, _ z2: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_angular_diameter_distance_between_f32(&cParams, z1, z2, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_redshift_at_comoving_distance`. Throws `CosmoError` when the call fails.
    public static func redshiftAtComovingDistance(_ params: Params, _ value: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_comoving_distance(&cParams, value, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_redshift_at_comoving_distance_f32`. Throws `CosmoError` when the call fails.
    public static func redshiftAtComovingDistance(_ params: ParamsF32, _ value: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_comoving_distance_f32(&cParams, value, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_redshift_at_luminosity_distance`. Throws `CosmoError` when the call fails.
    public static func redshiftAtLuminosityDistance(_ params: Params, _ value: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_luminosity_distance(&cParams, value, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_redshift_at_luminosity_distance_f32`. Throws `CosmoError` when the call fails.
    public static func redshiftAtLuminosityDistance(_ params: ParamsF32, _ value: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_luminosity_distance_f32(&cParams, value, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_redshift_at_distance_modulus`. Throws `CosmoError` when the call fails.
    public static func redshiftAtDistanceModulus(_ params: Params, _ value: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_distance_modulus(&cParams, value, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_redshift_at_distance_modulus_f32`. Throws `CosmoError` when the call fails.
    public static func redshiftAtDistanceModulus(_ params: ParamsF32, _ value: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_distance_modulus_f32(&cParams, value, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_redshift_at_lookback_time`. Throws `CosmoError` when the call fails.
    public static func redshiftAtLookbackTime(_ params: Params, _ value: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_lookback_time(&cParams, value, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_redshift_at_lookback_time_f32`. Throws `CosmoError` when the call fails.
    public static func redshiftAtLookbackTime(_ params: ParamsF32, _ value: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_lookback_time_f32(&cParams, value, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_redshift_at_age`. Throws `CosmoError` when the call fails.
    public static func redshiftAtAge(_ params: Params, _ value: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_age(&cParams, value, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_redshift_at_age_f32`. Throws `CosmoError` when the call fails.
    public static func redshiftAtAge(_ params: ParamsF32, _ value: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_age_f32(&cParams, value, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_growth_factor`. Throws `CosmoError` when the call fails.
    public static func growthFactor(_ params: Params, _ z: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_growth_factor(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_growth_factor_f32`. Throws `CosmoError` when the call fails.
    public static func growthFactor(_ params: ParamsF32, _ z: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_growth_factor_f32(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_growth_rate`. Throws `CosmoError` when the call fails.
    public static func growthRate(_ params: Params, _ z: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_growth_rate(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_growth_rate_f32`. Throws `CosmoError` when the call fails.
    public static func growthRate(_ params: ParamsF32, _ z: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_growth_rate_f32(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_particle_horizon`. Throws `CosmoError` when the call fails.
    public static func particleHorizon(_ params: Params, _ z: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_particle_horizon(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_particle_horizon_f32`. Throws `CosmoError` when the call fails.
    public static func particleHorizon(_ params: ParamsF32, _ z: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_particle_horizon_f32(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_sound_horizon`. Throws `CosmoError` when the call fails.
    public static func soundHorizon(_ params: Params, _ ob0: Double, _ z: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_sound_horizon(&cParams, ob0, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_sound_horizon_f32`. Throws `CosmoError` when the call fails.
    public static func soundHorizon(_ params: ParamsF32, _ ob0: Float, _ z: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_sound_horizon_f32(&cParams, ob0, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_comoving_volume_between`. Throws `CosmoError` when the call fails.
    public static func comovingVolumeBetween(_ params: Params, _ z1: Double, _ z2: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_volume_between(&cParams, z1, z2, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_comoving_volume_between_f32`. Throws `CosmoError` when the call fails.
    public static func comovingVolumeBetween(_ params: ParamsF32, _ z1: Float, _ z2: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_volume_between_f32(&cParams, z1, z2, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_power_spectrum_eh98`. Throws `CosmoError` when the call fails.
    public static func powerSpectrumEh98(_ params: Params, _ k: Double, _ z: Double, _ nS: Double, _ amplitude: Double, _ omegaB: Double, _ tCmb: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_power_spectrum_eh98(&cParams, k, z, nS, amplitude, omegaB, tCmb, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_power_spectrum_eh98_f32`. Throws `CosmoError` when the call fails.
    public static func powerSpectrumEh98(_ params: ParamsF32, _ k: Float, _ z: Float, _ nS: Float, _ amplitude: Float, _ omegaB: Float, _ tCmb: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_power_spectrum_eh98_f32(&cParams, k, z, nS, amplitude, omegaB, tCmb, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_sigma8_from_amplitude`. Throws `CosmoError` when the call fails.
    public static func sigma8FromAmplitude(_ params: Params, _ nS: Double, _ amplitude: Double, _ omegaB: Double, _ tCmb: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_sigma8_from_amplitude(&cParams, nS, amplitude, omegaB, tCmb, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_sigma8_from_amplitude_f32`. Throws `CosmoError` when the call fails.
    public static func sigma8FromAmplitude(_ params: ParamsF32, _ nS: Float, _ amplitude: Float, _ omegaB: Float, _ tCmb: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_sigma8_from_amplitude_f32(&cParams, nS, amplitude, omegaB, tCmb, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_amplitude_from_sigma8`. Throws `CosmoError` when the call fails.
    public static func amplitudeFromSigma8(_ params: Params, _ nS: Double, _ sigma8: Double, _ omegaB: Double, _ tCmb: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_amplitude_from_sigma8(&cParams, nS, sigma8, omegaB, tCmb, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_amplitude_from_sigma8_f32`. Throws `CosmoError` when the call fails.
    public static func amplitudeFromSigma8(_ params: ParamsF32, _ nS: Float, _ sigma8: Float, _ omegaB: Float, _ tCmb: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_amplitude_from_sigma8_f32(&cParams, nS, sigma8, omegaB, tCmb, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_transfer_eh98`. Throws `CosmoError` when the call fails.
    public static func transferEh98(_ k: Double, _ omegaM: Double, _ omegaB: Double, _ h: Double, _ tCmb: Double) throws -> Double {
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_transfer_eh98(k, omegaM, omegaB, h, tCmb, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_transfer_eh98_f32`. Throws `CosmoError` when the call fails.
    public static func transferEh98(_ k: Float, _ omegaM: Float, _ omegaB: Float, _ h: Float, _ tCmb: Float) throws -> Float {
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_transfer_eh98_f32(k, omegaM, omegaB, h, tCmb, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_transfer_eh98_nowiggle`. Throws `CosmoError` when the call fails.
    public static func transferEh98Nowiggle(_ k: Double, _ omegaM: Double, _ omegaB: Double, _ h: Double, _ tCmb: Double) throws -> Double {
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_transfer_eh98_nowiggle(k, omegaM, omegaB, h, tCmb, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_transfer_eh98_nowiggle_f32`. Throws `CosmoError` when the call fails.
    public static func transferEh98Nowiggle(_ k: Float, _ omegaM: Float, _ omegaB: Float, _ h: Float, _ tCmb: Float) throws -> Float {
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_transfer_eh98_nowiggle_f32(k, omegaM, omegaB, h, tCmb, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_recombination_redshift_hs96`. Throws `CosmoError` when the call fails.
    public static func recombinationRedshiftHs96(_ baryonH2: Double, _ matterH2: Double) throws -> Double {
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_recombination_redshift_hs96(baryonH2, matterH2, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_recombination_redshift_hs96_f32`. Throws `CosmoError` when the call fails.
    public static func recombinationRedshiftHs96(_ baryonH2: Float, _ matterH2: Float) throws -> Float {
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_recombination_redshift_hs96_f32(baryonH2, matterH2, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_drag_redshift_eh98`. Throws `CosmoError` when the call fails.
    public static func dragRedshiftEh98(_ baryonH2: Double, _ matterH2: Double) throws -> Double {
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_drag_redshift_eh98(baryonH2, matterH2, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_drag_redshift_eh98_f32`. Throws `CosmoError` when the call fails.
    public static func dragRedshiftEh98(_ baryonH2: Float, _ matterH2: Float) throws -> Float {
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_drag_redshift_eh98_f32(baryonH2, matterH2, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_proper_kpc_per_arcsec`. Throws `CosmoError` when the call fails.
    public static func properKpcPerArcsec(_ params: Params, _ z: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_proper_kpc_per_arcsec(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_proper_kpc_per_arcsec_f32`. Throws `CosmoError` when the call fails.
    public static func properKpcPerArcsec(_ params: ParamsF32, _ z: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_proper_kpc_per_arcsec_f32(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_lookback_time_between`. Throws `CosmoError` when the call fails.
    public static func lookbackTimeBetween(_ params: Params, _ z1: Double, _ z2: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_lookback_time_between(&cParams, z1, z2, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_lookback_time_between_f32`. Throws `CosmoError` when the call fails.
    public static func lookbackTimeBetween(_ params: ParamsF32, _ z1: Float, _ z2: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_lookback_time_between_f32(&cParams, z1, z2, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_survey_comoving_volume`. Throws `CosmoError` when the call fails.
    public static func surveyComovingVolume(_ params: Params, _ z1: Double, _ z2: Double, _ areaDeg2: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_survey_comoving_volume(&cParams, z1, z2, areaDeg2, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_survey_comoving_volume_f32`. Throws `CosmoError` when the call fails.
    public static func surveyComovingVolume(_ params: ParamsF32, _ z1: Float, _ z2: Float, _ areaDeg2: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_survey_comoving_volume_f32(&cParams, z1, z2, areaDeg2, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_virial_overdensity_bn98`. Throws `CosmoError` when the call fails.
    public static func virialOverdensityBn98(_ params: Params, _ z: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_virial_overdensity_bn98(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_virial_overdensity_bn98_f32`. Throws `CosmoError` when the call fails.
    public static func virialOverdensityBn98(_ params: ParamsF32, _ z: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_virial_overdensity_bn98_f32(&cParams, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_halo_radius_kpc`. Throws `CosmoError` when the call fails.
    public static func haloRadiusKpc(_ params: Params, _ z: Double, _ massMsun: Double, _ overdensity: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_halo_radius_kpc(&cParams, z, massMsun, overdensity, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_halo_radius_kpc_f32`. Throws `CosmoError` when the call fails.
    public static func haloRadiusKpc(_ params: ParamsF32, _ z: Float, _ massMsun: Float, _ overdensity: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_halo_radius_kpc_f32(&cParams, z, massMsun, overdensity, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_halo_mass_msun`. Throws `CosmoError` when the call fails.
    public static func haloMassMsun(_ params: Params, _ z: Double, _ radiusKpc: Double, _ overdensity: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_halo_mass_msun(&cParams, z, radiusKpc, overdensity, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_halo_mass_msun_f32`. Throws `CosmoError` when the call fails.
    public static func haloMassMsun(_ params: ParamsF32, _ z: Float, _ radiusKpc: Float, _ overdensity: Float) throws -> Float {
        var cParams = params.c
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_halo_mass_msun_f32(&cParams, z, radiusKpc, overdensity, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_luminosity_erg_s`. Throws `CosmoError` when the call fails.
    public static func luminosityErgS(_ params: Params, _ z: Double, _ fluxErgSCm2: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_luminosity_erg_s(&cParams, z, fluxErgSCm2, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_flux_erg_s_cm2`. Throws `CosmoError` when the call fails.
    public static func fluxErgSCm2(_ params: Params, _ z: Double, _ luminosityErgS: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_flux_erg_s_cm2(&cParams, z, luminosityErgS, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_band_luminosity_erg_s`. Throws `CosmoError` when the call fails.
    public static func bandLuminosityErgS(_ params: Params, _ z: Double, _ fluxErgSCm2: Double, _ photonIndex: Double) throws -> Double {
        var cParams = params.c
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_band_luminosity_erg_s(&cParams, z, fluxErgSCm2, photonIndex, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_nfw_density_msun_kpc3`. Throws `CosmoError` when the call fails.
    public static func nfwDensityMsunKpc3(_ massMsun: Double, _ radiusKpc: Double, _ concentration: Double, _ rKpc: Double) throws -> Double {
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_nfw_density_msun_kpc3(massMsun, radiusKpc, concentration, rKpc, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_nfw_density_msun_kpc3_f32`. Throws `CosmoError` when the call fails.
    public static func nfwDensityMsunKpc3(_ massMsun: Float, _ radiusKpc: Float, _ concentration: Float, _ rKpc: Float) throws -> Float {
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_nfw_density_msun_kpc3_f32(massMsun, radiusKpc, concentration, rKpc, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_nfw_enclosed_mass_msun`. Throws `CosmoError` when the call fails.
    public static func nfwEnclosedMassMsun(_ massMsun: Double, _ radiusKpc: Double, _ concentration: Double, _ rKpc: Double) throws -> Double {
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_nfw_enclosed_mass_msun(massMsun, radiusKpc, concentration, rKpc, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_nfw_enclosed_mass_msun_f32`. Throws `CosmoError` when the call fails.
    public static func nfwEnclosedMassMsun(_ massMsun: Float, _ radiusKpc: Float, _ concentration: Float, _ rKpc: Float) throws -> Float {
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_nfw_enclosed_mass_msun_f32(massMsun, radiusKpc, concentration, rKpc, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_nfw_circular_velocity_km_s`. Throws `CosmoError` when the call fails.
    public static func nfwCircularVelocityKmS(_ massMsun: Double, _ radiusKpc: Double, _ concentration: Double, _ rKpc: Double) throws -> Double {
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_nfw_circular_velocity_km_s(massMsun, radiusKpc, concentration, rKpc, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_nfw_circular_velocity_km_s_f32`. Throws `CosmoError` when the call fails.
    public static func nfwCircularVelocityKmS(_ massMsun: Float, _ radiusKpc: Float, _ concentration: Float, _ rKpc: Float) throws -> Float {
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_nfw_circular_velocity_km_s_f32(massMsun, radiusKpc, concentration, rKpc, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_nfw_potential_km2_s2`. Throws `CosmoError` when the call fails.
    public static func nfwPotentialKm2S2(_ massMsun: Double, _ radiusKpc: Double, _ concentration: Double, _ rKpc: Double) throws -> Double {
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_nfw_potential_km2_s2(massMsun, radiusKpc, concentration, rKpc, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_nfw_potential_km2_s2_f32`. Throws `CosmoError` when the call fails.
    public static func nfwPotentialKm2S2(_ massMsun: Float, _ radiusKpc: Float, _ concentration: Float, _ rKpc: Float) throws -> Float {
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_nfw_potential_km2_s2_f32(massMsun, radiusKpc, concentration, rKpc, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_nfw_convert_concentration`. Throws `CosmoError` when the call fails.
    public static func nfwConvertConcentration(_ concentration: Double, _ overdensityFrom: Double, _ overdensityTo: Double) throws -> Double {
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_nfw_convert_concentration(concentration, overdensityFrom, overdensityTo, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_nfw_convert_concentration_f32`. Throws `CosmoError` when the call fails.
    public static func nfwConvertConcentration(_ concentration: Float, _ overdensityFrom: Float, _ overdensityTo: Float) throws -> Float {
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_nfw_convert_concentration_f32(concentration, overdensityFrom, overdensityTo, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_halo_concentration`. Throws `CosmoError` when the call fails.
    public static func haloConcentration(_ key: String, _ massMsunPerH: Double, _ z: Double) throws -> Double {
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_halo_concentration(key, massMsunPerH, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_halo_concentration_f32`. Throws `CosmoError` when the call fails.
    public static func haloConcentration(_ key: String, _ massMsunPerH: Float, _ z: Float) throws -> Float {
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_halo_concentration_f32(key, massMsunPerH, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_halo_multiplicity`. Throws `CosmoError` when the call fails.
    public static func haloMultiplicity(_ key: String, _ sigma: Double, _ z: Double) throws -> Double {
        var cOut: Double = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_halo_multiplicity(key, sigma, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_halo_multiplicity_f32`. Throws `CosmoError` when the call fails.
    public static func haloMultiplicity(_ key: String, _ sigma: Float, _ z: Float) throws -> Float {
        var cOut: Float = 0
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_halo_multiplicity_f32(key, sigma, z, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return cOut
    }

    /// Calls `rm_cosmo_set_params`. Throws `CosmoError` when the call fails.
    public static func setParams(_ key: String, _ useRadiation: Int32) throws -> Params {
        var cOut = rm_cosmo_params()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_set_params(key, useRadiation, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Params(cOut)
    }
}
