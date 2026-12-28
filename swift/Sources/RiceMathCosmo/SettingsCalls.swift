// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.
// Calls that use the settings.
import CRiceMathCosmo

extension Settings {
    /// Calls `rm_cosmo_settings_get`. Throws `CosmoError` when the call fails.
    public func get(_ key: String) throws -> Double {
        return try withHandle { h -> Double in
            var cOut: Double = 0
            var cDetail = rm_cosmo_error_detail()
            let cStatus = rm_cosmo_settings_get(h, key, &cOut, &cDetail)
            try checkStatus(cStatus, cDetail)
            return cOut
        }
    }

    /// Calls `rm_cosmo_settings_set`. Throws `CosmoError` when the call fails.
    public func set(_ key: String, _ value: Double) throws -> Void {
        return try withHandle { h -> Void in
            var cDetail = rm_cosmo_error_detail()
            let cStatus = rm_cosmo_settings_set(h, key, value, &cDetail)
            try checkStatus(cStatus, cDetail)
        }
    }

    /// Calls `rm_cosmo_settings_set_with_sd`. Throws `CosmoError` when the call fails.
    public func setWithSd(_ key: String, _ value: Double, _ stdDev: Double) throws -> Void {
        return try withHandle { h -> Void in
            var cDetail = rm_cosmo_error_detail()
            let cStatus = rm_cosmo_settings_set_with_sd(h, key, value, stdDev, &cDetail)
            try checkStatus(cStatus, cDetail)
        }
    }

    /// Calls `rm_cosmo_settings_set_named`. Throws `CosmoError` when the call fails.
    public func setNamed(_ key: String, _ name: String) throws -> Void {
        return try withHandle { h -> Void in
            var cDetail = rm_cosmo_error_detail()
            let cStatus = rm_cosmo_settings_set_named(h, key, name, &cDetail)
            try checkStatus(cStatus, cDetail)
        }
    }

    /// Calls `rm_cosmo_settings_apply_yaml`. Throws `CosmoError` when the call fails.
    public func applyYaml(_ text: String) throws -> Int {
        return try withHandle { h -> Int in
            var cOut: Int = 0
            var cDetail = rm_cosmo_error_detail()
            let cStatus = rm_cosmo_settings_apply_yaml(h, text, &cOut, &cDetail)
            try checkStatus(cStatus, cDetail)
            return cOut
        }
    }

    /// Calls `rm_cosmo_settings_apply_env_text`. Throws `CosmoError` when the call fails.
    public func applyEnvText(_ text: String) throws -> Int {
        return try withHandle { h -> Int in
            var cOut: Int = 0
            var cDetail = rm_cosmo_error_detail()
            let cStatus = rm_cosmo_settings_apply_env_text(h, text, &cOut, &cDetail)
            try checkStatus(cStatus, cDetail)
            return cOut
        }
    }

    /// Calls `rm_cosmo_settings_apply_env_var`. Throws `CosmoError` when the call fails.
    public func applyEnvVar(_ name: String, _ value: String) throws -> Int32 {
        return try withHandle { h -> Int32 in
            var cOut: Int32 = 0
            var cDetail = rm_cosmo_error_detail()
            let cStatus = rm_cosmo_settings_apply_env_var(h, name, value, &cOut, &cDetail)
            try checkStatus(cStatus, cDetail)
            return cOut
        }
    }

    /// Calls `rm_cosmo_settings_fingerprint`. Throws `CosmoError` when the call fails.
    public func fingerprint() throws -> UInt64 {
        return try withHandle { h -> UInt64 in
            var cOut: UInt64 = 0
            var cDetail = rm_cosmo_error_detail()
            let cStatus = rm_cosmo_settings_fingerprint(h, &cOut, &cDetail)
            try checkStatus(cStatus, cDetail)
            return cOut
        }
    }

    /// Calls `rm_cosmo_settings_validate`. Throws `CosmoError` when the call fails.
    public func validate() throws -> Void {
        return try withHandle { h -> Void in
            var cDetail = rm_cosmo_error_detail()
            let cStatus = rm_cosmo_settings_validate(h, &cDetail)
            try checkStatus(cStatus, cDetail)
        }
    }

    /// Calls `rm_cosmo_settings_cosmology`. Throws `CosmoError` when the call fails.
    public func cosmology() throws -> Params {
        return try withHandle { h -> Params in
            var cOut = rm_cosmo_params()
            var cDetail = rm_cosmo_error_detail()
            let cStatus = rm_cosmo_settings_cosmology(h, &cOut, &cDetail)
            try checkStatus(cStatus, cDetail)
            return Params(cOut)
        }
    }

    /// Calls `rm_cosmo_settings_comoving_distance`. Throws `CosmoError` when the call fails.
    public func comovingDistance(_ z: Double) throws -> Double {
        return try withHandle { h -> Double in
            var cOut: Double = 0
            var cDetail = rm_cosmo_error_detail()
            let cStatus = rm_cosmo_settings_comoving_distance(h, z, &cOut, &cDetail)
            try checkStatus(cStatus, cDetail)
            return cOut
        }
    }

    /// Calls `rm_cosmo_settings_luminosity_distance`. Throws `CosmoError` when the call fails.
    public func luminosityDistance(_ z: Double) throws -> Double {
        return try withHandle { h -> Double in
            var cOut: Double = 0
            var cDetail = rm_cosmo_error_detail()
            let cStatus = rm_cosmo_settings_luminosity_distance(h, z, &cOut, &cDetail)
            try checkStatus(cStatus, cDetail)
            return cOut
        }
    }

    /// Calls `rm_cosmo_settings_angular_diameter_distance`. Throws `CosmoError` when the call fails.
    public func angularDiameterDistance(_ z: Double) throws -> Double {
        return try withHandle { h -> Double in
            var cOut: Double = 0
            var cDetail = rm_cosmo_error_detail()
            let cStatus = rm_cosmo_settings_angular_diameter_distance(h, z, &cOut, &cDetail)
            try checkStatus(cStatus, cDetail)
            return cOut
        }
    }

    /// Calls `rm_cosmo_settings_distance_modulus`. Throws `CosmoError` when the call fails.
    public func distanceModulus(_ z: Double) throws -> Double {
        return try withHandle { h -> Double in
            var cOut: Double = 0
            var cDetail = rm_cosmo_error_detail()
            let cStatus = rm_cosmo_settings_distance_modulus(h, z, &cOut, &cDetail)
            try checkStatus(cStatus, cDetail)
            return cOut
        }
    }

    /// Calls `rm_cosmo_settings_lookback_time`. Throws `CosmoError` when the call fails.
    public func lookbackTime(_ z: Double) throws -> Double {
        return try withHandle { h -> Double in
            var cOut: Double = 0
            var cDetail = rm_cosmo_error_detail()
            let cStatus = rm_cosmo_settings_lookback_time(h, z, &cOut, &cDetail)
            try checkStatus(cStatus, cDetail)
            return cOut
        }
    }

    /// Calls `rm_cosmo_settings_age`. Throws `CosmoError` when the call fails.
    public func age(_ z: Double) throws -> Double {
        return try withHandle { h -> Double in
            var cOut: Double = 0
            var cDetail = rm_cosmo_error_detail()
            let cStatus = rm_cosmo_settings_age(h, z, &cOut, &cDetail)
            try checkStatus(cStatus, cDetail)
            return cOut
        }
    }

    /// Calls `rm_cosmo_settings_proper_kpc_per_arcsec`. Throws `CosmoError` when the call fails.
    public func properKpcPerArcsec(_ z: Double) throws -> Double {
        return try withHandle { h -> Double in
            var cOut: Double = 0
            var cDetail = rm_cosmo_error_detail()
            let cStatus = rm_cosmo_settings_proper_kpc_per_arcsec(h, z, &cOut, &cDetail)
            try checkStatus(cStatus, cDetail)
            return cOut
        }
    }

    /// Calls `rm_cosmo_settings_luminosity_erg_s`. Throws `CosmoError` when the call fails.
    public func luminosityErgS(_ x: Double, _ y: Double) throws -> Double {
        return try withHandle { h -> Double in
            var cOut: Double = 0
            var cDetail = rm_cosmo_error_detail()
            let cStatus = rm_cosmo_settings_luminosity_erg_s(h, x, y, &cOut, &cDetail)
            try checkStatus(cStatus, cDetail)
            return cOut
        }
    }

    /// Calls `rm_cosmo_settings_halo_radius_kpc`. Throws `CosmoError` when the call fails.
    public func haloRadiusKpc(_ x: Double, _ y: Double) throws -> Double {
        return try withHandle { h -> Double in
            var cOut: Double = 0
            var cDetail = rm_cosmo_error_detail()
            let cStatus = rm_cosmo_settings_halo_radius_kpc(h, x, y, &cOut, &cDetail)
            try checkStatus(cStatus, cDetail)
            return cOut
        }
    }

    /// Calls `rm_cosmo_settings_halo_mass_msun`. Throws `CosmoError` when the call fails.
    public func haloMassMsun(_ x: Double, _ y: Double) throws -> Double {
        return try withHandle { h -> Double in
            var cOut: Double = 0
            var cDetail = rm_cosmo_error_detail()
            let cStatus = rm_cosmo_settings_halo_mass_msun(h, x, y, &cOut, &cDetail)
            try checkStatus(cStatus, cDetail)
            return cOut
        }
    }

    /// Calls `rm_cosmo_settings_halo_concentration`. Throws `CosmoError` when the call fails.
    public func haloConcentration(_ x: Double, _ y: Double) throws -> Double {
        return try withHandle { h -> Double in
            var cOut: Double = 0
            var cDetail = rm_cosmo_error_detail()
            let cStatus = rm_cosmo_settings_halo_concentration(h, x, y, &cOut, &cDetail)
            try checkStatus(cStatus, cDetail)
            return cOut
        }
    }

    /// Calls `rm_cosmo_settings_halo_multiplicity`. Throws `CosmoError` when the call fails.
    public func haloMultiplicity(_ x: Double, _ y: Double) throws -> Double {
        return try withHandle { h -> Double in
            var cOut: Double = 0
            var cDetail = rm_cosmo_error_detail()
            let cStatus = rm_cosmo_settings_halo_multiplicity(h, x, y, &cOut, &cDetail)
            try checkStatus(cStatus, cDetail)
            return cOut
        }
    }
}
