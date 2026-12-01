package cosmo

import (
	"errors"
	"math"
	"testing"
)

func timeReplays[T Float](t *testing.T) {
	t.Helper()
	r := replayModelOnly(t, "hubble_time", func(_ string, c *Cosmology[T]) T { return HubbleTime(c) })
	if r.rows != 24 || r.errorRows != 0 {
		t.Errorf("HubbleTime: %+v", r)
	}
	for _, v := range []struct {
		name   string
		f      func(*Cosmology[T], T) (T, error)
		errors int
	}{
		{"lookback_time", LookbackTime[T], 10}, {"age", Age[T], 25},
	} {
		r := replayZ(t, v.name, func(_ string, c *Cosmology[T], z T) (T, error) { return v.f(c, z) })
		if r.rows != 360 || r.errorRows != v.errors {
			t.Errorf("%s: %+v", v.name, r)
		}
	}
}

func TestTimeAndAgeReplayTheFixtures(t *testing.T) {
	timeReplays[float64](t)
	timeReplays[float32](t)
}

func TestLookbackTimeAtZeroIsExactlyZero(t *testing.T) {
	for id, c := range fixtureModels[float64](t) {
		if got, err := LookbackTime(&c, 0); err != nil || got != 0 {
			t.Errorf("%s: %g %v", id, got, err)
		}
	}
}

func TestAgeAndLookbackTimeSumToThePresentAge(t *testing.T) {
	for id, c := range fixtureModels[float64](t) {
		for _, z := range []float64{0.01, 1, 10, 1100} {
			now, e1 := Age(&c, 0)
			then, e2 := Age(&c, z)
			elapsed, e3 := LookbackTime(&c, z)
			if e1 != nil || e2 != nil || e3 != nil {
				continue
			}
			if !(math.Abs(now-elapsed-then) <= 128*epsilon[float64]()*now) {
				t.Errorf("%s z=%g: now=%g elapsed=%g then=%g", id, z, now, elapsed, then)
			}
		}
	}
}

func TestEinsteinDeSitterAgeIsTwoThirdsOfTheHubbleTime(t *testing.T) {
	c, err := Flat(70.0, 1.0, Lambda[float64](), NoRadiation[float64]())
	if err != nil {
		t.Fatal(err)
	}
	want := 2.0 / 3.0 * HubbleTime(&c)
	got, err := Age(&c, 0)
	if err != nil || !(math.Abs(got-want) <= 16*epsilon[float64]()*want) {
		t.Fatalf("age=%g want=%g err=%v", got, want, err)
	}
}

func TestInvalidRedshiftsAreCheckedBeforeTheAgeDomain(t *testing.T) {
	c, err := Flat(70.0, 0.0, Lambda[float64](), NoRadiation[float64]())
	if err != nil {
		t.Fatal(err)
	}
	for _, z := range []float64{-1, math.NaN(), math.Inf(1), math.Inf(-1)} {
		for _, f := range []func(*Cosmology[float64], float64) (float64, error){Age[float64], LookbackTime[float64]} {
			_, err := f(&c, z)
			var invalid *InvalidInputError
			if !errors.As(err, &invalid) || invalid.Name != "z" {
				t.Errorf("z=%g: %v", z, err)
			}
		}
	}
	_, err = Age(&c, 1)
	var noValue *NoValueError
	if !errors.Is(err, ErrNoValue) || !errors.As(err, &noValue) {
		t.Fatalf("age: %v", err)
	}
	got, err := LookbackTime(&c, 1)
	want := HubbleTime(&c) * math.Ln2
	if err != nil || !(math.Abs(got-want) <= 16*epsilon[float64]()*want) {
		t.Fatalf("lookback=%g want=%g err=%v", got, want, err)
	}
}
