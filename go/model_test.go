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
	switch row[table.Col("kind")] {
	case "flat":
		return Flat(g("h0"), g("om0"), de, rad)
	case "curved":
		return NewCosmology(g("h0"), g("om0"), g("ode0"), de, rad)
	default:
		t.Fatalf("unknown model kind: %v", row)
	}
	return Cosmology[T]{}, nil
}

func modelTable[T Float](t *testing.T) *fixture.Table {
	t.Helper()
	if is32[T]() {
		return read(t, "models_f32.tsv")
	}
	return read(t, "models.tsv")
}

func fixtureModels[T Float](t *testing.T) map[string]Cosmology[T] {
	t.Helper()
	table := modelTable[T](t)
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
	table := modelTable[T](t)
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
	c, err := Flat(70.0, 0.3, Lambda[float64](), NoRadiation[float64]())
	if err != nil || c.Ode0() != 0.7 || c.Ok0() != 0 || c.Or0() != 0 || !c.IsFlat() {
		t.Fatalf("flat: %v %v", c, err)
	}
	c, err = NewCosmology(70.0, 0.25, 0.5, Lambda[float64](), NoRadiation[float64]())
	if err != nil || c.Ode0() != 0.5 || c.Ok0() != 0.25 || c.IsFlat() {
		t.Fatalf("curved: %v %v", c, err)
	}
	c, err = Flat(67.5, 0.31, Lambda[float64](), NewRadiation(2.725, 3.046))
	if err != nil || c.Ogamma0() <= 5.3e-5 || c.Ogamma0() >= 5.5e-5 || math.Abs(c.Onu0()/c.Ogamma0()-3.046*NeutrinoDensityPerPhotonDensity) >= 1e-15 || c.DarkEnergy() != Lambda[float64]() {
		t.Errorf("radiation: %v %v", c, err)
	}
}

func TestBadInputsNameTheInput(t *testing.T) {
	l, r := Lambda[float64](), NoRadiation[float64]()
	cases := []struct {
		h, om, ode float64
		de         DarkEnergy[float64]
		rad        Radiation[float64]
		name       string
	}{
		{0, .3, 0, l, r, "h0"}, {math.NaN(), .3, 0, l, r, "h0"},
		{70, -.1, 0, l, r, "om0"}, {70, 1.5, 0, l, r, "om0"},
		{70, .3, -.7, l, r, "ode0"}, {70, .3, math.Inf(1), l, r, "ode0"},
		{70, .3, 0, l, NewRadiation(-1.0, 3.0), "t_cmb0"}, {70, .3, 0, l, NewRadiation(2.7, math.NaN()), "n_eff"},
		{70, .3, 0, ConstantW(math.NaN()), r, "w"}, {70, .3, 0, W0Wa(-1.0, math.Inf(1)), r, "wa"}, {70, .3, 0, W0Wa(math.NaN(), 0.0), r, "w0"},
		{70, .3, 0, l, NewRadiation(math.MaxFloat64, 3.0), "t_cmb0"}, {math.SmallestNonzeroFloat64, .3, 0, l, NewRadiation(2.7, 3.0), "t_cmb0"},
	}
	for _, tc := range cases {
		var err error
		if tc.name == "ode0" {
			_, err = NewCosmology(tc.h, tc.om, tc.ode, tc.de, tc.rad)
		} else {
			_, err = Flat(tc.h, tc.om, tc.de, tc.rad)
		}
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != tc.name {
			t.Errorf("%+v: %v", tc, err)
		}
	}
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
	for _, a := range []T{1, .5, .001} {
		c := models["flat_lcdm"]
		w, err := Flat(c.H0(), c.Om0(), ConstantW(T(-1)), c.Radiation())
		if err != nil {
			t.Fatal(err)
		}
		wa, err := Flat(c.H0(), c.Om0(), W0Wa(T(-1), T(0)), c.Radiation())
		if err != nil {
			t.Fatal(err)
		}
		if math.Abs(float64(c.scaledE2(a)-w.scaledE2(a))) > 4*float64(epsilon[T]()) || math.Abs(float64(c.scaledE2(a)-wa.scaledE2(a))) > 4*float64(epsilon[T]()) {
			t.Errorf("equivalent dark energy at %v", a)
		}
	}
}
