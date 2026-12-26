package cosmo

import (
	"errors"
	"math"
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
