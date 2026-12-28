<?php
// DO NOT EDIT. Made by tools/gen_php.py from the C headers.

declare(strict_types=1);

namespace RiceMath\Cosmo;

/** The plain calls of the C library. */
final class Cosmo
{
    /** Call rm_cosmo_model. */
    public static function model(Params $params): ModelValues
    {
        return Native::model('rm_cosmo_model', 'double', $params);
    }

    /** Call rm_cosmo_model_f32. */
    public static function modelF32(Params $params): ModelValues
    {
        return Native::model('rm_cosmo_model_f32', 'float', $params);
    }

    /** Call rm_cosmo_e_function. */
    public static function eFunction(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_e_function', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_e_function_f32. */
    public static function eFunctionF32(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_e_function_f32', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_inv_e_function. */
    public static function invEFunction(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_inv_e_function', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_inv_e_function_f32. */
    public static function invEFunctionF32(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_inv_e_function_f32', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_hubble_parameter. */
    public static function hubbleParameter(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_hubble_parameter', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_hubble_parameter_f32. */
    public static function hubbleParameterF32(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_hubble_parameter_f32', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_comoving_distance. */
    public static function comovingDistance(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_comoving_distance', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_comoving_distance_f32. */
    public static function comovingDistanceF32(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_comoving_distance_f32', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_luminosity_distance. */
    public static function luminosityDistance(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_luminosity_distance', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_luminosity_distance_f32. */
    public static function luminosityDistanceF32(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_luminosity_distance_f32', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_angular_diameter_distance. */
    public static function angularDiameterDistance(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_angular_diameter_distance', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_angular_diameter_distance_f32. */
    public static function angularDiameterDistanceF32(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_angular_diameter_distance_f32', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_omega_matter. */
    public static function omegaMatter(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_omega_matter', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_omega_matter_f32. */
    public static function omegaMatterF32(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_omega_matter_f32', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_omega_dark_energy. */
    public static function omegaDarkEnergy(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_omega_dark_energy', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_omega_dark_energy_f32. */
    public static function omegaDarkEnergyF32(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_omega_dark_energy_f32', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_omega_photon. */
    public static function omegaPhoton(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_omega_photon', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_omega_photon_f32. */
    public static function omegaPhotonF32(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_omega_photon_f32', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_omega_neutrino. */
    public static function omegaNeutrino(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_omega_neutrino', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_omega_neutrino_f32. */
    public static function omegaNeutrinoF32(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_omega_neutrino_f32', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_omega_curvature. */
    public static function omegaCurvature(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_omega_curvature', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_omega_curvature_f32. */
    public static function omegaCurvatureF32(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_omega_curvature_f32', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_dark_energy_density_scale. */
    public static function darkEnergyDensityScale(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_dark_energy_density_scale', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_dark_energy_density_scale_f32. */
    public static function darkEnergyDensityScaleF32(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_dark_energy_density_scale_f32', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_dark_energy_w. */
    public static function darkEnergyW(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_dark_energy_w', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_dark_energy_w_f32. */
    public static function darkEnergyWF32(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_dark_energy_w_f32', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_critical_density. */
    public static function criticalDensity(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_critical_density', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_critical_density_f32. */
    public static function criticalDensityF32(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_critical_density_f32', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_lookback_time. */
    public static function lookbackTime(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_lookback_time', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_lookback_time_f32. */
    public static function lookbackTimeF32(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_lookback_time_f32', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_age. */
    public static function age(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_age', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_age_f32. */
    public static function ageF32(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_age_f32', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_transverse_comoving_distance. */
    public static function transverseComovingDistance(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_transverse_comoving_distance', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_transverse_comoving_distance_f32. */
    public static function transverseComovingDistanceF32(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_transverse_comoving_distance_f32', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_comoving_volume. */
    public static function comovingVolume(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_comoving_volume', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_comoving_volume_f32. */
    public static function comovingVolumeF32(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_comoving_volume_f32', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_differential_comoving_volume. */
    public static function differentialComovingVolume(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_differential_comoving_volume', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_differential_comoving_volume_f32. */
    public static function differentialComovingVolumeF32(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_differential_comoving_volume_f32', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_distance_modulus. */
    public static function distanceModulus(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_distance_modulus', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_distance_modulus_f32. */
    public static function distanceModulusF32(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_distance_modulus_f32', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_proper_kpc_per_arcmin. */
    public static function properKpcPerArcmin(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_proper_kpc_per_arcmin', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_proper_kpc_per_arcmin_f32. */
    public static function properKpcPerArcminF32(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_proper_kpc_per_arcmin_f32', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_comoving_kpc_per_arcmin. */
    public static function comovingKpcPerArcmin(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_comoving_kpc_per_arcmin', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_comoving_kpc_per_arcmin_f32. */
    public static function comovingKpcPerArcminF32(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_comoving_kpc_per_arcmin_f32', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_hubble_time. */
    public static function hubbleTime(Params $params): float
    {
        return Native::real('rm_cosmo_hubble_time', 'double', [$params]);
    }

    /** Call rm_cosmo_hubble_time_f32. */
    public static function hubbleTimeF32(Params $params): float
    {
        return Native::real('rm_cosmo_hubble_time_f32', 'float', [$params]);
    }

    /** Call rm_cosmo_hubble_distance. */
    public static function hubbleDistance(Params $params): float
    {
        return Native::real('rm_cosmo_hubble_distance', 'double', [$params]);
    }

    /** Call rm_cosmo_hubble_distance_f32. */
    public static function hubbleDistanceF32(Params $params): float
    {
        return Native::real('rm_cosmo_hubble_distance_f32', 'float', [$params]);
    }

    /** Call rm_cosmo_comoving_distance_between. */
    public static function comovingDistanceBetween(Params $params, float $z1, float $z2): float
    {
        return Native::real('rm_cosmo_comoving_distance_between', 'double', [$params, $z1, $z2]);
    }

    /** Call rm_cosmo_comoving_distance_between_f32. */
    public static function comovingDistanceBetweenF32(Params $params, float $z1, float $z2): float
    {
        return Native::real('rm_cosmo_comoving_distance_between_f32', 'float', [$params, $z1, $z2]);
    }

    /** Call rm_cosmo_angular_diameter_distance_between. */
    public static function angularDiameterDistanceBetween(Params $params, float $z1, float $z2): float
    {
        return Native::real('rm_cosmo_angular_diameter_distance_between', 'double', [$params, $z1, $z2]);
    }

    /** Call rm_cosmo_angular_diameter_distance_between_f32. */
    public static function angularDiameterDistanceBetweenF32(Params $params, float $z1, float $z2): float
    {
        return Native::real(
            'rm_cosmo_angular_diameter_distance_between_f32',
            'float',
            [$params, $z1, $z2],
        );
    }

    /** Call rm_cosmo_redshift_at_comoving_distance. */
    public static function redshiftAtComovingDistance(Params $params, float $value): float
    {
        return Native::real('rm_cosmo_redshift_at_comoving_distance', 'double', [$params, $value]);
    }

    /** Call rm_cosmo_redshift_at_comoving_distance_f32. */
    public static function redshiftAtComovingDistanceF32(Params $params, float $value): float
    {
        return Native::real('rm_cosmo_redshift_at_comoving_distance_f32', 'float', [$params, $value]);
    }

    /** Call rm_cosmo_redshift_at_luminosity_distance. */
    public static function redshiftAtLuminosityDistance(Params $params, float $value): float
    {
        return Native::real('rm_cosmo_redshift_at_luminosity_distance', 'double', [$params, $value]);
    }

    /** Call rm_cosmo_redshift_at_luminosity_distance_f32. */
    public static function redshiftAtLuminosityDistanceF32(Params $params, float $value): float
    {
        return Native::real('rm_cosmo_redshift_at_luminosity_distance_f32', 'float', [$params, $value]);
    }

    /** Call rm_cosmo_redshift_at_distance_modulus. */
    public static function redshiftAtDistanceModulus(Params $params, float $value): float
    {
        return Native::real('rm_cosmo_redshift_at_distance_modulus', 'double', [$params, $value]);
    }

    /** Call rm_cosmo_redshift_at_distance_modulus_f32. */
    public static function redshiftAtDistanceModulusF32(Params $params, float $value): float
    {
        return Native::real('rm_cosmo_redshift_at_distance_modulus_f32', 'float', [$params, $value]);
    }

    /** Call rm_cosmo_redshift_at_lookback_time. */
    public static function redshiftAtLookbackTime(Params $params, float $value): float
    {
        return Native::real('rm_cosmo_redshift_at_lookback_time', 'double', [$params, $value]);
    }

    /** Call rm_cosmo_redshift_at_lookback_time_f32. */
    public static function redshiftAtLookbackTimeF32(Params $params, float $value): float
    {
        return Native::real('rm_cosmo_redshift_at_lookback_time_f32', 'float', [$params, $value]);
    }

    /** Call rm_cosmo_redshift_at_age. */
    public static function redshiftAtAge(Params $params, float $value): float
    {
        return Native::real('rm_cosmo_redshift_at_age', 'double', [$params, $value]);
    }

    /** Call rm_cosmo_redshift_at_age_f32. */
    public static function redshiftAtAgeF32(Params $params, float $value): float
    {
        return Native::real('rm_cosmo_redshift_at_age_f32', 'float', [$params, $value]);
    }

    /** Return the kind (low 8 bits) of a status code. */
    public static function errorKind(int $code): int
    {
        return Native::util('rm_cosmo_error_kind', [$code], 'int');
    }

    /** Return the name of the kind of a status code. */
    public static function errorKindName(int $code): string
    {
        return Native::util('rm_cosmo_error_kind_name', [$code], 'string');
    }

    /** Return the name of a status. */
    public static function statusName(int $status): string
    {
        return Native::util('rm_cosmo_status_name', [$status], 'string');
    }

    /** Return the version text of the C library. */
    public static function version(): string
    {
        return Native::util('rm_cosmo_version', [], 'string');
    }

    /** Call rm_cosmo_growth_factor. */
    public static function growthFactor(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_growth_factor', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_growth_factor_f32. */
    public static function growthFactorF32(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_growth_factor_f32', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_growth_rate. */
    public static function growthRate(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_growth_rate', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_growth_rate_f32. */
    public static function growthRateF32(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_growth_rate_f32', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_particle_horizon. */
    public static function particleHorizon(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_particle_horizon', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_particle_horizon_f32. */
    public static function particleHorizonF32(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_particle_horizon_f32', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_sound_horizon. */
    public static function soundHorizon(Params $params, float $ob0, float $z): float
    {
        return Native::real('rm_cosmo_sound_horizon', 'double', [$params, $ob0, $z]);
    }

    /** Call rm_cosmo_sound_horizon_f32. */
    public static function soundHorizonF32(Params $params, float $ob0, float $z): float
    {
        return Native::real('rm_cosmo_sound_horizon_f32', 'float', [$params, $ob0, $z]);
    }

    /** Call rm_cosmo_comoving_volume_between. */
    public static function comovingVolumeBetween(Params $params, float $z1, float $z2): float
    {
        return Native::real('rm_cosmo_comoving_volume_between', 'double', [$params, $z1, $z2]);
    }

    /** Call rm_cosmo_comoving_volume_between_f32. */
    public static function comovingVolumeBetweenF32(Params $params, float $z1, float $z2): float
    {
        return Native::real('rm_cosmo_comoving_volume_between_f32', 'float', [$params, $z1, $z2]);
    }

    /** Call rm_cosmo_power_spectrum_eh98. */
    public static function powerSpectrumEh98(Params $params, float $k, float $z, float $nS, float $amplitude, float $omegaB, float $tCmb): float
    {
        return Native::real(
            'rm_cosmo_power_spectrum_eh98',
            'double',
            [$params, $k, $z, $nS, $amplitude, $omegaB, $tCmb],
        );
    }

    /** Call rm_cosmo_power_spectrum_eh98_f32. */
    public static function powerSpectrumEh98F32(Params $params, float $k, float $z, float $nS, float $amplitude, float $omegaB, float $tCmb): float
    {
        return Native::real(
            'rm_cosmo_power_spectrum_eh98_f32',
            'float',
            [$params, $k, $z, $nS, $amplitude, $omegaB, $tCmb],
        );
    }

    /** Call rm_cosmo_sigma8_from_amplitude. */
    public static function sigma8FromAmplitude(Params $params, float $nS, float $amplitude, float $omegaB, float $tCmb): float
    {
        return Native::real(
            'rm_cosmo_sigma8_from_amplitude',
            'double',
            [$params, $nS, $amplitude, $omegaB, $tCmb],
        );
    }

    /** Call rm_cosmo_sigma8_from_amplitude_f32. */
    public static function sigma8FromAmplitudeF32(Params $params, float $nS, float $amplitude, float $omegaB, float $tCmb): float
    {
        return Native::real(
            'rm_cosmo_sigma8_from_amplitude_f32',
            'float',
            [$params, $nS, $amplitude, $omegaB, $tCmb],
        );
    }

    /** Call rm_cosmo_amplitude_from_sigma8. */
    public static function amplitudeFromSigma8(Params $params, float $nS, float $sigma8, float $omegaB, float $tCmb): float
    {
        return Native::real(
            'rm_cosmo_amplitude_from_sigma8',
            'double',
            [$params, $nS, $sigma8, $omegaB, $tCmb],
        );
    }

    /** Call rm_cosmo_amplitude_from_sigma8_f32. */
    public static function amplitudeFromSigma8F32(Params $params, float $nS, float $sigma8, float $omegaB, float $tCmb): float
    {
        return Native::real(
            'rm_cosmo_amplitude_from_sigma8_f32',
            'float',
            [$params, $nS, $sigma8, $omegaB, $tCmb],
        );
    }

    /** Call rm_cosmo_transfer_eh98. */
    public static function transferEh98(float $k, float $omegaM, float $omegaB, float $h, float $tCmb): float
    {
        return Native::real('rm_cosmo_transfer_eh98', 'double', [$k, $omegaM, $omegaB, $h, $tCmb]);
    }

    /** Call rm_cosmo_transfer_eh98_f32. */
    public static function transferEh98F32(float $k, float $omegaM, float $omegaB, float $h, float $tCmb): float
    {
        return Native::real('rm_cosmo_transfer_eh98_f32', 'float', [$k, $omegaM, $omegaB, $h, $tCmb]);
    }

    /** Call rm_cosmo_transfer_eh98_nowiggle. */
    public static function transferEh98Nowiggle(float $k, float $omegaM, float $omegaB, float $h, float $tCmb): float
    {
        return Native::real(
            'rm_cosmo_transfer_eh98_nowiggle',
            'double',
            [$k, $omegaM, $omegaB, $h, $tCmb],
        );
    }

    /** Call rm_cosmo_transfer_eh98_nowiggle_f32. */
    public static function transferEh98NowiggleF32(float $k, float $omegaM, float $omegaB, float $h, float $tCmb): float
    {
        return Native::real(
            'rm_cosmo_transfer_eh98_nowiggle_f32',
            'float',
            [$k, $omegaM, $omegaB, $h, $tCmb],
        );
    }

    /** Call rm_cosmo_recombination_redshift_hs96. */
    public static function recombinationRedshiftHs96(float $baryonH2, float $matterH2): float
    {
        return Native::real('rm_cosmo_recombination_redshift_hs96', 'double', [$baryonH2, $matterH2]);
    }

    /** Call rm_cosmo_recombination_redshift_hs96_f32. */
    public static function recombinationRedshiftHs96F32(float $baryonH2, float $matterH2): float
    {
        return Native::real('rm_cosmo_recombination_redshift_hs96_f32', 'float', [$baryonH2, $matterH2]);
    }

    /** Call rm_cosmo_drag_redshift_eh98. */
    public static function dragRedshiftEh98(float $baryonH2, float $matterH2): float
    {
        return Native::real('rm_cosmo_drag_redshift_eh98', 'double', [$baryonH2, $matterH2]);
    }

    /** Call rm_cosmo_drag_redshift_eh98_f32. */
    public static function dragRedshiftEh98F32(float $baryonH2, float $matterH2): float
    {
        return Native::real('rm_cosmo_drag_redshift_eh98_f32', 'float', [$baryonH2, $matterH2]);
    }

    /** Call rm_cosmo_proper_kpc_per_arcsec. */
    public static function properKpcPerArcsec(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_proper_kpc_per_arcsec', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_proper_kpc_per_arcsec_f32. */
    public static function properKpcPerArcsecF32(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_proper_kpc_per_arcsec_f32', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_lookback_time_between. */
    public static function lookbackTimeBetween(Params $params, float $z1, float $z2): float
    {
        return Native::real('rm_cosmo_lookback_time_between', 'double', [$params, $z1, $z2]);
    }

    /** Call rm_cosmo_lookback_time_between_f32. */
    public static function lookbackTimeBetweenF32(Params $params, float $z1, float $z2): float
    {
        return Native::real('rm_cosmo_lookback_time_between_f32', 'float', [$params, $z1, $z2]);
    }

    /** Call rm_cosmo_survey_comoving_volume. */
    public static function surveyComovingVolume(Params $params, float $z1, float $z2, float $areaDeg2): float
    {
        return Native::real('rm_cosmo_survey_comoving_volume', 'double', [$params, $z1, $z2, $areaDeg2]);
    }

    /** Call rm_cosmo_survey_comoving_volume_f32. */
    public static function surveyComovingVolumeF32(Params $params, float $z1, float $z2, float $areaDeg2): float
    {
        return Native::real(
            'rm_cosmo_survey_comoving_volume_f32',
            'float',
            [$params, $z1, $z2, $areaDeg2],
        );
    }

    /** Call rm_cosmo_virial_overdensity_bn98. */
    public static function virialOverdensityBn98(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_virial_overdensity_bn98', 'double', [$params, $z]);
    }

    /** Call rm_cosmo_virial_overdensity_bn98_f32. */
    public static function virialOverdensityBn98F32(Params $params, float $z): float
    {
        return Native::real('rm_cosmo_virial_overdensity_bn98_f32', 'float', [$params, $z]);
    }

    /** Call rm_cosmo_halo_radius_kpc. */
    public static function haloRadiusKpc(Params $params, float $z, float $massMsun, float $overdensity): float
    {
        return Native::real('rm_cosmo_halo_radius_kpc', 'double', [$params, $z, $massMsun, $overdensity]);
    }

    /** Call rm_cosmo_halo_radius_kpc_f32. */
    public static function haloRadiusKpcF32(Params $params, float $z, float $massMsun, float $overdensity): float
    {
        return Native::real(
            'rm_cosmo_halo_radius_kpc_f32',
            'float',
            [$params, $z, $massMsun, $overdensity],
        );
    }

    /** Call rm_cosmo_halo_mass_msun. */
    public static function haloMassMsun(Params $params, float $z, float $radiusKpc, float $overdensity): float
    {
        return Native::real('rm_cosmo_halo_mass_msun', 'double', [$params, $z, $radiusKpc, $overdensity]);
    }

    /** Call rm_cosmo_halo_mass_msun_f32. */
    public static function haloMassMsunF32(Params $params, float $z, float $radiusKpc, float $overdensity): float
    {
        return Native::real(
            'rm_cosmo_halo_mass_msun_f32',
            'float',
            [$params, $z, $radiusKpc, $overdensity],
        );
    }

    /** Call rm_cosmo_luminosity_erg_s. */
    public static function luminosityErgS(Params $params, float $z, float $fluxErgSCm2): float
    {
        return Native::real('rm_cosmo_luminosity_erg_s', 'double', [$params, $z, $fluxErgSCm2]);
    }

    /** Call rm_cosmo_flux_erg_s_cm2. */
    public static function fluxErgSCm2(Params $params, float $z, float $luminosityErgS): float
    {
        return Native::real('rm_cosmo_flux_erg_s_cm2', 'double', [$params, $z, $luminosityErgS]);
    }

    /** Call rm_cosmo_band_luminosity_erg_s. */
    public static function bandLuminosityErgS(Params $params, float $z, float $fluxErgSCm2, float $photonIndex): float
    {
        return Native::real(
            'rm_cosmo_band_luminosity_erg_s',
            'double',
            [$params, $z, $fluxErgSCm2, $photonIndex],
        );
    }

    /** Call rm_cosmo_nfw_density_msun_kpc3. */
    public static function nfwDensityMsunKpc3(float $massMsun, float $radiusKpc, float $concentration, float $rKpc): float
    {
        return Native::real(
            'rm_cosmo_nfw_density_msun_kpc3',
            'double',
            [$massMsun, $radiusKpc, $concentration, $rKpc],
        );
    }

    /** Call rm_cosmo_nfw_density_msun_kpc3_f32. */
    public static function nfwDensityMsunKpc3F32(float $massMsun, float $radiusKpc, float $concentration, float $rKpc): float
    {
        return Native::real(
            'rm_cosmo_nfw_density_msun_kpc3_f32',
            'float',
            [$massMsun, $radiusKpc, $concentration, $rKpc],
        );
    }

    /** Call rm_cosmo_nfw_enclosed_mass_msun. */
    public static function nfwEnclosedMassMsun(float $massMsun, float $radiusKpc, float $concentration, float $rKpc): float
    {
        return Native::real(
            'rm_cosmo_nfw_enclosed_mass_msun',
            'double',
            [$massMsun, $radiusKpc, $concentration, $rKpc],
        );
    }

    /** Call rm_cosmo_nfw_enclosed_mass_msun_f32. */
    public static function nfwEnclosedMassMsunF32(float $massMsun, float $radiusKpc, float $concentration, float $rKpc): float
    {
        return Native::real(
            'rm_cosmo_nfw_enclosed_mass_msun_f32',
            'float',
            [$massMsun, $radiusKpc, $concentration, $rKpc],
        );
    }

    /** Call rm_cosmo_nfw_circular_velocity_km_s. */
    public static function nfwCircularVelocityKmS(float $massMsun, float $radiusKpc, float $concentration, float $rKpc): float
    {
        return Native::real(
            'rm_cosmo_nfw_circular_velocity_km_s',
            'double',
            [$massMsun, $radiusKpc, $concentration, $rKpc],
        );
    }

    /** Call rm_cosmo_nfw_circular_velocity_km_s_f32. */
    public static function nfwCircularVelocityKmSF32(float $massMsun, float $radiusKpc, float $concentration, float $rKpc): float
    {
        return Native::real(
            'rm_cosmo_nfw_circular_velocity_km_s_f32',
            'float',
            [$massMsun, $radiusKpc, $concentration, $rKpc],
        );
    }

    /** Call rm_cosmo_nfw_potential_km2_s2. */
    public static function nfwPotentialKm2S2(float $massMsun, float $radiusKpc, float $concentration, float $rKpc): float
    {
        return Native::real(
            'rm_cosmo_nfw_potential_km2_s2',
            'double',
            [$massMsun, $radiusKpc, $concentration, $rKpc],
        );
    }

    /** Call rm_cosmo_nfw_potential_km2_s2_f32. */
    public static function nfwPotentialKm2S2F32(float $massMsun, float $radiusKpc, float $concentration, float $rKpc): float
    {
        return Native::real(
            'rm_cosmo_nfw_potential_km2_s2_f32',
            'float',
            [$massMsun, $radiusKpc, $concentration, $rKpc],
        );
    }

    /** Call rm_cosmo_nfw_convert_concentration. */
    public static function nfwConvertConcentration(float $concentration, float $overdensityFrom, float $overdensityTo): float
    {
        return Native::real(
            'rm_cosmo_nfw_convert_concentration',
            'double',
            [$concentration, $overdensityFrom, $overdensityTo],
        );
    }

    /** Call rm_cosmo_nfw_convert_concentration_f32. */
    public static function nfwConvertConcentrationF32(float $concentration, float $overdensityFrom, float $overdensityTo): float
    {
        return Native::real(
            'rm_cosmo_nfw_convert_concentration_f32',
            'float',
            [$concentration, $overdensityFrom, $overdensityTo],
        );
    }

    /** Call rm_cosmo_halo_concentration. */
    public static function haloConcentration(string $key, float $massMsunPerH, float $z): float
    {
        return Native::real('rm_cosmo_halo_concentration', 'double', [$key, $massMsunPerH, $z]);
    }

    /** Call rm_cosmo_halo_concentration_f32. */
    public static function haloConcentrationF32(string $key, float $massMsunPerH, float $z): float
    {
        return Native::real('rm_cosmo_halo_concentration_f32', 'float', [$key, $massMsunPerH, $z]);
    }

    /** Call rm_cosmo_halo_multiplicity. */
    public static function haloMultiplicity(string $key, float $sigma, float $z): float
    {
        return Native::real('rm_cosmo_halo_multiplicity', 'double', [$key, $sigma, $z]);
    }

    /** Call rm_cosmo_halo_multiplicity_f32. */
    public static function haloMultiplicityF32(string $key, float $sigma, float $z): float
    {
        return Native::real('rm_cosmo_halo_multiplicity_f32', 'float', [$key, $sigma, $z]);
    }

    /** Return the number of named parameter sets. */
    public static function setCount(): int
    {
        return Native::util('rm_cosmo_set_count', [], 'int');
    }

    /** Call rm_cosmo_set_params. */
    public static function setParams(string $key, int $useRadiation): Params
    {
        return Native::params('rm_cosmo_set_params', [$key, $useRadiation]);
    }

    /** Return the static text of a note code. */
    public static function noteText(int $note): string
    {
        return Native::util('rm_cosmo_note_text', [$note], 'string');
    }
}
