package cosmo

import (
	"errors"
	"math"
	"testing"
)

func scaleVolumeReplays[T Float](t *testing.T) {
	t.Helper()
	for _, v := range []struct {
		name   string
		f      func(*Cosmology[T], T) (T, error)
		errors int
	}{
		{"distance_modulus", DistanceModulus[T], 41},
		{"proper_kpc_per_arcmin", ProperKpcPerArcmin[T], 17},
		{"comoving_kpc_per_arcmin", ComovingKpcPerArcmin[T], 17},
		{"comoving_volume", ComovingVolume[T], 17},
		{"differential_comoving_volume", DifferentialComovingVolume[T], 17},
	} {
		r := replayZ(t, v.name, func(_ string, c *Cosmology[T], z T) (T, error) { return v.f(c, z) })
		rows := 360
		if is32[T]() && v.name == "comoving_volume" {
			rows = 359
		}
		if r.rows != rows || r.errorRows != v.errors {
			t.Errorf("%s: %+v", v.name, r)
		}
	}
}

func TestModulusArcminAndVolumeReplayTheFixtures(t *testing.T) {
	scaleVolumeReplays[float64](t)
	scaleVolumeReplays[float32](t)
}

func TestAtRedshiftZeroModulusHasNoValueAndScalesAndVolumesAreZero(t *testing.T) {
	for id, c := range fixtureModels[float64](t) {
		_, err := DistanceModulus(&c, 0)
		if !errors.Is(err, ErrNoValue) {
			t.Errorf("%s modulus: %v", id, err)
		}
		for _, f := range []func(*Cosmology[float64], float64) (float64, error){
			ProperKpcPerArcmin[float64], ComovingKpcPerArcmin[float64], ComovingVolume[float64], DifferentialComovingVolume[float64],
		} {
			if got, err := f(&c, 0); err != nil || got != 0 {
				t.Errorf("%s: %g %v", id, got, err)
			}
		}
	}
}

func TestFlatVolumeIsTheSphereVolume(t *testing.T) {
	for id, c := range fixtureModels[float64](t) {
		if !c.IsFlat() {
			continue
		}
		for _, z := range []float64{0.01, 1, 10, 1100} {
			d, err := ComovingDistance(&c, z)
			if err != nil {
				t.Fatal(err)
			}
			want := 4.0 / 3.0 * math.Pi * d * d * d
			got, err := ComovingVolume(&c, z)
			if err != nil || !(math.Abs(got-want) <= 8*epsilon[float64]()*want) {
				t.Errorf("%s z=%g: got=%g want=%g err=%v", id, z, got, want, err)
			}
		}
	}
}

func TestSeriesMatchesClosedFormsAtBoundaries(t *testing.T) {
	for _, v := range []float64{4, -4} {
		x := math.Sqrt(math.Abs(v))
		ratio := math.Sin(x) / x
		if v > 0 {
			ratio = math.Sinh(x) / x
		}
		want := 6 * (ratio - 1) / v
		got, err := volumeFactor(v)
		if err != nil || !(math.Abs(got-want) <= 16*epsilon[float64]()) {
			t.Errorf("v=%g: got=%g want=%g err=%v", v, got, want, err)
		}
	}
}

func volumeOrigin[T Float](t *testing.T) {
	t.Helper()
	if got, err := volumeFactor(T(0)); err != nil || got != 1 {
		t.Fatalf("origin: %g %v", got, err)
	}
	for _, v := range []T{1e-8, -1e-8} {
		got, err := volumeFactor(v)
		want := 1 + v/20
		if err != nil || !(math.Abs(float64(got-want)) <= float64(4*epsilon[T]())) {
			t.Errorf("v=%g: %g %v", v, got, err)
		}
	}
	if _, err := volumeFactor(T(-40)); !errors.Is(err, ErrNoValue) {
		t.Errorf("antipode: %v", err)
	}
}

func TestVolumeOriginSmallCurvatureAndAntipode(t *testing.T) {
	volumeOrigin[float64](t)
	volumeOrigin[float32](t)
}
