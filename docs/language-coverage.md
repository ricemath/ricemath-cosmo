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
| r | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| r | settings_*_f32 | the forms of this language come with its own task |
| r | luminosity_erg_s_f32 | the forms of this language come with its own task |
| r | flux_erg_s_cm2_f32 | the forms of this language come with its own task |
| r | band_luminosity_erg_s_f32 | the forms of this language come with its own task |
| java | *_ratio | the forms of this language come with its own task |
| java | *_i64 | the forms of this language come with its own task |
| java | settings_*_f32 | the forms of this language come with its own task |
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
| excel | *_ratio | the forms of this language come with its own task |
| excel | *_i64 | the forms of this language come with its own task |
| excel | settings_*_f32 | the forms of this language come with its own task |
| excel | luminosity_erg_s_f32 | the forms of this language come with its own task |
| excel | flux_erg_s_cm2_f32 | the forms of this language come with its own task |
| excel | band_luminosity_erg_s_f32 | the forms of this language come with its own task |
| excel-xll | *_ratio | the forms of this language come with its own task |
| excel-xll | *_i64 | the forms of this language come with its own task |
| excel-xll | settings_*_f32 | the forms of this language come with its own task |
| excel-xll | luminosity_erg_s_f32 | the forms of this language come with its own task |
| excel-xll | flux_erg_s_cm2_f32 | the forms of this language come with its own task |
| excel-xll | band_luminosity_erg_s_f32 | the forms of this language come with its own task |
