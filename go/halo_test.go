package cosmo

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func haloModel[T Float](t *testing.T, h0, om float64) Cosmology[T] {
	t.Helper()
	c, err := Flat(T(h0), T(om), Lambda[T](), NoRadiation[T]())
	if err != nil {
		t.Fatal(err)
	}
	return c
}

func haloReplay[T Float](t *testing.T, kind string) {
	t.Helper()
	table := dataTable(t, "halo.tsv")
	count := 0
	for _, f := range table.Rows {
		if f[1] != kind {
			continue
		}
		a := func(i int) T { return T(num(t, f[3+i])) }
		oracle := num(t, f[8])
		var got T
		var err error
		switch f[0] {
		case "virial_overdensity_bn98":
			c := haloModel[T](t, float64(a(0)), float64(a(1)))
			got, err = VirialOverdensityBn98(&c, a(2))
		case "halo_radius_kpc":
			c := haloModel[T](t, float64(a(0)), float64(a(1)))
			got, err = HaloRadiusKpc(&c, a(2), a(3), a(4))
		case "halo_mass_msun":
			c := haloModel[T](t, float64(a(0)), float64(a(1)))
			got, err = HaloMassMsun(&c, a(2), a(3), a(4))
		case "nfw_density_msun_kpc3":
			got, err = NfwDensityMsunKpc3(a(0), a(1), a(2), a(3))
		case "nfw_enclosed_mass_msun":
			got, err = NfwEnclosedMassMsun(a(0), a(1), a(2), a(3))
		case "nfw_circular_velocity_km_s":
			got, err = NfwCircularVelocityKmS(a(0), a(1), a(2), a(3))
		case "nfw_potential_km2_s2":
			got, err = NfwPotentialKm2S2(a(0), a(1), a(2), a(3))
		case "nfw_convert_concentration":
			got, err = NfwConvertConcentration(a(0), a(1), a(2))
		case "halo_concentration":
			r, ok := LookupConcentrationRelation(f[2])
			if !ok {
				t.Fatalf("no relation %s", f[2])
			}
			got, err = HaloConcentration(r, a(0), a(1))
		case "halo_multiplicity":
			s, ok := LookupMultiplicitySet(f[2])
			if !ok {
				t.Fatalf("no set %s", f[2])
			}
			got, err = HaloMultiplicity(s, a(0), a(1))
		case "tinker_alpha":
			got = T(-tinker2008.ZExponents[2])
		default:
			t.Fatalf("unexpected function %s", f[0])
		}
		if err != nil {
			t.Fatalf("%v: %v", f, err)
		}
		bound := num(t, f[9]) * epsOf[T]() * math.Abs(oracle)
		if f[0] == "tinker_alpha" {
			bound = 1e-14 * oracle
		}
		if d := math.Abs(float64(got) - oracle); d > bound {
			t.Errorf("%v: got %g, bound %g", f, float64(got), bound)
		}
		count++
	}
	if count < 135 {
		t.Errorf("only %d rows", count)
	}
}

// Given the halo reference file, when each function runs, then it agrees within the Rust tolerance.
func TestHaloReferences(t *testing.T) {
	haloReplay[float64](t, "f64")
	haloReplay[float32](t, "f32")
}

// Given invalid input, when a halo function runs, then it returns the named error.
func TestHaloErrors(t *testing.T) {
	c := haloModel[float64](t, 70, 0.3)
	if _, err := VirialOverdensityBn98(&c, -1); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("z -1: %v", err)
	}
	w, _ := Flat(70.0, 0.3, ConstantW(-0.9), NoRadiation[float64]())
	if _, err := VirialOverdensityBn98(&w, 0); !errors.Is(err, ErrNoValue) {
		t.Errorf("w model: %v", err)
	}
	if _, err := HaloRadiusKpc(&c, 0, -1, 200); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("mass -1: %v", err)
	}
	if _, err := NfwEnclosedMassMsun(1e12, 200.0, 5.0, -1.0); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("r -1: %v", err)
	}
	r, _ := LookupConcentrationRelation(ConcentrationRelationKeys()[0])
	if _, err := HaloConcentration(r, 0.0, 0); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("mass 0: %v", err)
	}
	s, _ := LookupMultiplicitySet(MultiplicitySetKeys()[0])
	if _, err := HaloMultiplicity(s, math.NaN(), 0); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("sigma NaN: %v", err)
	}
	if _, ok := LookupMultiplicitySet("none"); ok {
		t.Error("unknown key found")
	}
}

// Given a halo, when mass follows radius, then the mass comes back.
func TestHaloRoundTrip(t *testing.T) {
	c := haloModel[float64](t, 70, 0.3)
	r, err := HaloRadiusKpc(&c, 0.3, 1e12, 200)
	if err != nil {
		t.Fatal(err)
	}
	m, err := HaloMassMsun(&c, 0.3, r, 200)
	if err != nil || math.Abs(m/1e12-1) > 1e-13 {
		t.Errorf("round trip %g %v", m, err)
	}
}

// Given the named sets, when they are read, then each is a flat model within one unit of the last digit.
func TestNamedSets(t *testing.T) {
	keys := CosmologySetKeys()
	if len(keys) != 4 {
		t.Fatalf("keys %v", keys)
	}
	for _, k := range keys {
		s, err := LookupCosmologySet(k)
		if err != nil {
			t.Fatal(err)
		}
		if k != "wmap9_ecmb_bao_h0" && math.Abs(s.Om0.Value+s.Ode0.Value-1) > 1.0001e-4 {
			t.Errorf("%s: om0+ode0 = %g", k, s.Om0.Value+s.Ode0.Value)
		}
		rad, ok := s.Radiation()
		if ok != (k != "wmap9_ecmb_bao_h0") {
			t.Errorf("%s: radiation %v", k, ok)
		}
		var r *Radiation[float64]
		if ok {
			r = &rad
		}
		c, err := CosmologyFromSet(s, r)
		if err != nil || c.H0() != s.H0.Value {
			t.Errorf("%s: %v", k, err)
		}
		if _, err := MeasuredCosmologyFromSet(s, r); err != nil {
			t.Errorf("%s measured: %v", k, err)
		}
	}
	if _, err := LookupCosmologySet("nope"); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("unknown key: %v", err)
	}
}

// Given a model, when the observer conveniences run, then identities hold and bad input is an error.
func TestObserverConveniences(t *testing.T) {
	s, _ := LookupCosmologySet("planck2018_ttteee_lowe_lensing")
	rad, _ := s.Radiation()
	c, _ := CosmologyFromSet(s, &rad)
	a, _ := ProperKpcPerArcsec(&c, 1.0)
	b, _ := ProperKpcPerArcmin(&c, 1.0)
	if math.Abs(a-b/60) > 1e-14*a {
		t.Errorf("arcsec %g %g", a, b)
	}
	if v, err := LookbackTimeBetween(&c, 1.0, 1.0); v != 0 || err != nil {
		t.Errorf("zero interval %g %v", v, err)
	}
	t1, _ := LookbackTimeBetween(&c, 0.0, 0.5)
	t2, _ := LookbackTimeBetween(&c, 0.5, 1.0)
	t3, _ := LookbackTimeBetween(&c, 0.0, 1.0)
	if math.Abs(t1+t2-t3) > 1e-10*t3 {
		t.Errorf("additivity %g %g", t1+t2, t3)
	}
	if _, err := LookbackTimeBetween(&c, 1.0, 0.5); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("z2<z1: %v", err)
	}
	full, _ := ComovingVolumeBetween(&c, 0.5, 1.0)
	sky := 4 * math.Pi * (180 / math.Pi) * (180 / math.Pi)
	v, err := SurveyComovingVolume(&c, 0.5, 1.0, sky)
	if err != nil || math.Abs(v-full) > 1e-12*full {
		t.Errorf("whole sky %g %g %v", v, full, err)
	}
	if _, err := SurveyComovingVolume(&c, 0.5, 1.0, 0.0); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("area 0: %v", err)
	}
	l, err := LuminosityErgS(&c, 0.5, 1e-13)
	f, _ := FluxErgSCm2(&c, 0.5, l)
	if err != nil || math.Abs(f-1e-13) > 1e-12*1e-13 {
		t.Errorf("round trip %g %v", f, err)
	}
	l2, _ := BandLuminosityErgS(&c, 0.5, 1e-13, 2.0)
	if l2 != l*math.Pow(1.5, 0.0) {
		t.Errorf("index 2: %g %g", l2, l)
	}
	if _, err := LuminosityErgS(&c, 0.5, -1); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("flux -1: %v", err)
	}
	if _, err := BandLuminosityErgS(&c, 0.5, 1, math.NaN()); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("index NaN: %v", err)
	}
}

// Given the halo example, when docs/go.md is read, then it holds the output of the example.
func TestDocsGoHoldsTheHaloExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	for _, line := range []string{"radius = 211.634 kpc", "speed at the radius = 142.557 km/s", "scale = 8.24836 kpc per arcsec"} {
		if !strings.Contains(doc, line) || !strings.Contains(string(repoFile(t, "go/halo_example_test.go")), "// "+line) {
			t.Errorf("line %q is not in docs/go.md and the example", line)
		}
	}
}
