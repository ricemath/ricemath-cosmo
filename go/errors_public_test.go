package cosmo

import (
	"errors"
	"fmt"
	"math"
	"sync"
	"testing"
)

type publicErrorCase struct {
	name string
	call func() error
	is   error
	want string // expected field name for InvalidInput
}

// publicErrorCases returns ordinary public calls that end in each core error kind.
// The extreme matter density is the exhaustion witness: its age integral reaches the interval limit.
func publicErrorCases(t *testing.T) []publicErrorCase {
	t.Helper()
	extreme, err := NewCosmology(70.0, math.MaxFloat64, 0.7, Lambda[float64](), NewRadiation(2.725, 3.046))
	if err != nil {
		t.Fatal(err)
	}
	ok, err := Flat(70.0, 0.3, Lambda[float64](), NoRadiation[float64]())
	if err != nil {
		t.Fatal(err)
	}
	return []publicErrorCase{
		{"invalid", func() error { _, e := Age(&ok, -1); return e }, ErrInvalidInput, "z"},
		{"no value", func() error { _, e := DistanceModulus(&ok, 0); return e }, ErrNoValue, ""},
		{"no convergence", func() error { _, e := Age(&extreme, 0); return e }, ErrNoConvergence, ""},
	}
}

// Given ordinary public calls returning each core error kind, when they run in turn and
// from eight goroutines, then errors.Is and errors.As agree on kind, field and reason with no leakage.
func TestPublicErrorKindsSuccessiveAndConcurrent(t *testing.T) {
	cases := publicErrorCases(t)
	// check returns an empty string on success, otherwise the failure text.
	check := func(i int) string {
		c := cases[i%len(cases)]
		err := c.call()
		wrapped := fmt.Errorf("ctx: %w", err)
		for _, k := range []error{ErrInvalidInput, ErrNoValue, ErrNoConvergence} {
			if errors.Is(wrapped, k) != errors.Is(c.is, k) {
				return fmt.Sprintf("%s: Is(%v) wrong for %v", c.name, k, err)
			}
		}
		var invalid *InvalidInputError
		var none *NoValueError
		var nc *NoConvergenceError
		isInvalid, isNone, isNC := errors.Is(c.is, ErrInvalidInput), errors.Is(c.is, ErrNoValue), errors.Is(c.is, ErrNoConvergence)
		if errors.As(wrapped, &invalid) != isInvalid || errors.As(wrapped, &none) != isNone || errors.As(wrapped, &nc) != isNC {
			return fmt.Sprintf("%s: As wrong for %v", c.name, err)
		}
		if isInvalid && (invalid.Name != c.want || invalid.Reason == "") {
			return fmt.Sprintf("%s: field %q reason %q", c.name, invalid.Name, invalid.Reason)
		}
		if (isNone && none.Reason == "") || (isNC && nc.Reason == "") {
			return c.name + ": empty reason"
		}
		return ""
	}
	for i := 0; i < 9; i++ {
		if msg := check(i); msg != "" {
			t.Fatal(msg)
		}
	}
	failures := make(chan string, 8)
	var wg sync.WaitGroup
	for g := 0; g < 8; g++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for i := g; i < g+60; i++ {
				if err := check(i); err != nil {
					failures <- err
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
