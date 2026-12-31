package cosmo

import (
	"errors"
	"fmt"
	"io/fs"
	"math"
	"regexp"
	"strings"
	"testing"
)

// replayInverse follows replay_inverse of tests/common/mod.rs: route O gives
// |y-z| <= k*eps*scale, a "-" oracle needs ErrNoValue, scale zero needs exactly zero, and
// NaN and infinite values need InvalidInputError named value.
func replayInverse[T Float](t *testing.T, function string, f func(*Cosmology[T], T) (T, error)) report {
	table := replayTable[T](t, "inverse")
	models := fixtureModels[T](t)
	var r report
	var failures []string
	used := map[string]bool{}
	fail := func(at, format string, args ...any) {
		failures = append(failures, at+": "+fmt.Sprintf(format, args...))
	}
	for _, row := range table.Rows {
		field := func(name string) string { return row[table.Col(name)] }
		if field("function") != function {
			continue
		}
		c := models[field("model")]
		used[field("model")] = true
		at := fmt.Sprintf("%s value=%s", field("model"), field("value"))
		r.rows++
		got, err := f(&c, T(rowNumber(t, table, row, "value")))
		if field("z") == "-" {
			r.errorRows++
			if !errors.Is(err, ErrNoValue) {
				fail(at, "expected NoValue, got %v, %v", got, err)
			}
			continue
		}
		z, scale := rowNumber(t, table, row, "z"), rowNumber(t, table, row, "scale")
		unit := float64(epsilon[T]()) * scale
		bound, y := rowNumber(t, table, row, "k")*unit, float64(got)
		if err != nil {
			fail(at, "expected %g, got error %v", z, err)
			continue
		}
		if unit > 0 {
			r.worst = math.Max(r.worst, math.Abs(y-z)/unit)
		}
		if !(math.Abs(y-z) <= bound) || (scale == 0 && y != 0) {
			fail(at, "route O: got %g, oracle %g, bound %g", y, z, bound)
		}
	}
	for id := range used {
		c := models[id]
		for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
			if err := badValueError(&c, f, bad); err != nil {
				fail(id, "value=%g: %v", bad, err)
			}
		}
	}
	if len(failures) > 0 {
		t.Errorf("failed rows:\n%s", strings.Join(failures, "\n"))
	}
	return r
}

// badValueError returns a complaint unless f rejects bad with InvalidInputError named value.
func badValueError[T Float](c *Cosmology[T], f func(*Cosmology[T], T) (T, error), bad float64) error {
	_, err := f(c, T(bad))
	var invalid *InvalidInputError
	if !errors.As(err, &invalid) || invalid.Name != "value" {
		return fmt.Errorf("expected InvalidInput value, got %w", err)
	}
	return nil
}

func inverseReplays[T Float](t *testing.T) {
	for _, v := range []struct {
		name         string
		f            func(*Cosmology[T], T) (T, error)
		rows, errors int
	}{
		{"redshift_at_comoving_distance", RedshiftAtComovingDistance[T], 63, 7},
		{"redshift_at_luminosity_distance", RedshiftAtLuminosityDistance[T], 56, 0},
		{"redshift_at_distance_modulus", RedshiftAtDistanceModulus[T], 49, 0},
		{"redshift_at_lookback_time", RedshiftAtLookbackTime[T], 63, 7},
		{"redshift_at_age", RedshiftAtAge[T], 56, 7},
	} {
		if r := replayInverse(t, v.name, v.f); r.rows != v.rows || r.errorRows != v.errors {
			t.Errorf("%s: %+v", v.name, r)
		}
	}
}

func TestInverseReplaysTheFixtures(t *testing.T) {
	inverseReplays[float64](t)
	inverseReplays[float32](t)
}

func TestRisingSolverRootsAndZeroBoundary(t *testing.T) {
	z, err := solveRising(func(z float64) (float64, error) { return z*z + z, nil }, 6)
	if err != nil || math.Abs(z-2) > 8*0x1p-52 {
		t.Errorf("root: %g %v", z, err)
	}
	line := func(z float64) (float64, error) { return z + 3, nil }
	if z, err := solveRising(line, 3); z != 0 || err != nil {
		t.Errorf("zero boundary: %g %v", z, err)
	}
	if _, err := solveRising(line, 2); !errors.Is(err, ErrNoValue) {
		t.Errorf("below zero: %v", err)
	}
}

func TestRisingSolverSearchLimit(t *testing.T) {
	identity := func(z float64) (float64, error) { return z, nil }
	if z, err := solveRising(identity, 9e11); err != nil || math.Abs(z-9e11) > 4e-4 {
		t.Errorf("9e11: %g %v", z, err)
	}
	var noValue *NoValueError
	if _, err := solveRising(identity, 2e12); !errors.As(err, &noValue) {
		t.Errorf("2e12: %v", err)
	}
}

func TestRisingSolverPropagatesErrors(t *testing.T) {
	want := &NoConvergenceError{Reason: "test"}
	_, err := solveRising(func(z float64) (float64, error) {
		if z > 0.5 {
			return 0, want
		}
		return z, nil
	}, 10)
	if !errors.Is(err, want) {
		t.Errorf("got %v", err)
	}
}

func inverseModels(t *testing.T) []Cosmology[float64] {
	t.Helper()
	models := fixtureModels[float64](t)
	list := make([]Cosmology[float64], 0, 4)
	for _, id := range []string{"flat_lcdm_rad", "open_lcdm", "wcdm", "w0wa"} {
		list = append(list, models[id])
	}
	return list
}

func wantInvalidValue(t *testing.T, what string, err error) {
	t.Helper()
	var invalid *InvalidInputError
	if !errors.As(err, &invalid) || invalid.Name != "value" {
		t.Errorf("%s: expected InvalidInput value, got %v", what, err)
	}
}

func TestForwardRoundTripsAndInputRules(t *testing.T) {
	for i, c := range inverseModels(t) {
		for _, z := range []float64{1e-6, 0.3, 2.5, 50} {
			v, errV := ComovingDistance(&c, z)
			zr, errZ := RedshiftAtComovingDistance(&c, v)
			back, errB := ComovingDistance(&c, zr)
			if err := errors.Join(errV, errZ, errB); err != nil || math.Abs(back-v) > 64*0x1p-52*v {
				t.Errorf("model %d comoving z=%g: %g %v", i, z, back, err)
			}
			d, errD := LuminosityDistance(&c, z)
			zr, errZ = RedshiftAtLuminosityDistance(&c, d)
			back, errB = LuminosityDistance(&c, zr)
			if err := errors.Join(errD, errZ, errB); err != nil || math.Abs(back-d) > 64*0x1p-52*d {
				t.Errorf("model %d luminosity z=%g: %g %v", i, z, back, err)
			}
			zr, err := RedshiftAtDistanceModulus(&c, 5*math.Log10(d)+25)
			if err != nil || math.Abs(zr-z) > 1e-11*z {
				t.Errorf("model %d modulus z=%g: %g %v", i, z, zr, err)
			}
		}
		_, err := RedshiftAtComovingDistance(&c, -1)
		wantInvalidValue(t, "comoving", err)
		_, err = RedshiftAtLuminosityDistance(&c, -1)
		wantInvalidValue(t, "luminosity", err)
		if zr, err := RedshiftAtDistanceModulus(&c, -5); err != nil || zr <= 0 || zr >= 1e-8 {
			t.Errorf("model %d modulus -5: %g %v", i, zr, err)
		}
		if _, err := RedshiftAtDistanceModulus(&c, math.MaxFloat64); !errors.Is(err, ErrNoValue) {
			t.Errorf("model %d huge modulus: %v", i, err)
		}
	}
}

func TestEndpointsAndInputRules(t *testing.T) {
	for i, c := range inverseModels(t) {
		t0, errAge := Age(&c, 0)
		if errAge != nil {
			t.Fatalf("model %d age today: %v", i, errAge)
		}
		if z, err := RedshiftAtLookbackTime(&c, 0); z != 0 || err != nil {
			t.Errorf("model %d lookback 0: %g %v", i, z, err)
		}
		if z, err := RedshiftAtAge(&c, t0); z != 0 || err != nil {
			t.Errorf("model %d age today: %g %v", i, z, err)
		}
		_, err := RedshiftAtLookbackTime(&c, -1)
		wantInvalidValue(t, "lookback -1", err)
		_, err = RedshiftAtAge(&c, 0)
		wantInvalidValue(t, "age 0", err)
		_, err = RedshiftAtAge(&c, -1)
		wantInvalidValue(t, "age -1", err)
		if _, err = RedshiftAtLookbackTime(&c, 2*t0); !errors.Is(err, ErrNoValue) {
			t.Errorf("model %d lookback 2*t0: %v", i, err)
		}
		if _, err = RedshiftAtAge(&c, 2*t0); !errors.Is(err, ErrNoValue) {
			t.Errorf("model %d age 2*t0: %v", i, err)
		}
	}
}

// goFunctions maps each Rust function of src/lib.rs to its Go function.
var goFunctions = [][2]any{
	{"e_function", EFunction[float64]},
	{"inv_e_function", InvEFunction[float64]},
	{"hubble_parameter", HubbleParameter[float64]},
	{"critical_density", CriticalDensity[float64]},
	{"dark_energy_density_scale", DarkEnergyDensityScale[float64]},
	{"dark_energy_w", DarkEnergyW[float64]},
	{"omega_curvature", OmegaCurvature[float64]},
	{"omega_dark_energy", OmegaDarkEnergy[float64]},
	{"omega_matter", OmegaMatter[float64]},
	{"omega_neutrino", OmegaNeutrino[float64]},
	{"omega_photon", OmegaPhoton[float64]},
	{"angular_diameter_distance", AngularDiameterDistance[float64]},
	{"comoving_distance", ComovingDistance[float64]},
	{"luminosity_distance", LuminosityDistance[float64]},
	{"angular_diameter_distance_between", AngularDiameterDistanceBetween[float64]},
	{"comoving_distance_between", ComovingDistanceBetween[float64]},
	{"hubble_distance", HubbleDistance[float64]},
	{"transverse_comoving_distance", TransverseComovingDistance[float64]},
	{"age", Age[float64]},
	{"hubble_time", HubbleTime[float64]},
	{"lookback_time", LookbackTime[float64]},
	{"comoving_kpc_per_arcmin", ComovingKpcPerArcmin[float64]},
	{"distance_modulus", DistanceModulus[float64]},
	{"proper_kpc_per_arcmin", ProperKpcPerArcmin[float64]},
	{"comoving_volume", ComovingVolume[float64]},
	{"differential_comoving_volume", DifferentialComovingVolume[float64]},
	{"redshift_at_comoving_distance", RedshiftAtComovingDistance[float64]},
	{"redshift_at_luminosity_distance", RedshiftAtLuminosityDistance[float64]},
	{"redshift_at_distance_modulus", RedshiftAtDistanceModulus[float64]},
	{"redshift_at_lookback_time", RedshiftAtLookbackTime[float64]},
	{"redshift_at_age", RedshiftAtAge[float64]},
	{"virial_overdensity_bn98", VirialOverdensityBn98[float64]},
	{"halo_radius_kpc", HaloRadiusKpc[float64]},
	{"halo_mass_msun", HaloMassMsun[float64]},
	{"nfw_density_msun_kpc3", NfwDensityMsunKpc3[float64]},
	{"nfw_enclosed_mass_msun", NfwEnclosedMassMsun[float64]},
	{"nfw_circular_velocity_km_s", NfwCircularVelocityKmS[float64]},
	{"nfw_potential_km2_s2", NfwPotentialKm2S2[float64]},
	{"nfw_convert_concentration", NfwConvertConcentration[float64]},
	{"halo_concentration", HaloConcentration[float64]},
	{"halo_multiplicity", HaloMultiplicity[float64]},
	{"proper_kpc_per_arcsec", ProperKpcPerArcsec[float64]},
	{"lookback_time_between", LookbackTimeBetween[float64]},
	{"survey_comoving_volume", SurveyComovingVolume[float64]},
	{"luminosity_erg_s", LuminosityErgS},
	{"flux_erg_s_cm2", FluxErgSCm2},
	{"band_luminosity_erg_s", BandLuminosityErgS},
}

// pendingGo lists the Rust functions that Go does not have yet. The Go row for uncertain numbers
// empties it. The test fails when a Rust function is missing in Go and not in this list, and also
// when a name in this list has a Go function or is no longer in Rust.
var pendingGo = map[string]bool{
	"power_spectrum_eh98_u":                       true,
	"power_spectrum_eh98_propagate":               true,
	"sigma8_from_amplitude_u":                     true,
	"sigma8_from_amplitude_propagate":             true,
	"amplitude_from_sigma8_u":                     true,
	"amplitude_from_sigma8_propagate":             true,
	"sound_horizon_u":                             true,
	"sound_horizon_propagate":                     true,
	"transfer_eh98_propagate":                     true,
	"transfer_eh98_u":                             true,
	"transfer_eh98_nowiggle_propagate":            true,
	"transfer_eh98_nowiggle_u":                    true,
	"comoving_volume_between_propagate":           true,
	"angular_diameter_distance_between_propagate": true,
	"angular_diameter_distance_between_u":         true,
	"comoving_distance_between_propagate":         true,
	"comoving_distance_between_u":                 true,
	"comoving_volume_between_u":                   true,
	"transverse_comoving_distance_propagate":      true,
	"transverse_comoving_distance_u":              true,
	"particle_horizon_propagate":                  true,
	"particle_horizon_u":                          true,
	"comoving_volume_propagate":                   true,
	"comoving_volume_u":                           true,
	"differential_comoving_volume_propagate":      true,
	"differential_comoving_volume_u":              true,
	"age_propagate":                               true,
	"age_u":                                       true,
	"angular_diameter_distance_propagate":         true,
	"angular_diameter_distance_u":                 true,
	"comoving_distance_propagate":                 true,
	"comoving_distance_u":                         true,
	"comoving_kpc_per_arcmin_propagate":           true,
	"comoving_kpc_per_arcmin_u":                   true,
	"critical_density_propagate":                  true,
	"critical_density_u":                          true,
	"dark_energy_density_scale_propagate":         true,
	"dark_energy_density_scale_u":                 true,
	"dark_energy_w_propagate":                     true,
	"dark_energy_w_u":                             true,
	"distance_modulus_propagate":                  true,
	"distance_modulus_u":                          true,
	"e_function_propagate":                        true,
	"e_function_u":                                true,
	"growth_factor_propagate":                     true,
	"growth_factor_u":                             true,
	"growth_rate_propagate":                       true,
	"growth_rate_u":                               true,
	"hubble_parameter_propagate":                  true,
	"hubble_parameter_u":                          true,
	"inv_e_function_propagate":                    true,
	"inv_e_function_u":                            true,
	"lookback_time_propagate":                     true,
	"lookback_time_u":                             true,
	"luminosity_distance_propagate":               true,
	"luminosity_distance_u":                       true,
	"omega_curvature_propagate":                   true,
	"omega_curvature_u":                           true,
	"omega_dark_energy_propagate":                 true,
	"omega_dark_energy_u":                         true,
	"omega_matter_propagate":                      true,
	"omega_matter_u":                              true,
	"omega_neutrino_propagate":                    true,
	"omega_neutrino_u":                            true,
	"omega_photon_propagate":                      true,
	"omega_photon_u":                              true,
	"proper_kpc_per_arcmin_propagate":             true,
	"proper_kpc_per_arcmin_u":                     true,
	"redshift_at_age_propagate":                   true,
	"redshift_at_age_u":                           true,
	"redshift_at_comoving_distance_propagate":     true,
	"redshift_at_comoving_distance_u":             true,
	"redshift_at_distance_modulus_propagate":      true,
	"redshift_at_distance_modulus_u":              true,
	"redshift_at_lookback_time_propagate":         true,
	"redshift_at_lookback_time_u":                 true,
	"redshift_at_luminosity_distance_propagate":   true,
	"redshift_at_luminosity_distance_u":           true,
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	text := repoFile(t, "src/lib.rs")
	skip := map[string]bool{"Error": true, "Float": true, "Cosmology": true, "DarkEnergy": true, "Radiation": true, "ExactNumber": true, "Fraction": true}
	rust := map[string]bool{}
	for _, m := range regexp.MustCompile(`pub use \w+::(\{[^}]*\}|\w+);`).FindAllStringSubmatch(string(text), -1) {
		for _, name := range strings.Split(strings.Trim(m[1], "{}"), ",") {
			if name = strings.TrimSpace(name); name != "" && !skip[name] && m[0] != "" && !strings.HasPrefix(m[0], "pub use uncertain::") {
				rust[name] = true
			}
		}
	}
	// The forms of src/generated/ follow their plain function and reach Go in their own tasks.
	generated := regexp.MustCompile(`(?m)^pub fn (\w+)`)
	files, err := fs.ReadDir(repoDir(t, "src/generated"), ".")
	if err != nil {
		t.Fatal(err)
	}
	for _, f := range files {
		if strings.HasSuffix(f.Name(), ".rs") {
			for _, m := range generated.FindAllStringSubmatch(string(repoFile(t, "src/generated/"+f.Name())), -1) {
				delete(rust, m[1])
			}
		}
	}
	ported := map[string]bool{}
	for _, entry := range goFunctions {
		name, isName := entry[0].(string)
		if !isName {
			t.Fatalf("Go entry %v has no function name", entry)
		}
		ported[name] = true
		if !rust[name] {
			t.Errorf("Go entry %s is not a Rust function of src/lib.rs", name)
		}
	}
	for name := range rust {
		if !ported[name] && !pendingGo[name] {
			t.Errorf("Rust function %s has no Go function", name)
		}
	}
	for name := range pendingGo {
		if ported[name] {
			t.Errorf("pendingGo name %s has a Go function: remove it from the list", name)
		}
		if !rust[name] {
			t.Errorf("pendingGo name %s is not a Rust function of src/lib.rs", name)
		}
	}
}
