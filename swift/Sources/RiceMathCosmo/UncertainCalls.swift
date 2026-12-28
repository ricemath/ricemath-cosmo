// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.
// Calls with measured inputs.
import CRiceMathCosmo

extension Cosmo {
    /// Calls `rm_cosmo_omega_matter_u`. Throws `CosmoError` when the call fails.
    public static func omegaMatter(_ params: ParamsU, _ z: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_matter_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_omega_matter_f32_u`. Throws `CosmoError` when the call fails.
    public static func omegaMatter(_ params: ParamsF32U, _ z: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_matter_f32_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_omega_dark_energy_u`. Throws `CosmoError` when the call fails.
    public static func omegaDarkEnergy(_ params: ParamsU, _ z: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_dark_energy_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_omega_dark_energy_f32_u`. Throws `CosmoError` when the call fails.
    public static func omegaDarkEnergy(_ params: ParamsF32U, _ z: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_dark_energy_f32_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_omega_photon_u`. Throws `CosmoError` when the call fails.
    public static func omegaPhoton(_ params: ParamsU, _ z: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_photon_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_omega_photon_f32_u`. Throws `CosmoError` when the call fails.
    public static func omegaPhoton(_ params: ParamsF32U, _ z: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_photon_f32_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_omega_neutrino_u`. Throws `CosmoError` when the call fails.
    public static func omegaNeutrino(_ params: ParamsU, _ z: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_neutrino_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_omega_neutrino_f32_u`. Throws `CosmoError` when the call fails.
    public static func omegaNeutrino(_ params: ParamsF32U, _ z: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_neutrino_f32_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_omega_curvature_u`. Throws `CosmoError` when the call fails.
    public static func omegaCurvature(_ params: ParamsU, _ z: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_curvature_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_omega_curvature_f32_u`. Throws `CosmoError` when the call fails.
    public static func omegaCurvature(_ params: ParamsF32U, _ z: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_curvature_f32_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_critical_density_u`. Throws `CosmoError` when the call fails.
    public static func criticalDensity(_ params: ParamsU, _ z: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_critical_density_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_critical_density_f32_u`. Throws `CosmoError` when the call fails.
    public static func criticalDensity(_ params: ParamsF32U, _ z: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_critical_density_f32_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_dark_energy_density_scale_u`. Throws `CosmoError` when the call fails.
    public static func darkEnergyDensityScale(_ params: ParamsU, _ z: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_dark_energy_density_scale_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_dark_energy_density_scale_f32_u`. Throws `CosmoError` when the call fails.
    public static func darkEnergyDensityScale(_ params: ParamsF32U, _ z: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_dark_energy_density_scale_f32_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_dark_energy_w_u`. Throws `CosmoError` when the call fails.
    public static func darkEnergyW(_ params: ParamsU, _ z: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_dark_energy_w_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_dark_energy_w_f32_u`. Throws `CosmoError` when the call fails.
    public static func darkEnergyW(_ params: ParamsF32U, _ z: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_dark_energy_w_f32_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_growth_factor_u`. Throws `CosmoError` when the call fails.
    public static func growthFactor(_ params: ParamsU, _ z: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_growth_factor_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_growth_factor_f32_u`. Throws `CosmoError` when the call fails.
    public static func growthFactor(_ params: ParamsF32U, _ z: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_growth_factor_f32_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_growth_rate_u`. Throws `CosmoError` when the call fails.
    public static func growthRate(_ params: ParamsU, _ z: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_growth_rate_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_growth_rate_f32_u`. Throws `CosmoError` when the call fails.
    public static func growthRate(_ params: ParamsF32U, _ z: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_growth_rate_f32_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_comoving_distance_u`. Throws `CosmoError` when the call fails.
    public static func comovingDistance(_ params: ParamsU, _ z: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_distance_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_comoving_distance_f32_u`. Throws `CosmoError` when the call fails.
    public static func comovingDistance(_ params: ParamsF32U, _ z: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_distance_f32_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_luminosity_distance_u`. Throws `CosmoError` when the call fails.
    public static func luminosityDistance(_ params: ParamsU, _ z: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_luminosity_distance_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_luminosity_distance_f32_u`. Throws `CosmoError` when the call fails.
    public static func luminosityDistance(_ params: ParamsF32U, _ z: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_luminosity_distance_f32_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_angular_diameter_distance_u`. Throws `CosmoError` when the call fails.
    public static func angularDiameterDistance(_ params: ParamsU, _ z: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_angular_diameter_distance_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_angular_diameter_distance_f32_u`. Throws `CosmoError` when the call fails.
    public static func angularDiameterDistance(_ params: ParamsF32U, _ z: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_angular_diameter_distance_f32_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_e_function_u`. Throws `CosmoError` when the call fails.
    public static func eFunction(_ params: ParamsU, _ z: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_e_function_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_e_function_f32_u`. Throws `CosmoError` when the call fails.
    public static func eFunction(_ params: ParamsF32U, _ z: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_e_function_f32_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_inv_e_function_u`. Throws `CosmoError` when the call fails.
    public static func invEFunction(_ params: ParamsU, _ z: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_inv_e_function_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_inv_e_function_f32_u`. Throws `CosmoError` when the call fails.
    public static func invEFunction(_ params: ParamsF32U, _ z: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_inv_e_function_f32_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_hubble_parameter_u`. Throws `CosmoError` when the call fails.
    public static func hubbleParameter(_ params: ParamsU, _ z: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_hubble_parameter_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_hubble_parameter_f32_u`. Throws `CosmoError` when the call fails.
    public static func hubbleParameter(_ params: ParamsF32U, _ z: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_hubble_parameter_f32_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_distance_modulus_u`. Throws `CosmoError` when the call fails.
    public static func distanceModulus(_ params: ParamsU, _ z: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_distance_modulus_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_distance_modulus_f32_u`. Throws `CosmoError` when the call fails.
    public static func distanceModulus(_ params: ParamsF32U, _ z: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_distance_modulus_f32_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_proper_kpc_per_arcmin_u`. Throws `CosmoError` when the call fails.
    public static func properKpcPerArcmin(_ params: ParamsU, _ z: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_proper_kpc_per_arcmin_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_proper_kpc_per_arcmin_f32_u`. Throws `CosmoError` when the call fails.
    public static func properKpcPerArcmin(_ params: ParamsF32U, _ z: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_proper_kpc_per_arcmin_f32_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_comoving_kpc_per_arcmin_u`. Throws `CosmoError` when the call fails.
    public static func comovingKpcPerArcmin(_ params: ParamsU, _ z: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_kpc_per_arcmin_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_comoving_kpc_per_arcmin_f32_u`. Throws `CosmoError` when the call fails.
    public static func comovingKpcPerArcmin(_ params: ParamsF32U, _ z: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_kpc_per_arcmin_f32_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_lookback_time_u`. Throws `CosmoError` when the call fails.
    public static func lookbackTime(_ params: ParamsU, _ z: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_lookback_time_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_lookback_time_f32_u`. Throws `CosmoError` when the call fails.
    public static func lookbackTime(_ params: ParamsF32U, _ z: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_lookback_time_f32_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_age_u`. Throws `CosmoError` when the call fails.
    public static func age(_ params: ParamsU, _ z: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_age_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_age_f32_u`. Throws `CosmoError` when the call fails.
    public static func age(_ params: ParamsF32U, _ z: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_age_f32_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_transverse_comoving_distance_u`. Throws `CosmoError` when the call fails.
    public static func transverseComovingDistance(_ params: ParamsU, _ z: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_transverse_comoving_distance_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_transverse_comoving_distance_f32_u`. Throws `CosmoError` when the call fails.
    public static func transverseComovingDistance(_ params: ParamsF32U, _ z: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_transverse_comoving_distance_f32_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_particle_horizon_u`. Throws `CosmoError` when the call fails.
    public static func particleHorizon(_ params: ParamsU, _ z: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_particle_horizon_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_particle_horizon_f32_u`. Throws `CosmoError` when the call fails.
    public static func particleHorizon(_ params: ParamsF32U, _ z: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_particle_horizon_f32_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_comoving_volume_u`. Throws `CosmoError` when the call fails.
    public static func comovingVolume(_ params: ParamsU, _ z: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_volume_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_comoving_volume_f32_u`. Throws `CosmoError` when the call fails.
    public static func comovingVolume(_ params: ParamsF32U, _ z: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_volume_f32_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_differential_comoving_volume_u`. Throws `CosmoError` when the call fails.
    public static func differentialComovingVolume(_ params: ParamsU, _ z: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_differential_comoving_volume_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_differential_comoving_volume_f32_u`. Throws `CosmoError` when the call fails.
    public static func differentialComovingVolume(_ params: ParamsF32U, _ z: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_differential_comoving_volume_f32_u(&cParams, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_redshift_at_comoving_distance_u`. Throws `CosmoError` when the call fails.
    public static func redshiftAtComovingDistance(_ params: ParamsU, _ value: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_comoving_distance_u(&cParams, value.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_redshift_at_comoving_distance_f32_u`. Throws `CosmoError` when the call fails.
    public static func redshiftAtComovingDistance(_ params: ParamsF32U, _ value: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_comoving_distance_f32_u(&cParams, value.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_redshift_at_luminosity_distance_u`. Throws `CosmoError` when the call fails.
    public static func redshiftAtLuminosityDistance(_ params: ParamsU, _ value: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_luminosity_distance_u(&cParams, value.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_redshift_at_luminosity_distance_f32_u`. Throws `CosmoError` when the call fails.
    public static func redshiftAtLuminosityDistance(_ params: ParamsF32U, _ value: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_luminosity_distance_f32_u(&cParams, value.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_redshift_at_distance_modulus_u`. Throws `CosmoError` when the call fails.
    public static func redshiftAtDistanceModulus(_ params: ParamsU, _ value: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_distance_modulus_u(&cParams, value.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_redshift_at_distance_modulus_f32_u`. Throws `CosmoError` when the call fails.
    public static func redshiftAtDistanceModulus(_ params: ParamsF32U, _ value: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_distance_modulus_f32_u(&cParams, value.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_redshift_at_lookback_time_u`. Throws `CosmoError` when the call fails.
    public static func redshiftAtLookbackTime(_ params: ParamsU, _ value: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_lookback_time_u(&cParams, value.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_redshift_at_lookback_time_f32_u`. Throws `CosmoError` when the call fails.
    public static func redshiftAtLookbackTime(_ params: ParamsF32U, _ value: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_lookback_time_f32_u(&cParams, value.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_redshift_at_age_u`. Throws `CosmoError` when the call fails.
    public static func redshiftAtAge(_ params: ParamsU, _ value: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_age_u(&cParams, value.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_redshift_at_age_f32_u`. Throws `CosmoError` when the call fails.
    public static func redshiftAtAge(_ params: ParamsF32U, _ value: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_age_f32_u(&cParams, value.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_comoving_distance_between_u`. Throws `CosmoError` when the call fails.
    public static func comovingDistanceBetween(_ params: ParamsU, _ z1: Measured, _ z2: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_distance_between_u(&cParams, z1.c, z2.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_comoving_distance_between_f32_u`. Throws `CosmoError` when the call fails.
    public static func comovingDistanceBetween(_ params: ParamsF32U, _ z1: MeasuredF32, _ z2: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_distance_between_f32_u(&cParams, z1.c, z2.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_angular_diameter_distance_between_u`. Throws `CosmoError` when the call fails.
    public static func angularDiameterDistanceBetween(_ params: ParamsU, _ z1: Measured, _ z2: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_angular_diameter_distance_between_u(&cParams, z1.c, z2.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_angular_diameter_distance_between_f32_u`. Throws `CosmoError` when the call fails.
    public static func angularDiameterDistanceBetween(_ params: ParamsF32U, _ z1: MeasuredF32, _ z2: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_angular_diameter_distance_between_f32_u(&cParams, z1.c, z2.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_comoving_volume_between_u`. Throws `CosmoError` when the call fails.
    public static func comovingVolumeBetween(_ params: ParamsU, _ z1: Measured, _ z2: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_volume_between_u(&cParams, z1.c, z2.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_comoving_volume_between_f32_u`. Throws `CosmoError` when the call fails.
    public static func comovingVolumeBetween(_ params: ParamsF32U, _ z1: MeasuredF32, _ z2: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_volume_between_f32_u(&cParams, z1.c, z2.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_sound_horizon_u`. Throws `CosmoError` when the call fails.
    public static func soundHorizon(_ params: ParamsU, _ ob0: Measured, _ z: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_sound_horizon_u(&cParams, ob0.c, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_sound_horizon_f32_u`. Throws `CosmoError` when the call fails.
    public static func soundHorizon(_ params: ParamsF32U, _ ob0: MeasuredF32, _ z: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_sound_horizon_f32_u(&cParams, ob0.c, z.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_power_spectrum_eh98_u`. Throws `CosmoError` when the call fails.
    public static func powerSpectrumEh98(_ params: ParamsU, _ k: Measured, _ z: Measured, _ nS: Measured, _ amplitude: Measured, _ omegaB: Measured, _ tCmb: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_power_spectrum_eh98_u(&cParams, k.c, z.c, nS.c, amplitude.c, omegaB.c, tCmb.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_power_spectrum_eh98_f32_u`. Throws `CosmoError` when the call fails.
    public static func powerSpectrumEh98(_ params: ParamsF32U, _ k: MeasuredF32, _ z: MeasuredF32, _ nS: MeasuredF32, _ amplitude: MeasuredF32, _ omegaB: MeasuredF32, _ tCmb: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_power_spectrum_eh98_f32_u(&cParams, k.c, z.c, nS.c, amplitude.c, omegaB.c, tCmb.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_sigma8_from_amplitude_u`. Throws `CosmoError` when the call fails.
    public static func sigma8FromAmplitude(_ params: ParamsU, _ nS: Measured, _ amplitude: Measured, _ omegaB: Measured, _ tCmb: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_sigma8_from_amplitude_u(&cParams, nS.c, amplitude.c, omegaB.c, tCmb.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_sigma8_from_amplitude_f32_u`. Throws `CosmoError` when the call fails.
    public static func sigma8FromAmplitude(_ params: ParamsF32U, _ nS: MeasuredF32, _ amplitude: MeasuredF32, _ omegaB: MeasuredF32, _ tCmb: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_sigma8_from_amplitude_f32_u(&cParams, nS.c, amplitude.c, omegaB.c, tCmb.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_amplitude_from_sigma8_u`. Throws `CosmoError` when the call fails.
    public static func amplitudeFromSigma8(_ params: ParamsU, _ nS: Measured, _ sigma8: Measured, _ omegaB: Measured, _ tCmb: Measured) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_amplitude_from_sigma8_u(&cParams, nS.c, sigma8.c, omegaB.c, tCmb.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_amplitude_from_sigma8_f32_u`. Throws `CosmoError` when the call fails.
    public static func amplitudeFromSigma8(_ params: ParamsF32U, _ nS: MeasuredF32, _ sigma8: MeasuredF32, _ omegaB: MeasuredF32, _ tCmb: MeasuredF32) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_amplitude_from_sigma8_f32_u(&cParams, nS.c, sigma8.c, omegaB.c, tCmb.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_transfer_eh98_u`. Throws `CosmoError` when the call fails.
    public static func transferEh98(_ k: Measured, _ omegaM: Measured, _ omegaB: Measured, _ h: Measured, _ tCmb: Measured) throws -> Uncertain {
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_transfer_eh98_u(k.c, omegaM.c, omegaB.c, h.c, tCmb.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_transfer_eh98_f32_u`. Throws `CosmoError` when the call fails.
    public static func transferEh98(_ k: MeasuredF32, _ omegaM: MeasuredF32, _ omegaB: MeasuredF32, _ h: MeasuredF32, _ tCmb: MeasuredF32) throws -> UncertainF32 {
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_transfer_eh98_f32_u(k.c, omegaM.c, omegaB.c, h.c, tCmb.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_transfer_eh98_nowiggle_u`. Throws `CosmoError` when the call fails.
    public static func transferEh98Nowiggle(_ k: Measured, _ omegaM: Measured, _ omegaB: Measured, _ h: Measured, _ tCmb: Measured) throws -> Uncertain {
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_transfer_eh98_nowiggle_u(k.c, omegaM.c, omegaB.c, h.c, tCmb.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_transfer_eh98_nowiggle_f32_u`. Throws `CosmoError` when the call fails.
    public static func transferEh98Nowiggle(_ k: MeasuredF32, _ omegaM: MeasuredF32, _ omegaB: MeasuredF32, _ h: MeasuredF32, _ tCmb: MeasuredF32) throws -> UncertainF32 {
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_transfer_eh98_nowiggle_f32_u(k.c, omegaM.c, omegaB.c, h.c, tCmb.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_recombination_redshift_hs96_u`. Throws `CosmoError` when the call fails.
    public static func recombinationRedshiftHs96(_ baryonH2: Measured, _ matterH2: Measured) throws -> Uncertain {
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_recombination_redshift_hs96_u(baryonH2.c, matterH2.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_recombination_redshift_hs96_f32_u`. Throws `CosmoError` when the call fails.
    public static func recombinationRedshiftHs96(_ baryonH2: MeasuredF32, _ matterH2: MeasuredF32) throws -> UncertainF32 {
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_recombination_redshift_hs96_f32_u(baryonH2.c, matterH2.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_drag_redshift_eh98_u`. Throws `CosmoError` when the call fails.
    public static func dragRedshiftEh98(_ baryonH2: Measured, _ matterH2: Measured) throws -> Uncertain {
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_drag_redshift_eh98_u(baryonH2.c, matterH2.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_drag_redshift_eh98_f32_u`. Throws `CosmoError` when the call fails.
    public static func dragRedshiftEh98(_ baryonH2: MeasuredF32, _ matterH2: MeasuredF32) throws -> UncertainF32 {
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_drag_redshift_eh98_f32_u(baryonH2.c, matterH2.c, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_hubble_time_u`. Throws `CosmoError` when the call fails.
    public static func hubbleTime(_ params: ParamsU) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_hubble_time_u(&cParams, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_hubble_time_f32_u`. Throws `CosmoError` when the call fails.
    public static func hubbleTime(_ params: ParamsF32U) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_hubble_time_f32_u(&cParams, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }

    /// Calls `rm_cosmo_hubble_distance_u`. Throws `CosmoError` when the call fails.
    public static func hubbleDistance(_ params: ParamsU) throws -> Uncertain {
        var cParams = params.c
        var cOut = rm_measured_out()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_hubble_distance_u(&cParams, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Uncertain(cOut)
    }

    /// Calls `rm_cosmo_hubble_distance_f32_u`. Throws `CosmoError` when the call fails.
    public static func hubbleDistance(_ params: ParamsF32U) throws -> UncertainF32 {
        var cParams = params.c
        var cOut = rm_measured_out_f32()
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_hubble_distance_f32_u(&cParams, &cOut, &cDetail)
        try checkStatus(cStatus, cDetail)
        return UncertainF32(cOut)
    }
}
