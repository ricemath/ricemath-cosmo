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

var functions = map[string]struct {
	goCall, cgoCall func(*model, float64, float64) (float64, error)
}{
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

// sameError reports whether a and b are both nil, or are errors of the same public type
// with equal fields.
func sameError(a, b error) bool {
	switch x := a.(type) {
	case nil:
		return b == nil
	case *cosmo.InvalidInputError:
		y, same := b.(*cosmo.InvalidInputError)
		return same && (x == y || (x != nil && y != nil && *x == *y))
	case *cosmo.NoValueError:
		y, same := b.(*cosmo.NoValueError)
		return same && (x == y || (x != nil && y != nil && *x == *y))
	case *cosmo.NoConvergenceError:
		y, same := b.(*cosmo.NoConvergenceError)
		return same && (x == y || (x != nil && y != nil && *x == *y))
	default:
		return a == b
	}
}

func check(t testing.TB, ok bool, context ...any) {
	t.Helper()
	if !ok {
		t.Fatal(context...)
	}
}

// rows centralizes fixture parsing for model construction and both replay tables.
func rows(t testing.TB, name string, visit func(func(string) string, func(string) float64)) {
	t.Helper()
	table, err := fixture.Read("../../tests/fixtures/" + name + ".tsv")
	check(t, err == nil, err)
	for _, row := range table.Rows {
		text := func(key string) string { return row[table.Col(key)] }
		number := func(key string) float64 {
			v, _, err := fixture.Float(text(key))
			check(t, err == nil, key, err)
			return v
		}
		visit(text, number)
	}
}

func models(t testing.TB) map[string]model {
	t.Helper()
	result := make(map[string]model)
	rows(t, "models", func(text func(string) string, n func(string) float64) {
		if text("error") != "-" {
			return
		}
		kind := map[string]cosmo.DarkEnergyKind{"lambda": cosmo.DarkEnergyLambda, "w": cosmo.DarkEnergyConstantW, "w0wa": cosmo.DarkEnergyW0Wa}[text("de")]
		de := cosmo.DarkEnergy[float64]{Kind: kind, W: n("w0"), W0: n("w0"), Wa: n("wa")}
		rad := cosmo.NewRadiation(n("t_cmb0"), n("n_eff"))
		var c model
		var err error
		if text("kind") == "flat" {
			c, err = cosmo.Flat(n("h0"), n("om0"), de, rad)
		} else {
			c, err = cosmo.NewCosmology(n("h0"), n("om0"), n("ode0"), de, rad)
		}
		check(t, err == nil, text("id"), err)
		result[text("id")] = c
	})
	return result
}

// Given all fixture rows, when both packages run, then all 31 functions meet
// their oracle bounds, agree on error kinds, and differ by at most twice the bound.
func TestFixtureAgreement(t *testing.T) {
	fs, ms := functions, models(t)
	counts := make(map[string]int)
	equal, values, errorRows := 0, 0, 0
	for _, name := range []string{"values", "inverse"} {
		rows(t, name, func(field func(string) string, n func(string) float64) {
			id := field("function")
			f, c := fs[id], ms[field("model")]
			z, z2, oracle := n("z"), float64(0), "o"
			if name == "inverse" {
				z, oracle = n("value"), "z"
			} else {
				z2 = n("z2")
			}
			g, ge := f.goCall(&c, z, z2)
			r, re := f.cgoCall(&c, z, z2)
			counts[id]++
			at := fmt.Sprintf("%s %s %s z=%g z2=%g", name, id, field("model"), z, z2)
			if field(oracle) == "-" {
				errorRows++
				check(t, errors.Is(ge, cosmo.ErrNoValue) && errors.Is(re, cosmo.ErrNoValue), at, "want NoValue:", ge, re)
				return
			}
			o, bound := n(oracle), n("k")*0x1p-52*n("scale")
			check(t, ge == nil && re == nil && math.Abs(g-o) <= bound && math.Abs(r-o) <= bound && math.Abs(g-r) <= 2*bound, at, "Go/cgo/oracle/bound:", g, ge, r, re, o, bound)
			values++
			if math.Float64bits(g) == math.Float64bits(r) {
				equal++
			}
		})
	}
	check(t, len(fs) == 31 && len(counts) == 31 && values == 8405 && errorRows == 282, "coverage:", len(fs), len(counts), values, errorRows)
	t.Logf("equal bits: %d/%d value rows; %d error rows", equal, values, errorRows)
}

// Given eight concurrent callers, when Age receives valid and invalid inputs,
// then each call returns its own value or complete error detail, including h0.
func TestConcurrentDetails(t *testing.T) {
	ms := models(t)
	for i, id := range []string{"flat_lcdm", "flat_lcdm_rad", "milne", "de_sitter", "flat_lcdm", "flat_lcdm_rad", "milne", "de_sitter"} {
		t.Run(fmt.Sprint(i), func(t *testing.T) {
			t.Parallel()
			c := ms[id]
			p, z := params(&c), float64(i)
			want, expected := cosmo.Age(&c, z)
			if i%4 == 1 {
				p.h0 = -70
				expected = &cosmo.InvalidInputError{Name: "h0", Reason: "must be finite and greater than 0"}
			}
			if i%4 == 2 {
				z = -1
				expected = &cosmo.InvalidInputError{Name: "z", Reason: "must be finite and at least 0"}
			}
			for j := 0; j < 100; j++ {
				got, err := age(p, z)
				check(t, sameError(err, expected) && (err != nil || math.Abs(got-want) <= 128*0x1p-52*math.Abs(want)), "got/want:", got, err, want, expected)
				var bad *cosmo.InvalidInputError
				check(t, i%4 != 1 || (errors.As(err, &bad) && bad.Name == "h0"), "invalid model:", err)
			}
		})
	}
}

// Given fresh independent F31 f64 references with a new H0 per row, when cgo replays them,
// then every function the cgo surface exports meets k*eps*scale of route O and route X.
func TestFreshReplay(t *testing.T) {
	ms := models(t)
	table, err := fixture.Read("../../tests/sverif/generated/fresh_points.tsv")
	check(t, err == nil, err)
	count := 0
	for _, row := range table.Rows {
		field := func(name string) string { return row[table.Col(name)] }
		f, supported := functions[field("function")]
		if field("type") != "f64" || !supported {
			continue
		}
		n := func(name string) float64 {
			v, _, err := fixture.Float(field(name))
			check(t, err == nil, name, err)
			return v
		}
		base := ms[field("model")]
		var c model
		var err error
		if base.IsFlat() {
			c, err = cosmo.Flat(n("h0"), base.Om0(), base.DarkEnergy(), base.Radiation())
		} else {
			c, err = cosmo.NewCosmology(n("h0"), base.Om0(), base.Ode0(), base.DarkEnergy(), base.Radiation())
		}
		check(t, err == nil, err)
		at := fmt.Sprintf("%s %s z=%s z2=%s", field("function"), field("model"), field("z"), field("z2"))
		y, err := f.cgoCall(&c, n("z"), n("z2"))
		check(t, err == nil, at, err)
		o, bound := n("o"), n("k")*0x1p-52*n("scale")
		check(t, math.Abs(y-o) <= bound, at, "route O:", y, o, bound)
		if field("x") != "-" {
			x := n("x")
			check(t, math.Abs(y-x) <= bound+math.Abs(x-o), at, "route X:", y, x)
		}
		count++
	}
	check(t, count > 400, "coverage:", count)
}

// Given ordinary public cgo calls returning each core error kind, when they run in turn and
// from eight goroutines, then Is/As, field and reason agree with the pure Go result and nothing leaks.
func TestPublicErrorKindsSuccessiveAndConcurrent(t *testing.T) {
	extreme, err := cosmo.NewCosmology(70.0, math.MaxFloat64, 0.7, cosmo.Lambda[float64](), cosmo.NewRadiation(2.725, 3.046))
	check(t, err == nil, err)
	plain, err := cosmo.Flat(70.0, 0.3, cosmo.Lambda[float64](), cosmo.NoRadiation[float64]())
	check(t, err == nil, err)
	cases := []struct {
		name    string
		goCall  func() error
		cgoCall func() error
		is      error
		field   string
	}{
		{"invalid", func() error { _, e := cosmo.Age(&plain, -1); return e }, func() error { _, e := Age(&plain, -1); return e }, cosmo.ErrInvalidInput, "z"},
		{"no value", func() error { _, e := cosmo.DistanceModulus(&plain, 0); return e }, func() error { _, e := DistanceModulus(&plain, 0); return e }, cosmo.ErrNoValue, ""},
		{"no convergence", func() error { _, e := cosmo.Age(&extreme, 0); return e }, func() error { _, e := Age(&extreme, 0); return e }, cosmo.ErrNoConvergence, ""},
	}
	// one returns an empty string on success, otherwise the failure text.
	one := func(i int) string {
		c := cases[i%len(cases)]
		got, want := c.cgoCall(), c.goCall()
		wrapped := fmt.Errorf("ctx: %w", got)
		for _, k := range []error{cosmo.ErrInvalidInput, cosmo.ErrNoValue, cosmo.ErrNoConvergence} {
			if errors.Is(wrapped, k) != errors.Is(c.is, k) {
				return fmt.Sprintf("%s: Is(%v) wrong for %v", c.name, k, got)
			}
		}
		var invalid *cosmo.InvalidInputError
		if errors.As(wrapped, &invalid) != errors.Is(c.is, cosmo.ErrInvalidInput) || (invalid != nil && invalid.Name != c.field) {
			return fmt.Sprintf("%s: As wrong for %v", c.name, got)
		}
		if !sameError(got, want) {
			return fmt.Sprintf("%s: cgo %#v, go %#v", c.name, got, want)
		}
		return ""
	}
	for i := 0; i < 9; i++ {
		msg := one(i)
		check(t, msg == "", msg)
	}
	failures := make(chan string, 8)
	var wg sync.WaitGroup
	for g := 0; g < 8; g++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for i := g; i < g+60; i++ {
				if msg := one(i); msg != "" {
					failures <- msg
					return
				}
			}
		}()
	}
	wg.Wait()
	close(failures)
	for msg := range failures {
		t.Error(msg)
	}
}

func benchmark(b *testing.B, f func(*model, float64) (float64, error)) {
	c := models(b)["flat_lcdm_rad"]
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		_, err := f(&c, 1)
		check(b, err == nil, err)
	}
}

func BenchmarkLuminosityDistanceGo(b *testing.B)  { benchmark(b, cosmo.LuminosityDistance[float64]) }
func BenchmarkLuminosityDistanceCgo(b *testing.B) { benchmark(b, LuminosityDistance) }
func BenchmarkAgeGo(b *testing.B)                 { benchmark(b, cosmo.Age[float64]) }
func BenchmarkAgeCgo(b *testing.B)                { benchmark(b, Age) }
