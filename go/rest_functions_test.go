package cosmo

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"

	"ricemath.com/cosmo/internal/fixture"
)

// The reference files of tests/data are read in place, as the Rust tests read them.

func dataTable(t *testing.T, name string) *fixture.Table {
	t.Helper()
	table, err := fixture.ReadFS(repoDir(t, "tests/data"), name)
	if err != nil {
		t.Fatal(err)
	}
	return table
}

func num(t *testing.T, s string) float64 {
	t.Helper()
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		t.Fatalf("number %q: %v", s, err)
	}
	return v
}

func epsOf[T Float]() float64 {
	if is32[T]() {
		return math.Pow(2, -23)
	}
	return math.Pow(2, -52)
}

// checkOutcome compares a result with the "o" field: a number within bound, "-" for
// NoValueError, or the name of the invalid input. It reports whether a number was compared.
func checkOutcome(t *testing.T, at, o string, y float64, err error, bound float64) bool {
	t.Helper()
	o = strings.TrimPrefix(o, "InvalidInput:")
	switch o {
	case "-":
		if !errors.Is(err, ErrNoValue) {
			t.Errorf("%s: want NoValueError, got %v", at, err)
		}
		return false
	case "c", "z", "z1", "z2", "ob0":
		var in *InvalidInputError
		if !errors.As(err, &in) || in.Name != o {
			t.Errorf("%s: want InvalidInputError for %s, got %v", at, o, err)
		}
		return false
	}
	if err != nil {
		t.Errorf("%s: %v", at, err)
		return false
	}
	if want := num(t, o); math.Abs(y-want) > bound {
		t.Errorf("%s: got %v want %v bound %v", at, y, want, bound)
	}
	return true
}

func replayRest[T Float](t *testing.T, file string, nValues int, call func(c *Cosmology[T], row func(string) string) (T, error)) {
	t.Helper()
	table := dataTable(t, file)
	models := fixtureModels[T](t)
	compared := 0
	for i, row := range table.Rows {
		field := func(n string) string { return row[table.Col(n)] }
		c, ok := models[field("model")]
		if !ok {
			continue
		}
		y, err := call(&c, field)
		bound := 0.0
		if field("scale") != "-" {
			bound = num(t, field("k")) * epsOf[T]() * num(t, field("scale"))
		}
		if checkOutcome(t, file+" row "+strconv.Itoa(i), field("o"), float64(y), err, bound) {
			compared++
		}
	}
	if compared < nValues {
		t.Errorf("%s: compared %d values, want at least %d", file, compared, nValues)
	}
}

func TestGrowthReplaysTheFixtures(t *testing.T) {
	run := func(t *testing.T, file string) {
		_ = t
		_ = file
	}
	_ = run
	growth := func(c *Cosmology[float64], row func(string) string) (float64, error) {
		z := num(t, row("z"))
		if row("function") == "growth_rate" {
			return GrowthRate(c, z)
		}
		return GrowthFactor(c, z)
	}
	growth32 := func(c *Cosmology[float32], row func(string) string) (float32, error) {
		z := float32(num(t, row("z")))
		if row("function") == "growth_rate" {
			return GrowthRate(c, z)
		}
		return GrowthFactor(c, z)
	}
	replayRest(t, "growth.tsv", 20, growth)
	replayRest(t, "growth_f32.tsv", 20, growth32)
}

func TestHorizonsReplayTheFixtures(t *testing.T) {
	replayRest(t, "horizon.tsv", 20, func(c *Cosmology[float64], row func(string) string) (float64, error) {
		return ParticleHorizon(c, num(t, row("z")))
	})
	replayRest(t, "horizon_f32.tsv", 20, func(c *Cosmology[float32], row func(string) string) (float32, error) {
		return ParticleHorizon(c, float32(num(t, row("z"))))
	})
	replayRest(t, "sound_horizon.tsv", 20, func(c *Cosmology[float64], row func(string) string) (float64, error) {
		return SoundHorizon(c, num(t, row("ob0")), num(t, row("z")))
	})
	replayRest(t, "sound_horizon_f32.tsv", 20, func(c *Cosmology[float32], row func(string) string) (float32, error) {
		return SoundHorizon(c, float32(num(t, row("ob0"))), float32(num(t, row("z"))))
	})
}

func TestComovingVolumeBetweenReplaysTheFixtures(t *testing.T) {
	replayRest(t, "volume_between.tsv", 20, func(c *Cosmology[float64], row func(string) string) (float64, error) {
		return ComovingVolumeBetween(c, num(t, row("z1")), num(t, row("z2")))
	})
	replayRest(t, "volume_between_f32.tsv", 20, func(c *Cosmology[float32], row func(string) string) (float32, error) {
		return ComovingVolumeBetween(c, float32(num(t, row("z1"))), float32(num(t, row("z2"))))
	})
}

func TestRestFunctionsRefuseInvalidInput(t *testing.T) {
	c, err := Flat(70.0, 0.3, Lambda[float64](), NoRadiation[float64]())
	if err != nil {
		t.Fatal(err)
	}
	nan := math.NaN()
	cases := []struct {
		name string
		call func() error
		want string
	}{
		{"growth_factor", func() error { _, e := GrowthFactor(&c, -1); return e }, "z"},
		{"growth_rate", func() error { _, e := GrowthRate(&c, nan); return e }, "z"},
		{"particle_horizon", func() error { _, e := ParticleHorizon(&c, -1); return e }, "z"},
		{"sound_horizon", func() error { _, e := SoundHorizon(&c, 0.5, 1); return e }, "ob0"},
		{"comoving_volume_between", func() error { _, e := ComovingVolumeBetween(&c, 2, 1); return e }, "z2"},
		{"recombination_redshift_hs96", func() error { _, e := RecombinationRedshiftHS96(0.001, 0.143); return e }, "baryon_h2"},
		{"drag_redshift_eh98", func() error { _, e := DragRedshiftEH98(0.0224, 0.5); return e }, "matter_h2"},
		{"transfer_eh98", func() error { _, e := TransferEH98(-1, 0.3, 0.05, 0.7, 2.725); return e }, "k"},
		{"transfer_eh98_nowiggle", func() error { _, e := TransferEH98NoWiggle(1, 0.3, 0.4, 0.7, 2.725); return e }, "omega_b"},
		{"power_spectrum_eh98", func() error { _, e := PowerSpectrumEH98(&c, 0.1, -1, 0.96, 1, 0.05, 2.725); return e }, "z"},
		{"sigma8_from_amplitude", func() error { _, e := Sigma8FromAmplitude(&c, 0.96, -1, 0.05, 2.725); return e }, "amplitude"},
		{"amplitude_from_sigma8", func() error { _, e := AmplitudeFromSigma8(&c, 0.96, 0, 0.05, 2.725); return e }, "sigma8"},
	}
	for _, tc := range cases {
		var in *InvalidInputError
		if callErr := tc.call(); !errors.As(callErr, &in) || in.Name != tc.want || !errors.Is(callErr, ErrInvalidInput) {
			t.Errorf("%s: got %v, want InvalidInputError for %s", tc.name, callErr, tc.want)
		}
	}
	// A model with a wall of dark energy other than Lambda is refused by the growth functions.
	w, err := Flat(70.0, 0.3, ConstantW(-0.9), NoRadiation[float64]())
	if err != nil {
		t.Fatal(err)
	}
	var in *InvalidInputError
	if _, err := GrowthFactor(&w, 1); !errors.As(err, &in) || in.Name != "c" {
		t.Errorf("growth with constant w: %v", err)
	}
}

func TestRecombinationReplaysTheFixtures(t *testing.T) {
	table := dataTable(t, "recombination.tsv")
	n := 0
	for _, row := range table.Rows {
		field := func(name string) string { return row[table.Col(name)] }
		check := func(precision string, f func(wb, wm float64) (float64, error), f32 func(wb, wm float32) (float32, error)) {
			var y, eps float64
			var err error
			wb, wm := num(t, field("baryon_h2")), num(t, field("matter_h2"))
			if precision == "f64" {
				y, err = f(wb, wm)
				eps = epsOf[float64]()
			} else {
				var y32 float32
				y32, err = f32(float32(wb), float32(wm))
				y, eps = float64(y32), epsOf[float32]()
			}
			o := num(t, field("o"))
			if err != nil || math.Abs(y-o) > num(t, field("k"))*eps*math.Abs(o) {
				t.Errorf("%v: got %v, %v", row, y, err)
			}
			n++
		}
		if field("function") == "recombination_redshift_hs96" {
			check(field("type"), RecombinationRedshiftHS96[float64], RecombinationRedshiftHS96[float32])
		} else {
			check(field("type"), DragRedshiftEH98[float64], DragRedshiftEH98[float32])
		}
	}
	if n != 180 {
		t.Errorf("rows: %d", n)
	}
}

func TestTransferReplaysTheFixture(t *testing.T) {
	table := dataTable(t, "transfer_eh98.tsv")
	for _, row := range table.Rows {
		g := func(name string) float64 { return num(t, row[table.Col(name)]) }
		var y float64
		var err error
		if row[table.Col("function")] == "transfer_eh98" {
			y, err = TransferEH98(g("k"), g("omega_m"), g("omega_b"), g("h"), g("t_cmb"))
		} else {
			y, err = TransferEH98NoWiggle(g("k"), g("omega_m"), g("omega_b"), g("h"), g("t_cmb"))
		}
		if bound := g("rel") * (math.Abs(g("o")) + 1e-3); err != nil || math.Abs(y-g("o")) > bound {
			t.Errorf("%v: got %v, %v", row, y, err)
		}
	}
	if y, err := TransferEH98[float32](0.1, 0.3, 0.05, 0.7, 2.725); err != nil || !(y > 0 && y < 1) {
		t.Errorf("float32 transfer: %v %v", y, err)
	}
}

func TestPowerSpectrumReplaysTheFixture(t *testing.T) {
	table := dataTable(t, "power_spectrum.tsv")
	for _, row := range table.Rows {
		g := func(name string) float64 { return num(t, row[table.Col(name)]) }
		c, err := Flat(g("h")*100, g("omega_m"), Lambda[float64](), NoRadiation[float64]())
		if err != nil {
			t.Fatal(err)
		}
		var y float64
		switch row[table.Col("function")] {
		case "power":
			y, err = PowerSpectrumEH98(&c, g("arg1"), g("arg2"), g("ns"), 2.5e4, g("omega_b"), g("t_cmb"))
		case "sigma8":
			y, err = Sigma8FromAmplitude(&c, g("ns"), g("arg1"), g("omega_b"), g("t_cmb"))
		default:
			y, err = AmplitudeFromSigma8(&c, g("ns"), g("arg1"), g("omega_b"), g("t_cmb"))
		}
		if bound := g("rel") * math.Abs(g("o")); err != nil || math.Abs(y-g("o")) > bound {
			t.Errorf("%v: got %v, %v", row, y, err)
		}
	}
}
