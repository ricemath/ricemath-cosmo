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
