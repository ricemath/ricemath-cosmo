//go:build cgo

package cosmocgo

import (
	"errors"
	"fmt"
	"math"
	"sync"
	"testing"

	cosmo "github.com/ricemath/ricemath-cosmo-rust/go"
	"github.com/ricemath/ricemath-cosmo-rust/go/internal/fixture"
)

type (
	model    = cosmo.Cosmology[float64]
	function func(*model, float64, float64) (float64, error)
	pair     struct{ goCall, cgoCall function }
)

func functions() map[string]pair {
	return map[string]pair{
		"e_function":                        {func(c *model, z, _ float64) (float64, error) { return cosmo.EFunction(c, z) }, func(c *model, z, _ float64) (float64, error) { return EFunction(c, z) }},
		"inv_e_function":                    {func(c *model, z, _ float64) (float64, error) { return cosmo.InvEFunction(c, z) }, func(c *model, z, _ float64) (float64, error) { return InvEFunction(c, z) }},
		"hubble_parameter":                  {func(c *model, z, _ float64) (float64, error) { return cosmo.HubbleParameter(c, z) }, func(c *model, z, _ float64) (float64, error) { return HubbleParameter(c, z) }},
		"critical_density":                  {func(c *model, z, _ float64) (float64, error) { return cosmo.CriticalDensity(c, z) }, func(c *model, z, _ float64) (float64, error) { return CriticalDensity(c, z) }},
		"dark_energy_density_scale":         {func(c *model, z, _ float64) (float64, error) { return cosmo.DarkEnergyDensityScale(c, z) }, func(c *model, z, _ float64) (float64, error) { return DarkEnergyDensityScale(c, z) }},
		"dark_energy_w":                     {func(c *model, z, _ float64) (float64, error) { return cosmo.DarkEnergyW(c, z) }, func(c *model, z, _ float64) (float64, error) { return DarkEnergyW(c, z) }},
		"omega_curvature":                   {func(c *model, z, _ float64) (float64, error) { return cosmo.OmegaCurvature(c, z) }, func(c *model, z, _ float64) (float64, error) { return OmegaCurvature(c, z) }},
		"omega_dark_energy":                 {func(c *model, z, _ float64) (float64, error) { return cosmo.OmegaDarkEnergy(c, z) }, func(c *model, z, _ float64) (float64, error) { return OmegaDarkEnergy(c, z) }},
		"omega_matter":                      {func(c *model, z, _ float64) (float64, error) { return cosmo.OmegaMatter(c, z) }, func(c *model, z, _ float64) (float64, error) { return OmegaMatter(c, z) }},
		"omega_neutrino":                    {func(c *model, z, _ float64) (float64, error) { return cosmo.OmegaNeutrino(c, z) }, func(c *model, z, _ float64) (float64, error) { return OmegaNeutrino(c, z) }},
		"omega_photon":                      {func(c *model, z, _ float64) (float64, error) { return cosmo.OmegaPhoton(c, z) }, func(c *model, z, _ float64) (float64, error) { return OmegaPhoton(c, z) }},
		"angular_diameter_distance":         {func(c *model, z, _ float64) (float64, error) { return cosmo.AngularDiameterDistance(c, z) }, func(c *model, z, _ float64) (float64, error) { return AngularDiameterDistance(c, z) }},
		"comoving_distance":                 {func(c *model, z, _ float64) (float64, error) { return cosmo.ComovingDistance(c, z) }, func(c *model, z, _ float64) (float64, error) { return ComovingDistance(c, z) }},
		"luminosity_distance":               {func(c *model, z, _ float64) (float64, error) { return cosmo.LuminosityDistance(c, z) }, func(c *model, z, _ float64) (float64, error) { return LuminosityDistance(c, z) }},
		"angular_diameter_distance_between": {cosmo.AngularDiameterDistanceBetween[float64], AngularDiameterDistanceBetween},
		"comoving_distance_between":         {cosmo.ComovingDistanceBetween[float64], ComovingDistanceBetween},
		"hubble_distance":                   {func(c *model, _, _ float64) (float64, error) { return cosmo.HubbleDistance(c), nil }, func(c *model, _, _ float64) (float64, error) { return HubbleDistance(c) }},
		"transverse_comoving_distance":      {func(c *model, z, _ float64) (float64, error) { return cosmo.TransverseComovingDistance(c, z) }, func(c *model, z, _ float64) (float64, error) { return TransverseComovingDistance(c, z) }},
		"age":                               {func(c *model, z, _ float64) (float64, error) { return cosmo.Age(c, z) }, func(c *model, z, _ float64) (float64, error) { return Age(c, z) }},
		"hubble_time":                       {func(c *model, _, _ float64) (float64, error) { return cosmo.HubbleTime(c), nil }, func(c *model, _, _ float64) (float64, error) { return HubbleTime(c) }},
		"lookback_time":                     {func(c *model, z, _ float64) (float64, error) { return cosmo.LookbackTime(c, z) }, func(c *model, z, _ float64) (float64, error) { return LookbackTime(c, z) }},
		"comoving_kpc_per_arcmin":           {func(c *model, z, _ float64) (float64, error) { return cosmo.ComovingKpcPerArcmin(c, z) }, func(c *model, z, _ float64) (float64, error) { return ComovingKpcPerArcmin(c, z) }},
		"distance_modulus":                  {func(c *model, z, _ float64) (float64, error) { return cosmo.DistanceModulus(c, z) }, func(c *model, z, _ float64) (float64, error) { return DistanceModulus(c, z) }},
		"proper_kpc_per_arcmin":             {func(c *model, z, _ float64) (float64, error) { return cosmo.ProperKpcPerArcmin(c, z) }, func(c *model, z, _ float64) (float64, error) { return ProperKpcPerArcmin(c, z) }},
		"comoving_volume":                   {func(c *model, z, _ float64) (float64, error) { return cosmo.ComovingVolume(c, z) }, func(c *model, z, _ float64) (float64, error) { return ComovingVolume(c, z) }},
		"differential_comoving_volume":      {func(c *model, z, _ float64) (float64, error) { return cosmo.DifferentialComovingVolume(c, z) }, func(c *model, z, _ float64) (float64, error) { return DifferentialComovingVolume(c, z) }},
		"redshift_at_comoving_distance":     {func(c *model, z, _ float64) (float64, error) { return cosmo.RedshiftAtComovingDistance(c, z) }, func(c *model, z, _ float64) (float64, error) { return RedshiftAtComovingDistance(c, z) }},
		"redshift_at_luminosity_distance":   {func(c *model, z, _ float64) (float64, error) { return cosmo.RedshiftAtLuminosityDistance(c, z) }, func(c *model, z, _ float64) (float64, error) { return RedshiftAtLuminosityDistance(c, z) }},
		"redshift_at_distance_modulus":      {func(c *model, z, _ float64) (float64, error) { return cosmo.RedshiftAtDistanceModulus(c, z) }, func(c *model, z, _ float64) (float64, error) { return RedshiftAtDistanceModulus(c, z) }},
		"redshift_at_lookback_time":         {func(c *model, z, _ float64) (float64, error) { return cosmo.RedshiftAtLookbackTime(c, z) }, func(c *model, z, _ float64) (float64, error) { return RedshiftAtLookbackTime(c, z) }},
		"redshift_at_age":                   {func(c *model, z, _ float64) (float64, error) { return cosmo.RedshiftAtAge(c, z) }, func(c *model, z, _ float64) (float64, error) { return RedshiftAtAge(c, z) }},
	}
}

func read(t *testing.T, name string) *fixture.Table {
	t.Helper()
	table, err := fixture.Read("../../tests/fixtures/" + name + ".tsv")
	if err != nil {
		t.Fatal(err)
	}
	return table
}

func number(t *testing.T, text string) float64 {
	t.Helper()
	v, ok, err := fixture.Float(text)
	if err != nil || !ok {
		t.Fatalf("bad number %q: %v", text, err)
	}
	return v
}

func models(t *testing.T) map[string]model {
	t.Helper()
	table := read(t, "models")
	result := make(map[string]model)
	for _, row := range table.Rows {
		field := func(key string) string { return row[table.Col(key)] }
		if field("error") != "-" {
			continue
		}
		n := func(key string) float64 { return number(t, field(key)) }
		de := cosmo.Lambda[float64]()
		switch field("de") {
		case "w":
			de = cosmo.ConstantW(n("w0"))
		case "w0wa":
			de = cosmo.W0Wa(n("w0"), n("wa"))
		}
		rad := cosmo.NewRadiation(n("t_cmb0"), n("n_eff"))
		var c model
		var err error
		if field("kind") == "flat" {
			c, err = cosmo.Flat(n("h0"), n("om0"), de, rad)
		} else {
			c, err = cosmo.NewCosmology(n("h0"), n("om0"), n("ode0"), de, rad)
		}
		if err != nil {
			t.Fatal(err)
		}
		result[field("id")] = c
	}
	return result
}

func errorKind(err error) string {
	switch {
	case err == nil:
		return "ok"
	case errors.Is(err, cosmo.ErrInvalidInput):
		return "invalid_input"
	case errors.Is(err, cosmo.ErrNoValue):
		return "no_value"
	case errors.Is(err, cosmo.ErrNoConvergence):
		return "no_convergence"
	default:
		return fmt.Sprintf("unexpected: %v", err)
	}
}

// Given all fixture models, when both packages replay each row, then both meet
// the oracle bound and agree within twice that bound for all 31 functions.
func TestFixtureAgreement(t *testing.T) {
	fs, ms := functions(), models(t)
	counts := make(map[string]int)
	equal, values, errorRows := 0, 0, 0
	for _, name := range []string{"values", "inverse"} {
		e, v, r := agreementTable(t, name, fs, ms, counts)
		equal, values, errorRows = equal+e, values+v, errorRows+r
	}
	if len(fs) != 31 || len(counts) != 31 {
		t.Fatalf("coverage: %d functions, %d exercised", len(fs), len(counts))
	}
	if values+errorRows != 8687 {
		t.Errorf("replayed %d rows, want 8687", values+errorRows)
	}
	t.Logf("equal bits: %d/%d value rows; %d error rows", equal, values, errorRows)
}

func agreementTable(t *testing.T, name string, fs map[string]pair, ms map[string]model, counts map[string]int) (equal, values, errorRows int) {
	t.Helper()
	table := read(t, name)
	for i, row := range table.Rows {
		field := func(key string) string { return row[table.Col(key)] }
		n := func(key string) float64 { return number(t, field(key)) }
		id := field("function")
		f, ok := fs[id]
		if !ok {
			t.Fatalf("missing wrapper %s", id)
		}
		c, ok := ms[field("model")]
		if !ok {
			t.Fatalf("missing model %s", field("model"))
		}
		z, z2, oracle := arguments(t, table, row, name)
		g, ge := f.goCall(&c, z, z2)
		r, re := f.cgoCall(&c, z, z2)
		counts[id]++
		at := fmt.Sprintf("%s row %d %s %s", name, i, id, field("model"))
		if errorKind(ge) != errorKind(re) {
			t.Errorf("%s: Go %v, cgo %v", at, ge, re)
		}
		if field(oracle) == "-" {
			errorRows++
			if !errors.Is(ge, cosmo.ErrNoValue) || !errors.Is(re, cosmo.ErrNoValue) {
				t.Errorf("%s: want NoValue: %v / %v", at, ge, re)
			}
			continue
		}
		if ge != nil || re != nil {
			t.Errorf("%s: unexpected errors: %v / %v", at, ge, re)
			continue
		}
		o, bound := n(oracle), n("k")*0x1p-52*n("scale")
		if !(math.Abs(g-o) <= bound && math.Abs(r-o) <= bound && math.Abs(g-r) <= 2*bound) {
			t.Errorf("%s: Go %g cgo %g oracle %g bound %g", at, g, r, o, bound)
		}
		values++
		if math.Float64bits(g) == math.Float64bits(r) {
			equal++
		}
	}
	return equal, values, errorRows
}

func arguments(t *testing.T, table *fixture.Table, row []string, name string) (z, z2 float64, oracle string) {
	t.Helper()
	field := func(key string) string { return row[table.Col(key)] }
	n := func(key string) float64 { return number(t, field(key)) }
	if name == "inverse" {
		return n("value"), 0, "z"
	}
	if field("z") != "-" {
		z = n("z")
	}
	if field("z2") != "-" {
		z2 = n("z2")
	}
	return z, z2, "o"
}

// Given an invalid C model, when Age runs, then its detail preserves h0.
func TestInvalidModelDetail(t *testing.T) {
	c := models(t)["flat_lcdm_rad"]
	p := params(&c)
	p.h0 = -70
	_, err := age(p, 1)
	var bad *cosmo.InvalidInputError
	if !errors.As(err, &bad) || bad.Name != "h0" || bad.Reason != "must be finite and greater than 0" {
		t.Fatalf("invalid model detail: %v", err)
	}
}

// Given eight simultaneous callers, when Age succeeds or fails with distinct
// inputs, then each result retains the value or detail belonging to that call.
func TestConcurrentDetails(t *testing.T) {
	ms := models(t)
	ids := []string{"flat_lcdm", "flat_lcdm_rad", "milne", "de_sitter"}
	var wg sync.WaitGroup
	start := make(chan struct{})
	for i := 0; i < 8; i++ {
		c := ms[ids[i%len(ids)]]
		wg.Add(1)
		go func(i int, c model) {
			defer wg.Done()
			<-start
			p := params(&c)
			z := float64(i)
			if i%4 == 1 {
				p.h0 = -70
			}
			if i%4 == 2 {
				z = -1
			}
			for j := 0; j < 100; j++ {
				got, err := age(p, z)
				switch i % 4 {
				case 1, 2:
					var bad *cosmo.InvalidInputError
					want := "h0"
					reason := "must be finite and greater than 0"
					if i%4 == 2 {
						want, reason = "z", "must be finite and at least 0"
					}
					if !errors.As(err, &bad) || bad.Name != want || bad.Reason != reason {
						t.Errorf("caller %d: %v", i, err)
						return
					}
				default:
					want, we := cosmo.Age(&c, z)
					if errorKind(err) != errorKind(we) || (err == nil && !(math.Abs(got-want) <= 128*0x1p-52*math.Abs(want))) {
						t.Errorf("caller %d: %g %v; want %g %v", i, got, err, want, we)
						return
					}
				}
			}
		}(i, c)
	}
	close(start)
	wg.Wait()
}

func benchmark(b *testing.B, f func(*model, float64) (float64, error)) {
	c, err := cosmo.Flat(70., .3, cosmo.Lambda[float64](), cosmo.NewRadiation(2.725, 3.046))
	if err != nil {
		b.Fatal(err)
	}
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		if _, err := f(&c, 1); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkLuminosityDistanceGo(b *testing.B)  { benchmark(b, cosmo.LuminosityDistance[float64]) }
func BenchmarkLuminosityDistanceCgo(b *testing.B) { benchmark(b, LuminosityDistance) }
func BenchmarkAgeGo(b *testing.B)                 { benchmark(b, cosmo.Age[float64]) }
func BenchmarkAgeCgo(b *testing.B)                { benchmark(b, Age) }
