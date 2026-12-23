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

// Scenario: Independent and correlated propagation.
func TestUncertainIndependentAndCorrelated(t *testing.T) {
	o := Output[float64]{Value: 3, Gradient: []float64{2, 3}}
	p, err := Propagate(in2(0.1, 0.2), nil, o)
	if err != nil {
		t.Fatal(err)
	}
	if want := math.Sqrt(0.2*0.2 + 0.6*0.6); math.Abs(float64(p.Output.StdDev)-want) > 1e-15 {
		t.Fatalf("independent: %v want %v", p.Output.StdDev, want)
	}
	r := [][]float64{{1, 0.5}, {0.5, 1}}
	p, err = Propagate(in2(0.1, 0.2), r, o)
	if err != nil {
		t.Fatal(err)
	}
	want := math.Sqrt(0.2*0.2 + 0.6*0.6 + 2*2*3*0.1*0.2*0.5)
	if math.Abs(float64(p.Output.StdDev)-want) > 1e-14 {
		t.Fatalf("correlated: %v want %v", p.Output.StdDev, want)
	}
	p, _ = Propagate(in2(0, 0.2), r, o)
	if math.Abs(float64(p.Output.StdDev)-0.6) > 1e-15 {
		t.Fatalf("exact input contributed: %v", p.Output.StdDev)
	}
	p, _ = Propagate(in2(0, 0), r, o)
	if p.Output.StdDev != 0 || len(p.Gradient) != 2 {
		t.Fatalf("all exact: %+v", p)
	}
	bad := [][]float64{{1, 2}, {2, 1}}
	if _, err = Propagate(in2(0.1, 0.2), bad, o); !errors.Is(err, ErrBadCorrelation) {
		t.Fatalf("bad correlation: %v", err)
	}
	if _, err = Propagate(in2(0.1, 0.2), [][]float64{{1, 1}, {1, 1}}, o); err != nil {
		t.Fatalf("rank deficient matrix rejected: %v", err)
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
		if !errors.As(err, &e) || e.Input != "a" || !strings.Contains(err.Error(), "`a`") {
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
	if err != nil || p.Output.Warning == nil || p.Output.Warning.Input != "om0" || p.Output.Warning.Kind != NearLimit {
		t.Fatalf("warning: %+v %v", p, err)
	}
	if got := p.Output.Warning.String(); got != "near_limit: om0" {
		t.Fatal(got)
	}
	if !strings.Contains(p.Output.String(), "(warning: near_limit: om0)") {
		t.Fatal(p.Output.String())
	}
	p, _ = Propagate(mk(1, 0.07), nil, o)
	if p.Output.Warning != nil {
		t.Fatal("unexpected warning")
	}
	_, err = Propagate(mk(-0.1, 0.01), nil, o)
	var ie *InvalidInputError
	if !errors.As(err, &ie) || ie.Name != "om0" {
		t.Fatalf("nominal: %v", err)
	}
	_, err = Propagate(mk(math.NaN(), 0.01), nil, o)
	if !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("nan: %v", err)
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
	// Far from the seam: the side is decided by the offset, no warning.
	p, err := Propagate(in2(0.1, 0.1), nil, seamOutput(1, 0.0001))
	if err != nil || p.Output.Warning != nil || math.Abs(float64(p.Output.StdDev)-0.1) > 1e-15 {
		t.Fatalf("far: %+v %v", p, err)
	}
	// Near the seam: the larger gradient wins, u + s is reported, the gradient is scaled.
	p, err = Propagate(in2(0.1, 0.1), nil, seamOutput(0.05, 0.0001))
	if err != nil || p.Output.Warning == nil || p.Output.Warning.Kind != NearLimit {
		t.Fatalf("near: %+v %v", p, err)
	}
	u, s := 0.3, 0.0001
	if math.Abs(float64(p.Output.StdDev)-(u+s)) > 1e-15 || math.Abs(p.Gradient[1]-3*(u+s)/u) > 1e-12 {
		t.Fatalf("near values: %+v", p)
	}
	// Linked inputs.
	r := [][]float64{{1, 1}, {1, 1}}
	p, err = Propagate(in2(0.1, 0.1), r, seamOutput(0.05, 0))
	if err != nil || math.Abs(float64(p.Output.StdDev)-0.3) > 1e-14 {
		t.Fatalf("linked: %+v %v", p, err)
	}
	// Exact inputs: no division by zero.
	ex := in2(0, 0)
	p, err = Propagate(ex, nil, seamOutput(0, 0))
	if err != nil || p.Output.StdDev != 0 || math.IsNaN(p.Gradient[0]) {
		t.Fatalf("exact: %+v %v", p, err)
	}
	// Two seams give four combinations.
	n := 0
	o := seamOutput(0.05, 0.0001)
	o.Seams = append(o.Seams, Seam[float64]{Name: "b", Offset: 0.05, Gradient: []float64{0, 1}, Step: 0.0001})
	o.Branch = func(above []bool) []float64 { n++; return []float64{1, 1} }
	if _, err = Propagate(in2(0.1, 0.1), nil, o); err != nil || n != 4 {
		t.Fatalf("combinations %d %v", n, err)
	}
}

// Scenario: Jumps and unavailable outputs.
func TestUncertainJumps(t *testing.T) {
	jump := seamOutput(0.05, 0.1)
	_, err := Propagate(in2(0.1, 0.1), nil, jump)
	var ue *UnavailableError
	if !errors.As(err, &ue) || !errors.Is(err, ErrUnavailable) {
		t.Fatalf("jump: %v", err)
	}
	good := Output[float64]{Value: 5, Gradient: []float64{1, 1}}
	f, err := PropagateOutputs(in2(0.1, 0.1), nil, []Output[float64]{jump, good})
	if err != nil {
		t.Fatal(err)
	}
	if !math.IsNaN(f[0].Value) || !math.IsNaN(f[0].StdDev) || !errors.As(f[0].Err, &ue) {
		t.Fatalf("lost output: %+v", f[0])
	}
	if f[1].Err != nil || f[1].Value != 5 || math.Abs(f[1].StdDev-math.Sqrt(0.02)) > 1e-15 {
		t.Fatalf("kept output: %+v", f[1])
	}
	if _, err = PropagateOutputs(in2(0.1, 0.1), nil, []Output[float64]{jump, jump}); !errors.Is(err, ErrUnavailable) {
		t.Fatalf("all lost: %v", err)
	}
	inf := Output[float64]{Value: 1, Gradient: []float64{math.Inf(1), 1}}
	if _, err = Propagate(in2(0.1, 0.1), nil, inf); !errors.Is(err, ErrUnavailable) {
		t.Fatalf("infinite gradient: %v", err)
	}
	if p, err := Propagate(in2(0, 0.1), nil, inf); err != nil || p.Gradient[0] != 0 {
		t.Fatalf("exact infinite gradient: %+v %v", p, err)
	}
}

// Scenario: Native Go compatibility. The module has no require line and no go.sum.
func TestUncertainStandardLibraryOnly(t *testing.T) {
	var _ Float = float32(0)
	p, err := Propagate([]Input[float32]{{Name: "x", Measured: Measured[float32]{Value: 1, StdDev: 0.5}}}, nil,
		Output[float32]{Value: 2, Gradient: []float32{2}})
	if err != nil || p.Output.StdDev != 1 {
		t.Fatalf("float32: %+v %v", p, err)
	}
}
