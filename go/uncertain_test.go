package cosmo

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func in2(s0, s1 float64) []Input[float64] {
	return []Input[float64]{
		{Name: "a", Measured: Measured[float64]{Value: 1, StdDev: s0}},
		{Name: "b", Measured: Measured[float64]{Value: 2, StdDev: s1}},
	}
}

func near(t *testing.T, what string, got, want, tol float64) {
	t.Helper()
	if math.Abs(got-want) > tol {
		t.Fatalf("%s: %v want %v", what, got, want)
	}
}

// Scenario: Independent and correlated propagation.
func TestUncertainIndependentAndCorrelated(t *testing.T) {
	o := Output[float64]{Value: 3, Gradient: []float64{2, 3}}
	r := [][]float64{{1, 0.5}, {0.5, 1}}
	p, err := Propagate(in2(0.1, 0.2), nil, o)
	if err != nil {
		t.Fatal(err)
	}
	near(t, "independent", p.Output.StdDev, math.Sqrt(0.2*0.2+0.6*0.6), 1e-15)
	p, _ = Propagate(in2(0.1, 0.2), r, o)
	near(t, "correlated", p.Output.StdDev, math.Sqrt(0.2*0.2+0.6*0.6+2*2*3*0.1*0.2*0.5), 1e-14)
	p, _ = Propagate(in2(0, 0.2), r, o)
	near(t, "exact input", p.Output.StdDev, 0.6, 1e-15)
	p, _ = Propagate(in2(0, 0), r, o)
	if p.Output.StdDev != 0 || len(p.Gradient) != 2 {
		t.Fatalf("all exact: %+v", p)
	}
	if _, err = Propagate(in2(0.1, 0.2), [][]float64{{1, 2}, {2, 1}}, o); !errors.Is(err, ErrBadCorrelation) {
		t.Fatalf("bad correlation: %v", err)
	}
}

// Scenario: Invalid standard deviations.
func TestUncertainInvalidStdDev(t *testing.T) {
	for _, s := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := NewMeasured(1.0, s)
		var e *BadStdDevError
		if !errors.As(err, &e) || !errors.Is(err, ErrBadStdDev) || !strings.Contains(err.Error(), "std_dev") {
			t.Fatalf("std %v: %v", s, err)
		}
		_, err = Propagate(in2(s, 0), nil, Output[float64]{Gradient: []float64{1, 1}})
		if !errors.As(err, &e) || e.Input != "a" {
			t.Fatalf("named std %v: %v", s, err)
		}
	}
	if m, err := NewMeasured(1.0, 0); err != nil || m.StdDev != 0 || Exact(2.0).StdDev != 0 {
		t.Fatal("valid values rejected")
	}
}

// Scenario: Range warnings and nominal errors.
func TestUncertainRanges(t *testing.T) {
	mk := func(v, s float64) []Input[float64] {
		return []Input[float64]{{Name: "om0", Measured: Measured[float64]{Value: v, StdDev: s}, Range: Range{Lo: 0, Hi: math.Inf(1)}}}
	}
	o := Output[float64]{Value: 1, Gradient: []float64{1}}
	p, err := Propagate(mk(0.1, 0.07), nil, o)
	if err != nil || p.Output.Warning == nil || p.Output.Warning.Kind != NearLimit || !strings.Contains(p.Output.String(), "(warning: near_limit: om0)") {
		t.Fatalf("warning: %+v %v", p, err)
	}
	if p, _ = Propagate(mk(1, 0.07), nil, o); p.Output.Warning != nil {
		t.Fatal("unexpected warning")
	}
	_, err = Propagate(mk(-0.1, 0.01), nil, o)
	var ie *InvalidInputError
	if !errors.As(err, &ie) || ie.Name != "om0" {
		t.Fatalf("nominal: %v", err)
	}
}

func seamOutput(offset, step float64) Output[float64] {
	return Output[float64]{
		Name: "f", Value: 1,
		Seams: []Seam[float64]{{Name: "a", Offset: offset, Gradient: []float64{1, 0}, Step: step}},
		Branch: func(above []bool) []float64 {
			if above[0] {
				return []float64{1, 0}
			}
			return []float64{0, 3}
		},
	}
}

// Scenario: Corners with linked and exact inputs.
func TestUncertainCorners(t *testing.T) {
	p, err := Propagate(in2(0.1, 0.1), nil, seamOutput(1, 0.0001))
	if err != nil || p.Output.Warning != nil {
		t.Fatalf("far: %+v %v", p, err)
	}
	p, err = Propagate(in2(0.1, 0.1), nil, seamOutput(0.05, 0.0001))
	if err != nil || p.Output.Warning == nil || p.Output.Warning.Kind != NearLimit {
		t.Fatalf("near: %+v %v", p, err)
	}
	u, s := 0.3, 0.0001
	near(t, "u+s", p.Output.StdDev, u+s, 1e-15)
	near(t, "scaled gradient", p.Gradient[1], 3*(u+s)/u, 1e-12)
	p, err = Propagate(in2(0, 0), nil, seamOutput(0, 0))
	if err != nil || p.Output.StdDev != 0 || math.IsNaN(p.Gradient[0]) {
		t.Fatalf("exact: %+v %v", p, err)
	}
}

// Scenario: Jumps and unavailable outputs.
func TestUncertainJumps(t *testing.T) {
	jump := seamOutput(0.05, 0.1)
	var ue *UnavailableError
	if _, err := Propagate(in2(0.1, 0.1), nil, jump); !errors.As(err, &ue) || !errors.Is(err, ErrUnavailable) {
		t.Fatalf("jump: %v", err)
	}
	good := Output[float64]{Value: 5, Gradient: []float64{1, 1}}
	f, err := PropagateOutputs(in2(0.1, 0.1), nil, []Output[float64]{jump, good})
	if err != nil || !math.IsNaN(f[0].Value) || !math.IsNaN(f[0].StdDev) || !errors.As(f[0].Err, &ue) {
		t.Fatalf("lost output: %+v %v", f, err)
	}
	if f[1].Err != nil || f[1].Value != 5 {
		t.Fatalf("kept output: %+v", f[1])
	}
	if _, err = PropagateOutputs(in2(0.1, 0.1), nil, []Output[float64]{jump, jump}); !errors.Is(err, ErrUnavailable) {
		t.Fatalf("all lost: %v", err)
	}
}

// Scenario: Native Go compatibility. The module has no require line and no go.sum.
func TestUncertainStandardLibraryOnly(t *testing.T) {
	p, err := Propagate([]Input[float32]{{Name: "x", Measured: Measured[float32]{Value: 1, StdDev: 0.5}}}, nil,
		Output[float32]{Value: 2, Gradient: []float32{2}})
	if err != nil || p.Output.StdDev != 1 {
		t.Fatalf("float32: %+v %v", p, err)
	}
}
