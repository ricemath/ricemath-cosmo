package cosmo

import (
	"errors"
	"fmt"
	"math"
	"os"
	"regexp"
	"strings"
	"testing"
)

// replayInverse follows replay_inverse of tests/common/mod.rs: route O gives
// |y-z| <= k*eps*scale, a "-" oracle needs ErrNoValue, scale zero needs exactly zero, and
// NaN and infinite values need InvalidInputError named value.
func replayInverse[T Float](t *testing.T, function string, f func(*Cosmology[T], T) (T, error)) report {
	t.Helper()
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
		c, ok := models[field("model")]
		if !ok {
			t.Fatalf("unknown model %s", field("model"))
		}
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
	if r.rows == 0 {
		fail(function, "no rows")
	}
	for id := range used {
		c := models[id]
		for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
			_, err := f(&c, T(bad))
			var invalid *InvalidInputError
			if !errors.As(err, &invalid) || invalid.Name != "value" {
				fail(id, "value=%g: expected InvalidInput value, got %v", bad, err)
			}
		}
	}
	if len(failures) > 0 {
		t.Errorf("failed rows:\n%s", strings.Join(failures, "\n"))
	}
	return r
}

func inverseReplays[T Float](t *testing.T) {
	t.Helper()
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
	saturating := func(z float64) (float64, error) { return z / (1 + z), nil }
	if _, err := solveRising(saturating, 2); !errors.As(err, &noValue) {
		t.Errorf("saturating: %v", err)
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
	if err != error(want) {
		t.Errorf("got %v", err)
	}
}

func inverseModels(t *testing.T) []Cosmology[float64] {
	t.Helper()
	models := fixtureModels[float64](t)
	var list []Cosmology[float64]
	for _, id := range []string{"flat_lcdm_rad", "open_lcdm", "wcdm", "w0wa"} {
		c, ok := models[id]
		if !ok {
			t.Fatalf("missing model %s", id)
		}
		list = append(list, c)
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
			v, _ := ComovingDistance(&c, z)
			zr, err := RedshiftAtComovingDistance(&c, v)
			back, _ := ComovingDistance(&c, zr)
			if err != nil || math.Abs(back-v) > 64*0x1p-52*v {
				t.Errorf("model %d comoving z=%g: %g %v", i, z, back, err)
			}
			d, _ := LuminosityDistance(&c, z)
			zr, err = RedshiftAtLuminosityDistance(&c, d)
			back, _ = LuminosityDistance(&c, zr)
			if err != nil || math.Abs(back-d) > 64*0x1p-52*d {
				t.Errorf("model %d luminosity z=%g: %g %v", i, z, back, err)
			}
			zr, err = RedshiftAtDistanceModulus(&c, 5*math.Log10(d)+25)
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
		previous := 0.0
		for _, v := range []float64{1, 10, 100, 1e3, 1e4, 1e5} {
			zr, err := RedshiftAtLuminosityDistance(&c, v)
			if err != nil || zr <= previous {
				t.Errorf("model %d value=%g: %g %v", i, v, zr, err)
			}
			previous = zr
		}
	}
}

func TestEndpointsAndInputRules(t *testing.T) {
	for i, c := range inverseModels(t) {
		t0, _ := Age(&c, 0)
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
		_, err = RedshiftAtLookbackTime(&c, 2*t0)
		if !errors.Is(err, ErrNoValue) {
			t.Errorf("model %d lookback 2*t0: %v", i, err)
		}
		_, err = RedshiftAtAge(&c, 2*t0)
		if !errors.Is(err, ErrNoValue) {
			t.Errorf("model %d age 2*t0: %v", i, err)
		}
	}
}

// goFunctions maps each Rust function of src/lib.rs to its Go function.
var goFunctions = map[string]any{
	"e_function": EFunction[float64], "inv_e_function": InvEFunction[float64],
	"hubble_parameter": HubbleParameter[float64], "critical_density": CriticalDensity[float64],
	"dark_energy_density_scale": DarkEnergyDensityScale[float64], "dark_energy_w": DarkEnergyW[float64],
	"omega_curvature": OmegaCurvature[float64], "omega_dark_energy": OmegaDarkEnergy[float64],
	"omega_matter": OmegaMatter[float64], "omega_neutrino": OmegaNeutrino[float64],
	"omega_photon": OmegaPhoton[float64], "angular_diameter_distance": AngularDiameterDistance[float64],
	"comoving_distance": ComovingDistance[float64], "luminosity_distance": LuminosityDistance[float64],
	"angular_diameter_distance_between": AngularDiameterDistanceBetween[float64],
	"comoving_distance_between":         ComovingDistanceBetween[float64],
	"hubble_distance":                   HubbleDistance[float64], "transverse_comoving_distance": TransverseComovingDistance[float64],
	"age": Age[float64], "hubble_time": HubbleTime[float64], "lookback_time": LookbackTime[float64],
	"comoving_kpc_per_arcmin": ComovingKpcPerArcmin[float64], "distance_modulus": DistanceModulus[float64],
	"proper_kpc_per_arcmin": ProperKpcPerArcmin[float64], "comoving_volume": ComovingVolume[float64],
	"differential_comoving_volume": DifferentialComovingVolume[float64],
	"redshift_at_comoving_distance": RedshiftAtComovingDistance[float64],
	"redshift_at_luminosity_distance": RedshiftAtLuminosityDistance[float64],
	"redshift_at_distance_modulus": RedshiftAtDistanceModulus[float64],
	"redshift_at_lookback_time": RedshiftAtLookbackTime[float64], "redshift_at_age": RedshiftAtAge[float64],
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	text, err := os.ReadFile("../src/lib.rs")
	if err != nil {
		t.Fatal(err)
	}
	var code []string
	for _, line := range strings.Split(string(text), "\n") {
		if !strings.HasPrefix(strings.TrimSpace(line), "//") {
			code = append(code, line)
		}
	}
	skip := map[string]bool{"Error": true, "Float": true, "Cosmology": true, "DarkEnergy": true, "Radiation": true}
	rust := map[string]bool{}
	for _, m := range regexp.MustCompile(`pub use \w+::(\{[^}]*\}|\w+);`).FindAllStringSubmatch(strings.Join(code, "\n"), -1) {
		for _, name := range strings.Split(strings.Trim(m[1], "{}"), ",") {
			if name = strings.TrimSpace(name); name != "" && !skip[name] {
				rust[name] = true
			}
		}
	}
	for name := range rust {
		if goFunctions[name] == nil {
			t.Errorf("Rust function %s has no Go function", name)
		}
	}
	for name := range goFunctions {
		if !rust[name] {
			t.Errorf("Go map entry %s is not a Rust function of src/lib.rs", name)
		}
	}
	if len(rust) != 31 {
		t.Errorf("expected 31 Rust functions, found %d", len(rust))
	}
}
