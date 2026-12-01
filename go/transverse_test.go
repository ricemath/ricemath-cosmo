package cosmo

import (
	"errors"
	"math"
	"testing"
)

func transverseReplays[T Float](t *testing.T) {
	t.Helper()
	r := replayModelOnly(t, "hubble_distance", func(_ string, c *Cosmology[T]) T { return HubbleDistance(c) })
	if r.rows != 24 || r.errorRows != 0 {
		t.Errorf("HubbleDistance: %+v", r)
	}
	for _, v := range []struct {
		name   string
		f      func(*Cosmology[T], T, T) (T, error)
		errors int
	}{
		{"comoving_distance_between", ComovingDistanceBetween[T], 5},
		{"angular_diameter_distance_between", AngularDiameterDistanceBetween[T], 6},
	} {
		r := replayBetween(t, v.name, func(_ string, c *Cosmology[T], z1, z2 T) (T, error) { return v.f(c, z1, z2) })
		if r.rows != 216 || r.errorRows != v.errors {
			t.Errorf("%s: %+v", v.name, r)
		}
	}
}

func TestTransverseDistancesReplayTheFixtures(t *testing.T) {
	transverseReplays[float64](t)
	transverseReplays[float32](t)
}

func TestComovingIntervalsAreAdditive(t *testing.T) {
	for id, c := range fixtureModels[float64](t) {
		for _, zs := range [][3]float64{{0.1, 1, 10}, {0, 0.5, 1100}, {2, 3, 6}} {
			d12, e1 := ComovingDistanceBetween(&c, zs[0], zs[1])
			d23, e2 := ComovingDistanceBetween(&c, zs[1], zs[2])
			d13, e3 := ComovingDistanceBetween(&c, zs[0], zs[2])
			if e1 != nil || e2 != nil || e3 != nil {
				continue
			}
			if !(math.Abs(d12+d23-d13) <= 64*epsilon[float64]()*math.Abs(d13)) {
				t.Errorf("%s %v: %g + %g != %g", id, zs, d12, d23, d13)
			}
		}
	}
}

func betweenInputOrder[T Float](t *testing.T) {
	t.Helper()
	c, err := NewCosmology[T](70, 0.1, 2, Lambda[T](), NoRadiation[T]())
	if err != nil {
		t.Fatal(err)
	}
	for _, f := range []func(*Cosmology[T], T, T) (T, error){ComovingDistanceBetween[T], AngularDiameterDistanceBetween[T]} {
		for _, v := range []struct {
			z1, z2 float64
			name   string
		}{
			{math.Inf(1), math.NaN(), "z1"},
			{math.Inf(-1), 1, "z1"},
			{math.NaN(), -1, "z1"},
			{1, -1, "z2"},
			{1, math.Inf(-1), "z2"},
			{2, 1, "z2"},
		} {
			_, err := f(&c, T(v.z1), T(v.z2))
			var invalid *InvalidInputError
			if !errors.As(err, &invalid) || invalid.Name != v.name {
				t.Errorf("%v: %v", v, err)
			}
		}
		for _, z := range []T{T(math.Copysign(0, -1)), 0, 1, 1100} {
			if d, err := f(&c, z, z); err != nil || d != 0 {
				t.Errorf("empty z=%g: %g %v", z, d, err)
			}
		}
	}
}

func TestBetweenDistancesCheckInputsInOrderAndAcceptEmptyIntervals(t *testing.T) {
	betweenInputOrder[float64](t)
	betweenInputOrder[float32](t)
}
