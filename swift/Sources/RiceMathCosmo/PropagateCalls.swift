// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.
// Calls with arrays of values, deviations and a correlation matrix.
import CRiceMathCosmo

extension Cosmo {
    /// Calls `rm_cosmo_omega_matter_propagate`. Throws `CosmoError` when the call fails.
    public static func omegaMatterPropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_matter_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_omega_matter_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func omegaMatterPropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_matter_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_omega_dark_energy_propagate`. Throws `CosmoError` when the call fails.
    public static func omegaDarkEnergyPropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_dark_energy_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_omega_dark_energy_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func omegaDarkEnergyPropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_dark_energy_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_omega_photon_propagate`. Throws `CosmoError` when the call fails.
    public static func omegaPhotonPropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_photon_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_omega_photon_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func omegaPhotonPropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_photon_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_omega_neutrino_propagate`. Throws `CosmoError` when the call fails.
    public static func omegaNeutrinoPropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_neutrino_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_omega_neutrino_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func omegaNeutrinoPropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_neutrino_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_omega_curvature_propagate`. Throws `CosmoError` when the call fails.
    public static func omegaCurvaturePropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_curvature_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_omega_curvature_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func omegaCurvaturePropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_omega_curvature_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_critical_density_propagate`. Throws `CosmoError` when the call fails.
    public static func criticalDensityPropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_critical_density_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_critical_density_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func criticalDensityPropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_critical_density_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_dark_energy_density_scale_propagate`. Throws `CosmoError` when the call fails.
    public static func darkEnergyDensityScalePropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_dark_energy_density_scale_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_dark_energy_density_scale_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func darkEnergyDensityScalePropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_dark_energy_density_scale_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_dark_energy_w_propagate`. Throws `CosmoError` when the call fails.
    public static func darkEnergyWPropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_dark_energy_w_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_dark_energy_w_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func darkEnergyWPropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_dark_energy_w_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_growth_factor_propagate`. Throws `CosmoError` when the call fails.
    public static func growthFactorPropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_growth_factor_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_growth_factor_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func growthFactorPropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_growth_factor_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_growth_rate_propagate`. Throws `CosmoError` when the call fails.
    public static func growthRatePropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_growth_rate_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_growth_rate_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func growthRatePropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_growth_rate_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_comoving_distance_propagate`. Throws `CosmoError` when the call fails.
    public static func comovingDistancePropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_distance_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_comoving_distance_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func comovingDistancePropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_distance_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_luminosity_distance_propagate`. Throws `CosmoError` when the call fails.
    public static func luminosityDistancePropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_luminosity_distance_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_luminosity_distance_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func luminosityDistancePropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_luminosity_distance_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_angular_diameter_distance_propagate`. Throws `CosmoError` when the call fails.
    public static func angularDiameterDistancePropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_angular_diameter_distance_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_angular_diameter_distance_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func angularDiameterDistancePropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_angular_diameter_distance_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_e_function_propagate`. Throws `CosmoError` when the call fails.
    public static func eFunctionPropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_e_function_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_e_function_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func eFunctionPropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_e_function_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_inv_e_function_propagate`. Throws `CosmoError` when the call fails.
    public static func invEFunctionPropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_inv_e_function_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_inv_e_function_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func invEFunctionPropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_inv_e_function_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_hubble_parameter_propagate`. Throws `CosmoError` when the call fails.
    public static func hubbleParameterPropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_hubble_parameter_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_hubble_parameter_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func hubbleParameterPropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_hubble_parameter_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_distance_modulus_propagate`. Throws `CosmoError` when the call fails.
    public static func distanceModulusPropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_distance_modulus_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_distance_modulus_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func distanceModulusPropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_distance_modulus_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_proper_kpc_per_arcmin_propagate`. Throws `CosmoError` when the call fails.
    public static func properKpcPerArcminPropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_proper_kpc_per_arcmin_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_proper_kpc_per_arcmin_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func properKpcPerArcminPropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_proper_kpc_per_arcmin_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_comoving_kpc_per_arcmin_propagate`. Throws `CosmoError` when the call fails.
    public static func comovingKpcPerArcminPropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_kpc_per_arcmin_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_comoving_kpc_per_arcmin_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func comovingKpcPerArcminPropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_kpc_per_arcmin_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_lookback_time_propagate`. Throws `CosmoError` when the call fails.
    public static func lookbackTimePropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_lookback_time_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_lookback_time_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func lookbackTimePropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_lookback_time_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_age_propagate`. Throws `CosmoError` when the call fails.
    public static func agePropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_age_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_age_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func agePropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_age_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_transverse_comoving_distance_propagate`. Throws `CosmoError` when the call fails.
    public static func transverseComovingDistancePropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_transverse_comoving_distance_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_transverse_comoving_distance_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func transverseComovingDistancePropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_transverse_comoving_distance_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_particle_horizon_propagate`. Throws `CosmoError` when the call fails.
    public static func particleHorizonPropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_particle_horizon_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_particle_horizon_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func particleHorizonPropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_particle_horizon_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_comoving_volume_propagate`. Throws `CosmoError` when the call fails.
    public static func comovingVolumePropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_volume_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_comoving_volume_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func comovingVolumePropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_volume_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_differential_comoving_volume_propagate`. Throws `CosmoError` when the call fails.
    public static func differentialComovingVolumePropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_differential_comoving_volume_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_differential_comoving_volume_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func differentialComovingVolumePropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_differential_comoving_volume_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_redshift_at_comoving_distance_propagate`. Throws `CosmoError` when the call fails.
    public static func redshiftAtComovingDistancePropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_comoving_distance_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_redshift_at_comoving_distance_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func redshiftAtComovingDistancePropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_comoving_distance_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_redshift_at_luminosity_distance_propagate`. Throws `CosmoError` when the call fails.
    public static func redshiftAtLuminosityDistancePropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_luminosity_distance_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_redshift_at_luminosity_distance_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func redshiftAtLuminosityDistancePropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_luminosity_distance_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_redshift_at_distance_modulus_propagate`. Throws `CosmoError` when the call fails.
    public static func redshiftAtDistanceModulusPropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_distance_modulus_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_redshift_at_distance_modulus_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func redshiftAtDistanceModulusPropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_distance_modulus_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_redshift_at_lookback_time_propagate`. Throws `CosmoError` when the call fails.
    public static func redshiftAtLookbackTimePropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_lookback_time_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_redshift_at_lookback_time_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func redshiftAtLookbackTimePropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_lookback_time_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_redshift_at_age_propagate`. Throws `CosmoError` when the call fails.
    public static func redshiftAtAgePropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_age_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_redshift_at_age_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func redshiftAtAgePropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(8, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 8)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_redshift_at_age_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_comoving_distance_between_propagate`. Throws `CosmoError` when the call fails.
    public static func comovingDistanceBetweenPropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(9, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 9)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_distance_between_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_comoving_distance_between_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func comovingDistanceBetweenPropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(9, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 9)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_distance_between_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_angular_diameter_distance_between_propagate`. Throws `CosmoError` when the call fails.
    public static func angularDiameterDistanceBetweenPropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(9, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 9)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_angular_diameter_distance_between_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_angular_diameter_distance_between_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func angularDiameterDistanceBetweenPropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(9, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 9)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_angular_diameter_distance_between_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_comoving_volume_between_propagate`. Throws `CosmoError` when the call fails.
    public static func comovingVolumeBetweenPropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(9, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 9)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_volume_between_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_comoving_volume_between_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func comovingVolumeBetweenPropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(9, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 9)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_comoving_volume_between_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_sound_horizon_propagate`. Throws `CosmoError` when the call fails.
    public static func soundHorizonPropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(9, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 9)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_sound_horizon_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_sound_horizon_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func soundHorizonPropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(9, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 9)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_sound_horizon_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_power_spectrum_eh98_propagate`. Throws `CosmoError` when the call fails.
    public static func powerSpectrumEh98Propagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(13, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 13)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_power_spectrum_eh98_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_power_spectrum_eh98_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func powerSpectrumEh98Propagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(13, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 13)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_power_spectrum_eh98_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_sigma8_from_amplitude_propagate`. Throws `CosmoError` when the call fails.
    public static func sigma8FromAmplitudePropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(11, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 11)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_sigma8_from_amplitude_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_sigma8_from_amplitude_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func sigma8FromAmplitudePropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(11, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 11)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_sigma8_from_amplitude_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_amplitude_from_sigma8_propagate`. Throws `CosmoError` when the call fails.
    public static func amplitudeFromSigma8Propagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(11, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 11)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_amplitude_from_sigma8_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_amplitude_from_sigma8_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func amplitudeFromSigma8Propagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(11, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 11)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_amplitude_from_sigma8_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_transfer_eh98_propagate`. Throws `CosmoError` when the call fails.
    public static func transferEh98Propagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(5, values.count, stdDevs.count, correlation?.count)
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 5)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_transfer_eh98_propagate(values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_transfer_eh98_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func transferEh98Propagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(5, values.count, stdDevs.count, correlation?.count)
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 5)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_transfer_eh98_propagate_f32(values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_transfer_eh98_nowiggle_propagate`. Throws `CosmoError` when the call fails.
    public static func transferEh98NowigglePropagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(5, values.count, stdDevs.count, correlation?.count)
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 5)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_transfer_eh98_nowiggle_propagate(values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_transfer_eh98_nowiggle_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func transferEh98NowigglePropagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(5, values.count, stdDevs.count, correlation?.count)
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 5)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_transfer_eh98_nowiggle_propagate_f32(values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_recombination_redshift_hs96_propagate`. Throws `CosmoError` when the call fails.
    public static func recombinationRedshiftHs96Propagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(2, values.count, stdDevs.count, correlation?.count)
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 2)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_recombination_redshift_hs96_propagate(values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_recombination_redshift_hs96_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func recombinationRedshiftHs96Propagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(2, values.count, stdDevs.count, correlation?.count)
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 2)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_recombination_redshift_hs96_propagate_f32(values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_drag_redshift_eh98_propagate`. Throws `CosmoError` when the call fails.
    public static func dragRedshiftEh98Propagate(values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(2, values.count, stdDevs.count, correlation?.count)
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 2)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_drag_redshift_eh98_propagate(values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_drag_redshift_eh98_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func dragRedshiftEh98Propagate(values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(2, values.count, stdDevs.count, correlation?.count)
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 2)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_drag_redshift_eh98_propagate_f32(values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_hubble_time_propagate`. Throws `CosmoError` when the call fails.
    public static func hubbleTimePropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(7, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 7)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_hubble_time_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_hubble_time_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func hubbleTimePropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(7, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 7)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_hubble_time_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_hubble_distance_propagate`. Throws `CosmoError` when the call fails.
    public static func hubbleDistancePropagate(_ params: Params, values: [Double], stdDevs: [Double], correlation: [Double]? = nil) throws -> Propagated {
        try checkPropagateInputs(7, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Double = 0
        var cStdDev: Double = 0
        var cNote: Int32 = 0
        var cGrad = [Double](repeating: 0, count: 7)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_hubble_distance_propagate(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return Propagated(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }

    /// Calls `rm_cosmo_hubble_distance_propagate_f32`. Throws `CosmoError` when the call fails.
    public static func hubbleDistancePropagate(_ params: ParamsF32, values: [Float], stdDevs: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
        try checkPropagateInputs(7, values.count, stdDevs.count, correlation?.count)
        var cParams = params.c
        var cValue: Float = 0
        var cStdDev: Float = 0
        var cNote: Int32 = 0
        var cGrad = [Float](repeating: 0, count: 7)
        var cDetail = rm_cosmo_error_detail()
        let cStatus = rm_cosmo_hubble_distance_propagate_f32(&cParams, values, stdDevs, correlation, &cValue, &cStdDev, &cNote, &cGrad, &cDetail)
        try checkStatus(cStatus, cDetail)
        return PropagatedF32(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),
            gradient: cGrad)
    }
}
