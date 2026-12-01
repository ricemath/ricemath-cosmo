package cosmo

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-cosmo-rust/go/internal/fixture"
)

func rowNumber(t *testing.T, table *fixture.Table, row []string, name string) float64 {
	t.Helper()
	v, ok, err := fixture.Float(row[table.Col(name)])
	if err != nil || !ok {
		t.Fatalf("%s: invalid number %q: %v", name, row[table.Col(name)], err)
	}
	return v
}

func buildRow[T Float](t *testing.T, table *fixture.Table, row []string) (Cosmology[T], error) {
	t.Helper()
	g := func(name string) T { return T(rowNumber(t, table, row, name)) }
	de := Lambda[T]()
	switch row[table.Col("de")] {
	case "lambda":
	case "w":
		de = ConstantW(g("w0"))
	case "w0wa":
		de = W0Wa(g("w0"), g("wa"))
	default:
		t.Fatalf("unknown dark energy: %v", row)
	}
	rad := NewRadiation(g("t_cmb0"), g("n_eff"))
	if row[table.Col("kind")] == "flat" {
		return Flat(g("h0"), g("om0"), de, rad)
	}
	return NewCosmology(g("h0"), g("om0"), g("ode0"), de, rad)
}

func fixtureModels[T Float](t *testing.T) map[string]Cosmology[T] {
	t.Helper()
	table := read(t, "models"+map[bool]string{true: "_f32"}[is32[T]()]+".tsv")
	models := make(map[string]Cosmology[T])
	for _, row := range table.Rows {
		if row[table.Col("error")] != "-" {
			continue
		}
		c, err := buildRow[T](t, table, row)
		if err != nil {
			t.Fatal(err)
		}
		models[row[table.Col("id")]] = c
	}
	return models
}

func replayModels[T Float](t *testing.T) {
	t.Helper()
	table := read(t, "models"+map[bool]string{true: "_f32"}[is32[T]()]+".tsv")
	var failures []string
	bad := 0
	for _, row := range table.Rows {
		text := func(name string) string { return row[table.Col(name)] }
		n := func(name string) float64 { return rowNumber(t, table, row, name) }
		c, err := buildRow[T](t, table, row)
		if text("error") != "-" {
			bad++
			var invalid *InvalidInputError
			if !errors.As(err, &invalid) || invalid.Name != text("error") {
				failures = append(failures, fmt.Sprintf("%s: expected %s, got %v", text("id"), text("error"), err))
			}
			continue
		}
		if err != nil {
			failures = append(failures, fmt.Sprintf("%s: %v", text("id"), err))
			continue
		}
		or0 := n("ogamma0") + n("onu0")
		checks := [][3]float64{
			{float64(c.Ogamma0()), n("ogamma0"), n("ogamma0")},
			{float64(c.Onu0()), n("onu0"), n("onu0")},
			{float64(c.Ode0()), n("ode0_o"), 1 + n("om0") + or0},
			{float64(c.Ok0()), n("ok0_o"), 1 + n("om0") + n("ode0_o") + or0},
		}
		for i, check := range checks {
			if !(math.Abs(check[0]-check[1]) <= n("k")*float64(epsilon[T]())*check[2]) {
				failures = append(failures, fmt.Sprintf("%s: route O[%d]: %v", text("id"), i, check))
			}
		}
		flat := text("kind") == "flat"
		p := c.IsFlat() == flat && c.H0() == T(n("h0")) && c.Om0() == T(n("om0")) && c.Radiation() == NewRadiation(T(n("t_cmb0")), T(n("n_eff"))) && c.Or0() == c.Ogamma0()+c.Onu0()
		if flat {
			p = p && c.Ok0() == 0
		} else {
			p = p && c.Ode0() == T(n("ode0"))
		}
		if !p {
			failures = append(failures, text("id")+": route P getters or flat rule")
		}
	}
	if len(table.Rows) != 44 || bad != 20 {
		failures = append(failures, fmt.Sprintf("rows=%d errors=%d, want 44/20", len(table.Rows), bad))
	}
	if len(failures) > 0 {
		t.Errorf("model replay failures:\n%s", strings.Join(failures, "\n"))
	}
}

func TestModelsReplayF64(t *testing.T) { replayModels[float64](t) }
func TestModelsReplayF32(t *testing.T) { replayModels[float32](t) }

func TestFlatAndCurvedSums(t *testing.T) {
	models := fixtureModels[float64](t)
	c := models["flat_lcdm_rad"]
	if c.Ogamma0() <= 5.3e-5 || c.Ogamma0() >= 5.5e-5 || math.Abs(c.Onu0()/c.Ogamma0()-3.046*NeutrinoDensityPerPhotonDensity) >= 1e-15 || c.DarkEnergy() != Lambda[float64]() {
		t.Errorf("radiation: %v", c)
	}
	// The replay also checks the flat/curved sums and exact retained densities.
	replayModels[float64](t)
}

func TestBadInputsNameTheInput(t *testing.T) {
	_, err := Flat(70.0, 1.5, Lambda[float64](), NoRadiation[float64]())
	var invalid *InvalidInputError
	if !errors.As(err, &invalid) || invalid.Name != "om0" {
		t.Errorf("flat: %v", err)
	}
	_, err = Flat(float32(70), .3, Lambda[float32](), NewRadiation(float32(1e12), 0))
	if !errors.As(err, &invalid) || invalid.Name != "t_cmb0" {
		t.Errorf("overflow: %v", err)
	}
	// Both replays include every invalid-input case of the Rust model unit test.
	replayModels[float64](t)
	replayModels[float32](t)
}

func TestScaledE2AndDensity(t *testing.T) {
	checkScaledDensity[float64](t)
	checkScaledDensity[float32](t)
}

func checkScaledDensity[T Float](t *testing.T) {
	t.Helper()
	models := fixtureModels[T](t)
	for id, c := range models {
		size := float64(1 + c.Om0() + c.Ode0() + c.Or0())
		if math.Abs(float64(c.scaledE2(1))-1) > 8*float64(epsilon[T]())*size || math.Abs(float64(c.Om0()+c.Ode0()+c.Or0()+c.Ok0())-1) > 4*float64(epsilon[T]())*size {
			t.Errorf("%s: normalization or density sum", id)
		}
		if c.hubbleDistanceMpc() != fromF64[T](SpeedOfLightKMS)/c.H0() {
			t.Errorf("%s: Hubble distance", id)
		}
	}
	c := models["flat_lcdm_rad"]
	for _, de := range []DarkEnergy[T]{ConstantW(T(-1)), W0Wa(T(-1), T(0))} {
		twin := c
		twin.darkEnergy = de
		for _, a := range []T{1, .5, .01, 1e-6} {
			if math.Abs(float64(c.scaledE2(a)-twin.scaledE2(a))) > 4*float64(epsilon[T]())*float64(c.scaledE2(a)) {
				t.Errorf("equivalent dark energy at %v", a)
			}
		}
	}
	c.ode0, c.darkEnergy = 0, ConstantW(T(2))
	if c.scaledE2(0) != c.Or0() {
		t.Error("zero dark energy must skip singular term")
	}
}

func TestModelFloatHelpers(t *testing.T) {
	nan := math.NaN()
	if fmin(nan, 2) != 2 || !math.IsNaN(fmin(2, nan)) || fmax(nan, 2) != 2 || !math.IsNaN(fmax(2, nan)) || fmin(1., 2.) != 1 || fmax(2., 1.) != 2 {
		t.Error("min/max NaN order")
	}
	values := []float64{sqrt(4.), cbrt(8.), exp(0.), expm1(0.), ln(1.), ln1p(0.), log10(100.), powf(2., 3.), sin(0.), cos(0.), sinh(0.), cosh(0.), asin(0.), asinh(0.)}
	want := []float64{2, 2, 1, 0, 0, 0, 2, 8, 0, 1, 0, 1, 0, 0}
	for i, v := range values {
		if v != want[i] {
			t.Errorf("wrapper %d: %v", i, v)
		}
	}
	if isFinite(nan) || isFinite(math.Inf(1)) || !isFinite(0.) {
		t.Error("finite flags")
	}
	if DarkEnergyLambda.String() != "Lambda" || DarkEnergyConstantW.String() != "ConstantW" || DarkEnergyW0Wa.String() != "W0Wa" || DarkEnergyKind(-1).String() != "unknown" {
		t.Error("dark energy names")
	}
}
