<?php
// DO NOT EDIT. Made by tools/gen_php.py from the C headers.

declare(strict_types=1);

namespace RiceMath\Cosmo;

/** The calls with measured inputs and the propagation calls. */
final class Uncertain
{
    /**
     * Call rm_cosmo_omega_matter_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function omegaMatterPropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_omega_matter_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_omega_matter_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function omegaMatterPropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_omega_matter_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_omega_dark_energy_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function omegaDarkEnergyPropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_omega_dark_energy_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_omega_dark_energy_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function omegaDarkEnergyPropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_omega_dark_energy_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_omega_photon_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function omegaPhotonPropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_omega_photon_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_omega_photon_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function omegaPhotonPropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_omega_photon_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_omega_neutrino_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function omegaNeutrinoPropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_omega_neutrino_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_omega_neutrino_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function omegaNeutrinoPropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_omega_neutrino_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_omega_curvature_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function omegaCurvaturePropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_omega_curvature_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_omega_curvature_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function omegaCurvaturePropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_omega_curvature_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_critical_density_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function criticalDensityPropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_critical_density_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_critical_density_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function criticalDensityPropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_critical_density_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_dark_energy_density_scale_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function darkEnergyDensityScalePropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_dark_energy_density_scale_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_dark_energy_density_scale_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function darkEnergyDensityScalePropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_dark_energy_density_scale_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_dark_energy_w_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function darkEnergyWPropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_dark_energy_w_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_dark_energy_w_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function darkEnergyWPropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_dark_energy_w_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_growth_factor_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function growthFactorPropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_growth_factor_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_growth_factor_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function growthFactorPropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_growth_factor_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_growth_rate_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function growthRatePropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_growth_rate_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_growth_rate_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function growthRatePropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_growth_rate_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_comoving_distance_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function comovingDistancePropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_comoving_distance_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_comoving_distance_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function comovingDistancePropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_comoving_distance_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_luminosity_distance_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function luminosityDistancePropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_luminosity_distance_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_luminosity_distance_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function luminosityDistancePropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_luminosity_distance_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_angular_diameter_distance_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function angularDiameterDistancePropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_angular_diameter_distance_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_angular_diameter_distance_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function angularDiameterDistancePropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_angular_diameter_distance_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_e_function_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function eFunctionPropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_e_function_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_e_function_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function eFunctionPropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_e_function_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_inv_e_function_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function invEFunctionPropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_inv_e_function_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_inv_e_function_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function invEFunctionPropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_inv_e_function_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_hubble_parameter_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function hubbleParameterPropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_hubble_parameter_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_hubble_parameter_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function hubbleParameterPropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_hubble_parameter_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_distance_modulus_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function distanceModulusPropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_distance_modulus_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_distance_modulus_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function distanceModulusPropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_distance_modulus_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_proper_kpc_per_arcmin_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function properKpcPerArcminPropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_proper_kpc_per_arcmin_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_proper_kpc_per_arcmin_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function properKpcPerArcminPropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_proper_kpc_per_arcmin_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_comoving_kpc_per_arcmin_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function comovingKpcPerArcminPropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_comoving_kpc_per_arcmin_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_comoving_kpc_per_arcmin_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function comovingKpcPerArcminPropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_comoving_kpc_per_arcmin_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_lookback_time_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function lookbackTimePropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_lookback_time_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_lookback_time_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function lookbackTimePropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_lookback_time_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_age_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function agePropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate('rm_cosmo_age_propagate', 'double', $params, $value, $stdDev, $corr);
    }

    /**
     * Call rm_cosmo_age_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function agePropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate('rm_cosmo_age_propagate_f32', 'float', $params, $value, $stdDev, $corr);
    }

    /**
     * Call rm_cosmo_transverse_comoving_distance_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function transverseComovingDistancePropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_transverse_comoving_distance_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_transverse_comoving_distance_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function transverseComovingDistancePropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_transverse_comoving_distance_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_particle_horizon_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function particleHorizonPropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_particle_horizon_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_particle_horizon_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function particleHorizonPropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_particle_horizon_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_comoving_volume_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function comovingVolumePropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_comoving_volume_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_comoving_volume_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function comovingVolumePropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_comoving_volume_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_differential_comoving_volume_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function differentialComovingVolumePropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_differential_comoving_volume_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_differential_comoving_volume_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function differentialComovingVolumePropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_differential_comoving_volume_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_redshift_at_comoving_distance_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function redshiftAtComovingDistancePropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_redshift_at_comoving_distance_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_redshift_at_comoving_distance_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function redshiftAtComovingDistancePropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_redshift_at_comoving_distance_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_redshift_at_luminosity_distance_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function redshiftAtLuminosityDistancePropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_redshift_at_luminosity_distance_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_redshift_at_luminosity_distance_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function redshiftAtLuminosityDistancePropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_redshift_at_luminosity_distance_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_redshift_at_distance_modulus_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function redshiftAtDistanceModulusPropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_redshift_at_distance_modulus_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_redshift_at_distance_modulus_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function redshiftAtDistanceModulusPropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_redshift_at_distance_modulus_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_redshift_at_lookback_time_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function redshiftAtLookbackTimePropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_redshift_at_lookback_time_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_redshift_at_lookback_time_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function redshiftAtLookbackTimePropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_redshift_at_lookback_time_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_redshift_at_age_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function redshiftAtAgePropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_redshift_at_age_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_redshift_at_age_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function redshiftAtAgePropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_redshift_at_age_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_comoving_distance_between_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function comovingDistanceBetweenPropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_comoving_distance_between_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_comoving_distance_between_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function comovingDistanceBetweenPropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_comoving_distance_between_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_angular_diameter_distance_between_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function angularDiameterDistanceBetweenPropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_angular_diameter_distance_between_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_angular_diameter_distance_between_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function angularDiameterDistanceBetweenPropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_angular_diameter_distance_between_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_comoving_volume_between_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function comovingVolumeBetweenPropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_comoving_volume_between_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_comoving_volume_between_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function comovingVolumeBetweenPropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_comoving_volume_between_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_sound_horizon_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function soundHorizonPropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_sound_horizon_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_sound_horizon_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function soundHorizonPropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_sound_horizon_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_power_spectrum_eh98_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function powerSpectrumEh98Propagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_power_spectrum_eh98_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_power_spectrum_eh98_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function powerSpectrumEh98PropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_power_spectrum_eh98_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_sigma8_from_amplitude_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function sigma8FromAmplitudePropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_sigma8_from_amplitude_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_sigma8_from_amplitude_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function sigma8FromAmplitudePropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_sigma8_from_amplitude_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_amplitude_from_sigma8_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function amplitudeFromSigma8Propagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_amplitude_from_sigma8_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_amplitude_from_sigma8_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function amplitudeFromSigma8PropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_amplitude_from_sigma8_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_transfer_eh98_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function transferEh98Propagate(array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_transfer_eh98_propagate',
            'double',
            null,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_transfer_eh98_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function transferEh98PropagateF32(array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_transfer_eh98_propagate_f32',
            'float',
            null,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_transfer_eh98_nowiggle_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function transferEh98NowigglePropagate(array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_transfer_eh98_nowiggle_propagate',
            'double',
            null,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_transfer_eh98_nowiggle_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function transferEh98NowigglePropagateF32(array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_transfer_eh98_nowiggle_propagate_f32',
            'float',
            null,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_recombination_redshift_hs96_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function recombinationRedshiftHs96Propagate(array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_recombination_redshift_hs96_propagate',
            'double',
            null,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_recombination_redshift_hs96_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function recombinationRedshiftHs96PropagateF32(array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_recombination_redshift_hs96_propagate_f32',
            'float',
            null,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_drag_redshift_eh98_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function dragRedshiftEh98Propagate(array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_drag_redshift_eh98_propagate',
            'double',
            null,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_drag_redshift_eh98_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function dragRedshiftEh98PropagateF32(array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_drag_redshift_eh98_propagate_f32',
            'float',
            null,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_hubble_time_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function hubbleTimePropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_hubble_time_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_hubble_time_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function hubbleTimePropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_hubble_time_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_hubble_distance_propagate.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function hubbleDistancePropagate(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_hubble_distance_propagate',
            'double',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /**
     * Call rm_cosmo_hubble_distance_propagate_f32.
     *
     * @param list<float> $value the real inputs in plain order
     * @param list<float> $stdDev one deviation for each input
     * @param list<float>|null $corr row-major n by n correlation, or null
     */
    public static function hubbleDistancePropagateF32(Params $params, array $value, array $stdDev, ?array $corr = null): Propagated
    {
        return Native::propagate(
            'rm_cosmo_hubble_distance_propagate_f32',
            'float',
            $params,
            $value,
            $stdDev,
            $corr,
        );
    }

    /** Call rm_cosmo_omega_matter_u. */
    public static function omegaMatter(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_omega_matter_u', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_omega_matter_f32_u. */
    public static function omegaMatterF32(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_omega_matter_f32_u', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_omega_dark_energy_u. */
    public static function omegaDarkEnergy(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_omega_dark_energy_u', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_omega_dark_energy_f32_u. */
    public static function omegaDarkEnergyF32(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_omega_dark_energy_f32_u', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_omega_photon_u. */
    public static function omegaPhoton(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_omega_photon_u', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_omega_photon_f32_u. */
    public static function omegaPhotonF32(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_omega_photon_f32_u', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_omega_neutrino_u. */
    public static function omegaNeutrino(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_omega_neutrino_u', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_omega_neutrino_f32_u. */
    public static function omegaNeutrinoF32(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_omega_neutrino_f32_u', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_omega_curvature_u. */
    public static function omegaCurvature(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_omega_curvature_u', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_omega_curvature_f32_u. */
    public static function omegaCurvatureF32(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_omega_curvature_f32_u', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_critical_density_u. */
    public static function criticalDensity(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_critical_density_u', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_critical_density_f32_u. */
    public static function criticalDensityF32(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_critical_density_f32_u', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_dark_energy_density_scale_u. */
    public static function darkEnergyDensityScale(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_dark_energy_density_scale_u', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_dark_energy_density_scale_f32_u. */
    public static function darkEnergyDensityScaleF32(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_dark_energy_density_scale_f32_u', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_dark_energy_w_u. */
    public static function darkEnergyW(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_dark_energy_w_u', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_dark_energy_w_f32_u. */
    public static function darkEnergyWF32(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_dark_energy_w_f32_u', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_growth_factor_u. */
    public static function growthFactor(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_growth_factor_u', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_growth_factor_f32_u. */
    public static function growthFactorF32(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_growth_factor_f32_u', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_growth_rate_u. */
    public static function growthRate(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_growth_rate_u', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_growth_rate_f32_u. */
    public static function growthRateF32(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_growth_rate_f32_u', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_comoving_distance_u. */
    public static function comovingDistance(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_comoving_distance_u', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_comoving_distance_f32_u. */
    public static function comovingDistanceF32(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_comoving_distance_f32_u', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_luminosity_distance_u. */
    public static function luminosityDistance(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_luminosity_distance_u', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_luminosity_distance_f32_u. */
    public static function luminosityDistanceF32(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_luminosity_distance_f32_u', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_angular_diameter_distance_u. */
    public static function angularDiameterDistance(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_angular_diameter_distance_u', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_angular_diameter_distance_f32_u. */
    public static function angularDiameterDistanceF32(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_angular_diameter_distance_f32_u', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_e_function_u. */
    public static function eFunction(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_e_function_u', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_e_function_f32_u. */
    public static function eFunctionF32(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_e_function_f32_u', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_inv_e_function_u. */
    public static function invEFunction(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_inv_e_function_u', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_inv_e_function_f32_u. */
    public static function invEFunctionF32(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_inv_e_function_f32_u', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_hubble_parameter_u. */
    public static function hubbleParameter(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_hubble_parameter_u', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_hubble_parameter_f32_u. */
    public static function hubbleParameterF32(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_hubble_parameter_f32_u', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_distance_modulus_u. */
    public static function distanceModulus(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_distance_modulus_u', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_distance_modulus_f32_u. */
    public static function distanceModulusF32(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_distance_modulus_f32_u', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_proper_kpc_per_arcmin_u. */
    public static function properKpcPerArcmin(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_proper_kpc_per_arcmin_u', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_proper_kpc_per_arcmin_f32_u. */
    public static function properKpcPerArcminF32(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_proper_kpc_per_arcmin_f32_u', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_comoving_kpc_per_arcmin_u. */
    public static function comovingKpcPerArcmin(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_comoving_kpc_per_arcmin_u', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_comoving_kpc_per_arcmin_f32_u. */
    public static function comovingKpcPerArcminF32(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_comoving_kpc_per_arcmin_f32_u', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_lookback_time_u. */
    public static function lookbackTime(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_lookback_time_u', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_lookback_time_f32_u. */
    public static function lookbackTimeF32(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_lookback_time_f32_u', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_age_u. */
    public static function age(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_age_u', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_age_f32_u. */
    public static function ageF32(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_age_f32_u', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_transverse_comoving_distance_u. */
    public static function transverseComovingDistance(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_transverse_comoving_distance_u', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_transverse_comoving_distance_f32_u. */
    public static function transverseComovingDistanceF32(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_transverse_comoving_distance_f32_u', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_particle_horizon_u. */
    public static function particleHorizon(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_particle_horizon_u', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_particle_horizon_f32_u. */
    public static function particleHorizonF32(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_particle_horizon_f32_u', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_comoving_volume_u. */
    public static function comovingVolume(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_comoving_volume_u', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_comoving_volume_f32_u. */
    public static function comovingVolumeF32(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_comoving_volume_f32_u', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_differential_comoving_volume_u. */
    public static function differentialComovingVolume(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_differential_comoving_volume_u', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_differential_comoving_volume_f32_u. */
    public static function differentialComovingVolumeF32(ParamsU $params, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_differential_comoving_volume_f32_u', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_redshift_at_comoving_distance_u. */
    public static function redshiftAtComovingDistance(ParamsU $params, Measured $value): MeasuredOut
    {
        return Native::measured('rm_cosmo_redshift_at_comoving_distance_u', 'double', [$params, $value]);
    }

    /** Call rm_cosmo_redshift_at_comoving_distance_f32_u. */
    public static function redshiftAtComovingDistanceF32(ParamsU $params, Measured $value): MeasuredOut
    {
        return Native::measured(
            'rm_cosmo_redshift_at_comoving_distance_f32_u',
            'float',
            [$params, $value],
        );
    }

    /** Call rm_cosmo_redshift_at_luminosity_distance_u. */
    public static function redshiftAtLuminosityDistance(ParamsU $params, Measured $value): MeasuredOut
    {
        return Native::measured('rm_cosmo_redshift_at_luminosity_distance_u', 'double', [$params, $value]);
    }

    /** Call rm_cosmo_redshift_at_luminosity_distance_f32_u. */
    public static function redshiftAtLuminosityDistanceF32(ParamsU $params, Measured $value): MeasuredOut
    {
        return Native::measured(
            'rm_cosmo_redshift_at_luminosity_distance_f32_u',
            'float',
            [$params, $value],
        );
    }

    /** Call rm_cosmo_redshift_at_distance_modulus_u. */
    public static function redshiftAtDistanceModulus(ParamsU $params, Measured $value): MeasuredOut
    {
        return Native::measured('rm_cosmo_redshift_at_distance_modulus_u', 'double', [$params, $value]);
    }

    /** Call rm_cosmo_redshift_at_distance_modulus_f32_u. */
    public static function redshiftAtDistanceModulusF32(ParamsU $params, Measured $value): MeasuredOut
    {
        return Native::measured('rm_cosmo_redshift_at_distance_modulus_f32_u', 'float', [$params, $value]);
    }

    /** Call rm_cosmo_redshift_at_lookback_time_u. */
    public static function redshiftAtLookbackTime(ParamsU $params, Measured $value): MeasuredOut
    {
        return Native::measured('rm_cosmo_redshift_at_lookback_time_u', 'double', [$params, $value]);
    }

    /** Call rm_cosmo_redshift_at_lookback_time_f32_u. */
    public static function redshiftAtLookbackTimeF32(ParamsU $params, Measured $value): MeasuredOut
    {
        return Native::measured('rm_cosmo_redshift_at_lookback_time_f32_u', 'float', [$params, $value]);
    }

    /** Call rm_cosmo_redshift_at_age_u. */
    public static function redshiftAtAge(ParamsU $params, Measured $value): MeasuredOut
    {
        return Native::measured('rm_cosmo_redshift_at_age_u', 'double', [$params, $value]);
    }

    /** Call rm_cosmo_redshift_at_age_f32_u. */
    public static function redshiftAtAgeF32(ParamsU $params, Measured $value): MeasuredOut
    {
        return Native::measured('rm_cosmo_redshift_at_age_f32_u', 'float', [$params, $value]);
    }

    /** Call rm_cosmo_comoving_distance_between_u. */
    public static function comovingDistanceBetween(ParamsU $params, Measured $z1, Measured $z2): MeasuredOut
    {
        return Native::measured('rm_cosmo_comoving_distance_between_u', 'double', [$params, $z1, $z2]);
    }

    /** Call rm_cosmo_comoving_distance_between_f32_u. */
    public static function comovingDistanceBetweenF32(ParamsU $params, Measured $z1, Measured $z2): MeasuredOut
    {
        return Native::measured('rm_cosmo_comoving_distance_between_f32_u', 'float', [$params, $z1, $z2]);
    }

    /** Call rm_cosmo_angular_diameter_distance_between_u. */
    public static function angularDiameterDistanceBetween(ParamsU $params, Measured $z1, Measured $z2): MeasuredOut
    {
        return Native::measured(
            'rm_cosmo_angular_diameter_distance_between_u',
            'double',
            [$params, $z1, $z2],
        );
    }

    /** Call rm_cosmo_angular_diameter_distance_between_f32_u. */
    public static function angularDiameterDistanceBetweenF32(ParamsU $params, Measured $z1, Measured $z2): MeasuredOut
    {
        return Native::measured(
            'rm_cosmo_angular_diameter_distance_between_f32_u',
            'float',
            [$params, $z1, $z2],
        );
    }

    /** Call rm_cosmo_comoving_volume_between_u. */
    public static function comovingVolumeBetween(ParamsU $params, Measured $z1, Measured $z2): MeasuredOut
    {
        return Native::measured('rm_cosmo_comoving_volume_between_u', 'double', [$params, $z1, $z2]);
    }

    /** Call rm_cosmo_comoving_volume_between_f32_u. */
    public static function comovingVolumeBetweenF32(ParamsU $params, Measured $z1, Measured $z2): MeasuredOut
    {
        return Native::measured('rm_cosmo_comoving_volume_between_f32_u', 'float', [$params, $z1, $z2]);
    }

    /** Call rm_cosmo_sound_horizon_u. */
    public static function soundHorizon(ParamsU $params, Measured $ob0, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_sound_horizon_u', 'double', [$params, $ob0, $z]);
    }

    /** Call rm_cosmo_sound_horizon_f32_u. */
    public static function soundHorizonF32(ParamsU $params, Measured $ob0, Measured $z): MeasuredOut
    {
        return Native::measured('rm_cosmo_sound_horizon_f32_u', 'float', [$params, $ob0, $z]);
    }

    /** Call rm_cosmo_power_spectrum_eh98_u. */
    public static function powerSpectrumEh98(ParamsU $params, Measured $k, Measured $z, Measured $nS, Measured $amplitude, Measured $omegaB, Measured $tCmb): MeasuredOut
    {
        return Native::measured(
            'rm_cosmo_power_spectrum_eh98_u',
            'double',
            [$params, $k, $z, $nS, $amplitude, $omegaB, $tCmb],
        );
    }

    /** Call rm_cosmo_power_spectrum_eh98_f32_u. */
    public static function powerSpectrumEh98F32(ParamsU $params, Measured $k, Measured $z, Measured $nS, Measured $amplitude, Measured $omegaB, Measured $tCmb): MeasuredOut
    {
        return Native::measured(
            'rm_cosmo_power_spectrum_eh98_f32_u',
            'float',
            [$params, $k, $z, $nS, $amplitude, $omegaB, $tCmb],
        );
    }

    /** Call rm_cosmo_sigma8_from_amplitude_u. */
    public static function sigma8FromAmplitude(ParamsU $params, Measured $nS, Measured $amplitude, Measured $omegaB, Measured $tCmb): MeasuredOut
    {
        return Native::measured(
            'rm_cosmo_sigma8_from_amplitude_u',
            'double',
            [$params, $nS, $amplitude, $omegaB, $tCmb],
        );
    }

    /** Call rm_cosmo_sigma8_from_amplitude_f32_u. */
    public static function sigma8FromAmplitudeF32(ParamsU $params, Measured $nS, Measured $amplitude, Measured $omegaB, Measured $tCmb): MeasuredOut
    {
        return Native::measured(
            'rm_cosmo_sigma8_from_amplitude_f32_u',
            'float',
            [$params, $nS, $amplitude, $omegaB, $tCmb],
        );
    }

    /** Call rm_cosmo_amplitude_from_sigma8_u. */
    public static function amplitudeFromSigma8(ParamsU $params, Measured $nS, Measured $sigma8, Measured $omegaB, Measured $tCmb): MeasuredOut
    {
        return Native::measured(
            'rm_cosmo_amplitude_from_sigma8_u',
            'double',
            [$params, $nS, $sigma8, $omegaB, $tCmb],
        );
    }

    /** Call rm_cosmo_amplitude_from_sigma8_f32_u. */
    public static function amplitudeFromSigma8F32(ParamsU $params, Measured $nS, Measured $sigma8, Measured $omegaB, Measured $tCmb): MeasuredOut
    {
        return Native::measured(
            'rm_cosmo_amplitude_from_sigma8_f32_u',
            'float',
            [$params, $nS, $sigma8, $omegaB, $tCmb],
        );
    }

    /** Call rm_cosmo_transfer_eh98_u. */
    public static function transferEh98(Measured $k, Measured $omegaM, Measured $omegaB, Measured $h, Measured $tCmb): MeasuredOut
    {
        return Native::measured('rm_cosmo_transfer_eh98_u', 'double', [$k, $omegaM, $omegaB, $h, $tCmb]);
    }

    /** Call rm_cosmo_transfer_eh98_f32_u. */
    public static function transferEh98F32(Measured $k, Measured $omegaM, Measured $omegaB, Measured $h, Measured $tCmb): MeasuredOut
    {
        return Native::measured(
            'rm_cosmo_transfer_eh98_f32_u',
            'float',
            [$k, $omegaM, $omegaB, $h, $tCmb],
        );
    }

    /** Call rm_cosmo_transfer_eh98_nowiggle_u. */
    public static function transferEh98Nowiggle(Measured $k, Measured $omegaM, Measured $omegaB, Measured $h, Measured $tCmb): MeasuredOut
    {
        return Native::measured(
            'rm_cosmo_transfer_eh98_nowiggle_u',
            'double',
            [$k, $omegaM, $omegaB, $h, $tCmb],
        );
    }

    /** Call rm_cosmo_transfer_eh98_nowiggle_f32_u. */
    public static function transferEh98NowiggleF32(Measured $k, Measured $omegaM, Measured $omegaB, Measured $h, Measured $tCmb): MeasuredOut
    {
        return Native::measured(
            'rm_cosmo_transfer_eh98_nowiggle_f32_u',
            'float',
            [$k, $omegaM, $omegaB, $h, $tCmb],
        );
    }

    /** Call rm_cosmo_recombination_redshift_hs96_u. */
    public static function recombinationRedshiftHs96(Measured $baryonH2, Measured $matterH2): MeasuredOut
    {
        return Native::measured(
            'rm_cosmo_recombination_redshift_hs96_u',
            'double',
            [$baryonH2, $matterH2],
        );
    }

    /** Call rm_cosmo_recombination_redshift_hs96_f32_u. */
    public static function recombinationRedshiftHs96F32(Measured $baryonH2, Measured $matterH2): MeasuredOut
    {
        return Native::measured(
            'rm_cosmo_recombination_redshift_hs96_f32_u',
            'float',
            [$baryonH2, $matterH2],
        );
    }

    /** Call rm_cosmo_drag_redshift_eh98_u. */
    public static function dragRedshiftEh98(Measured $baryonH2, Measured $matterH2): MeasuredOut
    {
        return Native::measured('rm_cosmo_drag_redshift_eh98_u', 'double', [$baryonH2, $matterH2]);
    }

    /** Call rm_cosmo_drag_redshift_eh98_f32_u. */
    public static function dragRedshiftEh98F32(Measured $baryonH2, Measured $matterH2): MeasuredOut
    {
        return Native::measured('rm_cosmo_drag_redshift_eh98_f32_u', 'float', [$baryonH2, $matterH2]);
    }

    /** Call rm_cosmo_hubble_time_u. */
    public static function hubbleTime(ParamsU $params): MeasuredOut
    {
        return Native::measured('rm_cosmo_hubble_time_u', 'double', [$params]);
    }

    /** Call rm_cosmo_hubble_time_f32_u. */
    public static function hubbleTimeF32(ParamsU $params): MeasuredOut
    {
        return Native::measured('rm_cosmo_hubble_time_f32_u', 'float', [$params]);
    }

    /** Call rm_cosmo_hubble_distance_u. */
    public static function hubbleDistance(ParamsU $params): MeasuredOut
    {
        return Native::measured('rm_cosmo_hubble_distance_u', 'double', [$params]);
    }

    /** Call rm_cosmo_hubble_distance_f32_u. */
    public static function hubbleDistanceF32(ParamsU $params): MeasuredOut
    {
        return Native::measured('rm_cosmo_hubble_distance_f32_u', 'float', [$params]);
    }
}
