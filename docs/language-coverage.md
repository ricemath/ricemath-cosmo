# Language coverage

Each language package of RiceMath Cosmo offers the same functions as the C header.
When a language does not have a function, the table below gives the reason that you can read.
A function that is not yet written in a language is in the file `tools/language_gaps/LANGUAGE.txt` of that language.
These lists only become shorter.

| language | function | reason |
| --- | --- | --- |
| wasm | *_ratio | the forms of this language come with its own task |
| wasm | *_i64 | the forms of this language come with its own task |
| wasm | settings_*_f32 | the forms of this language come with its own task |
| wasm | luminosity_erg_s_f32 | the forms of this language come with its own task |
| wasm | flux_erg_s_cm2_f32 | the forms of this language come with its own task |
| wasm | band_luminosity_erg_s_f32 | the forms of this language come with its own task |
| go | set_count | the name is len(CosmologySetKeys()) |
| go | set_key | the name is CosmologySetKeys()[index] |
| go | set_params | the name is CosmologyFromSet (after LookupCosmologySet; pass the set Radiation when requested) |
| go | set_values_of | the name is LookupCosmologySet |
| go | settings_age | the name is AgeWith |
| go | settings_angular_diameter_distance | the name is AngularDiameterDistanceWith |
| go | settings_apply_yaml | the name is Settings.ApplyYAML |
| go | settings_comoving_distance | the name is ComovingDistanceWith |
| go | settings_default | the name is DefaultSettings |
| go | settings_distance_modulus | the name is DistanceModulusWith |
| go | settings_fingerprint | the name is Settings.Fingerprint |
| go | settings_get | the name is Settings.Get |
| go | settings_halo_concentration | the name is HaloConcentrationWith |
| go | settings_halo_mass_msun | the name is HaloMassMsunWith |
| go | settings_halo_multiplicity | the name is HaloMultiplicityWith |
| go | settings_halo_radius_kpc | the name is HaloRadiusKpcWith |
| go | settings_info_count | the name is len(SettingsInfo()) |
| go | settings_lookback_time | the name is LookbackTimeWith |
| go | settings_luminosity_distance | the name is LuminosityDistanceWith |
| go | settings_luminosity_erg_s | the name is LuminosityErgSWith |
| go | settings_proper_kpc_per_arcsec | the name is ProperKpcPerArcsecWith |
| go | settings_set | the name is Settings.Set |
| go | settings_set_named | the name is Settings.SetNamed |
| go | settings_set_with_sd | the name is Settings.SetWithSD |
| go | settings_validate | the name is Settings.Validate |
| go | settings_yaml | the name is Settings.YAML |
| go | *_ratio | the forms of this language come with its own task |
| go | *_i64 | the forms of this language come with its own task |
| go | settings_*_f32 | the forms of this language come with its own task |
| go | luminosity_erg_s_f32 | the forms of this language come with its own task |
| go | flux_erg_s_cm2_f32 | the forms of this language come with its own task |
| go | band_luminosity_erg_s_f32 | the forms of this language come with its own task |
| ada | *_ratio | the forms of this language come with its own task |
| ada | *_i64 | the forms of this language come with its own task |
| ada | settings_*_f32 | the forms of this language come with its own task |
| ada | luminosity_erg_s_f32 | the forms of this language come with its own task |
| ada | flux_erg_s_cm2_f32 | the forms of this language come with its own task |
| ada | band_luminosity_erg_s_f32 | the forms of this language come with its own task |
| ada | set_params | the name is Parameter_Sets.Cosmology_From_Set |
| ada | set_values_of | the name is Parameter_Sets.Cosmology_Set_By_Key |
| ada | settings_apply_yaml | the name is Settings.Apply_Yaml |
| ada | settings_default | the name is Settings.Default_Settings |
| ada | settings_fingerprint | the name is Settings.Fingerprint |
| ada | settings_get | the name is Settings.Get |
| ada | settings_set | the name is Settings.Set |
| ada | settings_set_named | the name is Settings.Set_Named |
| ada | settings_validate | the name is Settings.Validate |
| ada | settings_yaml | the name is Settings.Yaml |
| r | settings_age | the name is `age(..., settings = s)` |
| r | settings_angular_diameter_distance | the name is `angular_diameter_distance(..., settings = s)` |
| r | settings_comoving_distance | the name is `comoving_distance(..., settings = s)` |
| r | settings_distance_modulus | the name is `distance_modulus(..., settings = s)` |
| r | settings_halo_concentration | the name is `halo_concentration(..., settings = s)` |
| r | settings_halo_mass_msun | the name is `halo_mass_msun(..., settings = s)` |
| r | settings_halo_multiplicity | the name is `halo_multiplicity(..., settings = s)` |
| r | settings_halo_radius_kpc | the name is `halo_radius_kpc(..., settings = s)` |
| r | settings_lookback_time | the name is `lookback_time(..., settings = s)` |
| r | settings_luminosity_distance | the name is `luminosity_distance(..., settings = s)` |
| r | settings_luminosity_erg_s | the name is `luminosity_erg_s(..., settings = s)` |
| r | settings_proper_kpc_per_arcsec | the name is `proper_kpc_per_arcsec(..., settings = s)` |
| r | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| r | settings_*_f32 | the forms of this language come with its own task |
| r | luminosity_erg_s_f32 | the forms of this language come with its own task |
| r | flux_erg_s_cm2_f32 | the forms of this language come with its own task |
| r | band_luminosity_erg_s_f32 | the forms of this language come with its own task |
| java | *_ratio | the forms of this language come with its own task |
| java | *_i64 | the forms of this language come with its own task |
| java | settings_*_f32 | the forms of this language come with its own task |
| java | settings_apply_yaml | the name is Settings.applyYaml |
| java | settings_cosmology | the name is Settings.cosmology |
| java | settings_default | the name is Settings.defaults |
| java | settings_fingerprint | the name is Settings.fingerprint |
| java | settings_get | the name is Settings.get |
| java | settings_info_count | the name is Settings.describe (it counts the keys of the settings) |
| java | settings_set | the name is Settings.set |
| java | settings_set_named | the name is Settings.setNamed |
| java | settings_set_with_sd | the name is Settings.set with a standard deviation argument |
| java | settings_validate | the name is Settings.validate |
| java | settings_yaml | the name is Settings.yaml |
| java | luminosity_erg_s_f32 | the forms of this language come with its own task |
| java | flux_erg_s_cm2_f32 | the forms of this language come with its own task |
| java | band_luminosity_erg_s_f32 | the forms of this language come with its own task |
| csharp | *_ratio | the forms of this language come with its own task |
| csharp | *_i64 | the forms of this language come with its own task |
| csharp | settings_*_f32 | the forms of this language come with its own task |
| csharp | luminosity_erg_s_f32 | the forms of this language come with its own task |
| csharp | flux_erg_s_cm2_f32 | the forms of this language come with its own task |
| csharp | band_luminosity_erg_s_f32 | the forms of this language come with its own task |
| fortran | *_ratio | the forms of this language come with its own task |
| fortran | *_i64 | the forms of this language come with its own task |
| fortran | settings_*_f32 | the forms of this language come with its own task |
| fortran | luminosity_erg_s_f32 | the forms of this language come with its own task |
| fortran | flux_erg_s_cm2_f32 | the forms of this language come with its own task |
| fortran | band_luminosity_erg_s_f32 | the forms of this language come with its own task |
| cobol | *_ratio | the forms of this language come with its own task |
| cobol | *_i64 | the forms of this language come with its own task |
| cobol | settings_*_f32 | the forms of this language come with its own task |
| cobol | luminosity_erg_s_f32 | the forms of this language come with its own task |
| cobol | flux_erg_s_cm2_f32 | the forms of this language come with its own task |
| cobol | band_luminosity_erg_s_f32 | the forms of this language come with its own task |
| perl | settings_age | the name is Math::RiceMath::Cosmo::Settings->call('age', ...) |
| perl | settings_angular_diameter_distance | the name is Math::RiceMath::Cosmo::Settings->call('angular_diameter_distance', ...) |
| perl | settings_apply_yaml | the name is Math::RiceMath::Cosmo::Settings->apply_yaml |
| perl | settings_comoving_distance | the name is Math::RiceMath::Cosmo::Settings->call('comoving_distance', ...) |
| perl | settings_cosmology | the name is Math::RiceMath::Cosmo::Settings->cosmology |
| perl | settings_default | the name is Math::RiceMath::Cosmo::Settings->new |
| perl | settings_distance_modulus | the name is Math::RiceMath::Cosmo::Settings->call('distance_modulus', ...) |
| perl | settings_fingerprint | the name is Math::RiceMath::Cosmo::Settings->fingerprint |
| perl | settings_get | the name is Math::RiceMath::Cosmo::Settings->get |
| perl | settings_halo_concentration | the name is Math::RiceMath::Cosmo::Settings->call('halo_concentration', ...) |
| perl | settings_halo_mass_msun | the name is Math::RiceMath::Cosmo::Settings->call('halo_mass_msun', ...) |
| perl | settings_halo_multiplicity | the name is Math::RiceMath::Cosmo::Settings->call('halo_multiplicity', ...) |
| perl | settings_halo_radius_kpc | the name is Math::RiceMath::Cosmo::Settings->call('halo_radius_kpc', ...) |
| perl | settings_info_count | the name is Math::RiceMath::Cosmo::Settings->info_count |
| perl | settings_lookback_time | the name is Math::RiceMath::Cosmo::Settings->call('lookback_time', ...) |
| perl | settings_luminosity_distance | the name is Math::RiceMath::Cosmo::Settings->call('luminosity_distance', ...) |
| perl | settings_luminosity_erg_s | the name is Math::RiceMath::Cosmo::Settings->call('luminosity_erg_s', ...) |
| perl | settings_proper_kpc_per_arcsec | the name is Math::RiceMath::Cosmo::Settings->call('proper_kpc_per_arcsec', ...) |
| perl | settings_set | the name is Math::RiceMath::Cosmo::Settings->set |
| perl | settings_set_named | the name is Math::RiceMath::Cosmo::Settings->set_named |
| perl | settings_set_with_sd | the name is Math::RiceMath::Cosmo::Settings->set($key, $value, $sd) |
| perl | settings_validate | the name is Math::RiceMath::Cosmo::Settings->validate |
| perl | settings_yaml | the name is Math::RiceMath::Cosmo::Settings->yaml |
| perl | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| perl | settings_*_f32 | the forms of this language come with its own task |
| perl | luminosity_erg_s_f32 | the forms of this language come with its own task |
| perl | flux_erg_s_cm2_f32 | the forms of this language come with its own task |
| perl | band_luminosity_erg_s_f32 | the forms of this language come with its own task |
| matlab | *_ratio | the forms of this language come with its own task |
| matlab | *_i64 | the forms of this language come with its own task |
| matlab | settings_*_f32 | the forms of this language come with its own task |
| matlab | luminosity_erg_s_f32 | the forms of this language come with its own task |
| matlab | flux_erg_s_cm2_f32 | the forms of this language come with its own task |
| matlab | band_luminosity_erg_s_f32 | the forms of this language come with its own task |
| excel | set_count | the worksheet WebAssembly API accepts named-set keys but exports no catalog count; a copied catalog could disagree with the loaded module |
| excel | set_key | the worksheet WebAssembly API accepts named-set keys but exports no indexed catalog enumeration; a copied catalog could disagree with the loaded module |
| excel | set_values_of | the C result includes asymmetric errors for seven fields; COSMO.COSMOLOGY_SET returns only nominal values because the worksheet WebAssembly ABI omits those errors |
| excel | settings_age | the worksheet API passes numeric cosmology ranges, not opaque mutable settings handles; use COSMO.AGE with an explicit cosmology range |
| excel | settings_angular_diameter_distance | the worksheet API passes numeric cosmology ranges, not opaque mutable settings handles; use COSMO.ANGULAR_DIAMETER_DISTANCE with an explicit cosmology range |
| excel | settings_apply_yaml | the worksheet API passes numeric cosmology ranges, not opaque mutable settings handles; applying text mutates a block with no worksheet dependency representation |
| excel | settings_comoving_distance | the worksheet API passes numeric cosmology ranges, not opaque mutable settings handles; use COSMO.COMOVING_DISTANCE with an explicit cosmology range |
| excel | settings_cosmology | the worksheet API passes numeric cosmology ranges, not opaque mutable settings handles; converting a block requires a settings handle; use COSMO.SET_PARAMS for a named model |
| excel | settings_default | the worksheet API passes numeric cosmology ranges, not opaque mutable settings handles; a settings block cannot be returned as a cell value |
| excel | settings_distance_modulus | the worksheet API passes numeric cosmology ranges, not opaque mutable settings handles; use COSMO.DISTANCE_MODULUS with an explicit cosmology range |
| excel | settings_fingerprint | the worksheet API passes numeric cosmology ranges, not opaque mutable settings handles; fingerprinting a block requires a settings handle |
| excel | settings_get | the worksheet API passes numeric cosmology ranges, not opaque mutable settings handles; a cell cannot identify the settings block to read |
| excel | settings_halo_concentration | the worksheet API passes numeric cosmology ranges, not opaque mutable settings handles; use COSMO.HALO_CONCENTRATION with an explicit relation key |
| excel | settings_halo_mass_msun | the worksheet API passes numeric cosmology ranges, not opaque mutable settings handles; use COSMO.HALO_MASS_MSUN with explicit model and overdensity inputs |
| excel | settings_halo_multiplicity | the worksheet API passes numeric cosmology ranges, not opaque mutable settings handles; use COSMO.HALO_MULTIPLICITY with an explicit relation key |
| excel | settings_halo_radius_kpc | the worksheet API passes numeric cosmology ranges, not opaque mutable settings handles; use COSMO.HALO_RADIUS_KPC with explicit model and overdensity inputs |
| excel | settings_info | the worksheet WebAssembly ABI exports no settings key metadata record, including units, bounds and citations |
| excel | settings_info_count | the worksheet WebAssembly ABI exports no settings metadata enumeration or count |
| excel | settings_lookback_time | the worksheet API passes numeric cosmology ranges, not opaque mutable settings handles; use COSMO.LOOKBACK_TIME with an explicit cosmology range |
| excel | settings_luminosity_distance | the worksheet API passes numeric cosmology ranges, not opaque mutable settings handles; use COSMO.LUMINOSITY_DISTANCE with an explicit cosmology range |
| excel | settings_luminosity_erg_s | the worksheet API passes numeric cosmology ranges, not opaque mutable settings handles; use COSMO.LUMINOSITY_ERG_S with an explicit cosmology range |
| excel | settings_proper_kpc_per_arcsec | the worksheet API passes numeric cosmology ranges, not opaque mutable settings handles; use COSMO.PROPER_KPC_PER_ARCSEC with an explicit cosmology range |
| excel | settings_set | the worksheet API passes numeric cosmology ranges, not opaque mutable settings handles; mutating a shared block has no worksheet dependency representation |
| excel | settings_set_named | the worksheet API passes numeric cosmology ranges, not opaque mutable settings handles; mutating a shared block has no worksheet dependency representation |
| excel | settings_set_with_sd | the worksheet API passes numeric cosmology ranges, not opaque mutable settings handles; mutating a shared block has no worksheet dependency representation |
| excel | settings_validate | the worksheet API passes numeric cosmology ranges, not opaque mutable settings handles; validating a block requires a settings handle |
| excel | settings_yaml | the worksheet API passes numeric cosmology ranges, not opaque mutable settings handles; serializing a block requires a settings handle |
| excel | *_ratio | the forms of this language come with its own task |
| excel | *_i64 | the forms of this language come with its own task |
| excel | settings_*_f32 | the forms of this language come with its own task |
| excel | luminosity_erg_s_f32 | the forms of this language come with its own task |
| excel | flux_erg_s_cm2_f32 | the forms of this language come with its own task |
| excel | band_luminosity_erg_s_f32 | the forms of this language come with its own task |
| excel-xll | settings_age | requires a caller-owned opaque C settings object; the XLL worksheet interface accepts numeric model ranges and exposes no settings object handles |
| excel-xll | settings_angular_diameter_distance | requires a caller-owned opaque C settings object; the XLL worksheet interface accepts numeric model ranges and exposes no settings object handles |
| excel-xll | settings_apply_yaml | requires a caller-owned opaque C settings object; the XLL worksheet interface accepts numeric model ranges and exposes no settings object handles |
| excel-xll | settings_comoving_distance | requires a caller-owned opaque C settings object; the XLL worksheet interface accepts numeric model ranges and exposes no settings object handles |
| excel-xll | settings_cosmology | requires a caller-owned opaque C settings object; the XLL worksheet interface accepts numeric model ranges and exposes no settings object handles |
| excel-xll | settings_default | initializes caller-owned opaque C settings memory; XLL cells carry numeric model ranges and expose no settings object handles |
| excel-xll | settings_distance_modulus | requires a caller-owned opaque C settings object; the XLL worksheet interface accepts numeric model ranges and exposes no settings object handles |
| excel-xll | settings_fingerprint | requires a caller-owned opaque C settings object; the XLL worksheet interface accepts numeric model ranges and exposes no settings object handles |
| excel-xll | settings_get | requires a caller-owned opaque C settings object; the XLL worksheet interface accepts numeric model ranges and exposes no settings object handles |
| excel-xll | settings_halo_concentration | requires a caller-owned opaque C settings object; the XLL worksheet interface accepts numeric model ranges and exposes no settings object handles |
| excel-xll | settings_halo_mass_msun | requires a caller-owned opaque C settings object; the XLL worksheet interface accepts numeric model ranges and exposes no settings object handles |
| excel-xll | settings_halo_multiplicity | requires a caller-owned opaque C settings object; the XLL worksheet interface accepts numeric model ranges and exposes no settings object handles |
| excel-xll | settings_halo_radius_kpc | requires a caller-owned opaque C settings object; the XLL worksheet interface accepts numeric model ranges and exposes no settings object handles |
| excel-xll | settings_lookback_time | requires a caller-owned opaque C settings object; the XLL worksheet interface accepts numeric model ranges and exposes no settings object handles |
| excel-xll | settings_luminosity_distance | requires a caller-owned opaque C settings object; the XLL worksheet interface accepts numeric model ranges and exposes no settings object handles |
| excel-xll | settings_luminosity_erg_s | requires a caller-owned opaque C settings object; the XLL worksheet interface accepts numeric model ranges and exposes no settings object handles |
| excel-xll | settings_proper_kpc_per_arcsec | requires a caller-owned opaque C settings object; the XLL worksheet interface accepts numeric model ranges and exposes no settings object handles |
| excel-xll | settings_set | requires a caller-owned opaque C settings object; the XLL worksheet interface accepts numeric model ranges and exposes no settings object handles |
| excel-xll | settings_set_named | requires a caller-owned opaque C settings object; the XLL worksheet interface accepts numeric model ranges and exposes no settings object handles |
| excel-xll | settings_set_with_sd | requires a caller-owned opaque C settings object; the XLL worksheet interface accepts numeric model ranges and exposes no settings object handles |
| excel-xll | settings_validate | requires a caller-owned opaque C settings object; the XLL worksheet interface accepts numeric model ranges and exposes no settings object handles |
| excel-xll | settings_yaml | requires a caller-owned opaque C settings object; the XLL worksheet interface accepts numeric model ranges and exposes no settings object handles |
| excel-xll | *_ratio | the forms of this language come with its own task |
| excel-xll | *_i64 | the forms of this language come with its own task |
| excel-xll | settings_*_f32 | the forms of this language come with its own task |
| excel-xll | luminosity_erg_s_f32 | the forms of this language come with its own task |
| excel-xll | flux_erg_s_cm2_f32 | the forms of this language come with its own task |
| excel-xll | band_luminosity_erg_s_f32 | the forms of this language come with its own task |
