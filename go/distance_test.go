package cosmo

import (
	"errors"
	"math"
	"testing"
)

func distanceReplays[T Float](t *testing.T) {
	t.Helper()
	cases := []struct {
		name   string
		f      func(*Cosmology[T], T) (T, error)
		errors int
	}{
		{"comoving_distance", ComovingDistance[T], 10},
		{"luminosity_distance", LuminosityDistance[T], 17},
		{"angular_diameter_distance", AngularDiameterDistance[T], 17},
		{"transverse_comoving_distance", TransverseComovingDistance[T], 17},
	}
	for _, v := range cases {
		r := replayZ(t, v.name, func(_ string, c *Cosmology[T], z T) (T, error) { return v.f(c, z) })
		if r.rows != 360 || r.errorRows != v.errors {
			t.Errorf("%s: %+v", v.name, r)
		}
	}
}

func TestDistancesReplayTheFixtures(t *testing.T) {
	distanceReplays[float64](t)
	distanceReplays[float32](t)
}

func TestLuminosityDistanceIsTheAngularDiameterDistanceTimesTheSquare(t *testing.T) {
	for id, c := range fixtureModels[float64](t) {
		for _, f := range []func(*Cosmology[float64], float64) (float64, error){ComovingDistance[float64], LuminosityDistance[float64], AngularDiameterDistance[float64]} {
			if d, err := f(&c, 0); err != nil || d != 0 {
				t.Fatalf("%s zero: %g %v", id, d, err)
			}
		}
		for _, z := range []float64{1e-8, 1e-4, 0.01, 0.3, 1, 5, 100, 1100, 1e6} {
			dl, e1 := LuminosityDistance(&c, z)
			da, e2 := AngularDiameterDistance(&c, z)
			if e1 != nil || e2 != nil {
				continue
			}
			want := (1 + z) * (1 + z) * da
			if !(math.Abs(dl-want) <= 8*epsilon[float64]()*dl) {
				t.Errorf("%s z=%g: %g want %g", id, z, dl, want)
			}
		}
	}
}

func TestDistanceSmallRedshiftKeepsRelativeAccuracy(t *testing.T) {
	c, err := Flat(70.0, 0.3, Lambda[float64](), NoRadiation[float64]())
	if err != nil {
		t.Fatal(err)
	}
	dh := SpeedOfLightKMS / 70
	for _, z := range []float64{1e-12, 1e-10, 1e-8} {
		d, errD := ComovingDistance(&c, z)
		if errD != nil || !(math.Abs(d/(dh*z)-1) <= 2*z) {
			t.Errorf("z=%g: %g %v", z, d, errD)
		}
	}
	c32, err := Flat[float32](70, 0.3, Lambda[float32](), NoRadiation[float32]())
	if err != nil {
		t.Fatal(err)
	}
	d, err := ComovingDistance(&c32, 1e-6)
	if err != nil || !(math.Abs(float64(d)/(dh*1e-6)-1) <= 1e-5) {
		t.Fatalf("float32: %g %v", d, err)
	}
}

func TestDistanceClosedForms(t *testing.T) {
	models := fixtureModels[float64](t)
	for _, v := range []struct {
		id       string
		z, ratio float64
	}{{"einstein_de_sitter", 3, 1}, {"milne", 1, math.Ln2}} {
		c, ok := models[v.id]
		if !ok {
			t.Fatalf("missing model %s", v.id)
		}
		d, err := ComovingDistance(&c, v.z)
		want := HubbleDistance(&c) * v.ratio
		if err != nil || !(math.Abs(d-want) < 8*epsilon[float64]()*d) {
			t.Errorf("%s: %g want %g: %v", v.id, d, want, err)
		}
	}
	c := models["milne"]
	dl, err := LuminosityDistance(&c, 1)
	if err != nil || !(math.Abs(dl-2*HubbleDistance(&c)*0.75) < 8*epsilon[float64]()*dl) {
		t.Fatalf("Milne luminosity: %g %v", dl, err)
	}
	c = models["closed_antipode"]
	if _, err := ComovingDistance(&c, 3); err != nil {
		t.Fatal(err)
	}
	if _, err := LuminosityDistance(&c, 3); !errors.Is(err, ErrNoValue) {
		t.Fatalf("antipode: %v", err)
	}
}

func TestCurvatureFactorBranches(t *testing.T) {
	zero, err := curvatureFactor(0.0)
	up, e1 := curvatureFactor(1e-12)
	down, e2 := curvatureFactor(-1e-12)
	if err != nil || zero != 1 || e1 != nil || e2 != nil || !(math.Abs(up-1) < 1e-12 && math.Abs(down-1) < 1e-12 && up >= 1 && down <= 1) {
		t.Fatal(zero, up, down, err, e1, e2)
	}
	for _, u := range []float64{-math.Pi * math.Pi, -10} {
		if _, err := curvatureFactor(u); !errors.Is(err, ErrNoValue) {
			t.Fatalf("u=%g: %v", u, err)
		}
	}
	if d, err := curvatureFactor(float32(-9)); err != nil || !(d > 0) {
		t.Fatal(d, err)
	}
}
