package cosmo

import (
	"errors"
	"fmt"
	"math"
)

// This file is the native Go core of first-order uncertainty propagation. It follows the
// rules of src/uncertain.rs: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] with
// identity correlation by default, exact inputs contribute nothing, and a seam is a corner
// (add its step) or a jump (the output is unavailable).

// The sentinels of the uncertainty errors, for errors.Is.
var (
	// ErrBadStdDev matches every BadStdDevError.
	ErrBadStdDev = errors.New("bad standard deviation")
	// ErrBadCorrelation matches every BadCorrelationError.
	ErrBadCorrelation = errors.New("bad correlation matrix")
	// ErrUnavailable matches every UnavailableError.
	ErrUnavailable = errors.New("unavailable")
)

// BadStdDevError says that a standard deviation is negative, infinite or NaN.
type BadStdDevError struct {
	Input string // the input name, empty for an unnamed measurement
}

// Error returns the same text as the Rust Display.
func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input `" + e.Input + "` is negative, infinite or NaN"
}

// Is reports whether target is ErrBadStdDev.
func (e *BadStdDevError) Is(target error) bool { return target == ErrBadStdDev }

// BadCorrelationError says that a correlation matrix is not a valid one.
type BadCorrelationError struct {
	Reason string // the violated condition
}

// Error returns the same text as the Rust Display.
func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// Is reports whether target is ErrBadCorrelation.
func (e *BadCorrelationError) Is(target error) bool { return target == ErrBadCorrelation }

// UnavailableError says that an output has no finite single-valued linear uncertainty.
type UnavailableError struct {
	Reason string // explanation naming the affected input
}

// Error returns the same text as the Rust Display.
func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// Is reports whether target is ErrUnavailable.
func (e *UnavailableError) Is(target error) bool { return target == ErrUnavailable }

func unavailable(reason string) error { return &UnavailableError{Reason: reason} }

// Measured is a nominal value and a checked standard deviation in the same unit.
type Measured[T Float] struct {
	Value  T // the nominal value
	StdDev T // the standard uncertainty, zero for an exact input
}

// NewMeasured packs a value and a standard deviation. It returns a *BadStdDevError when the
// standard deviation is negative, infinite or NaN. The domain of the value is not checked.
func NewMeasured[T Float](value, stdDev T) (Measured[T], error) {
	if !isFinite(stdDev) || stdDev < 0 {
		return Measured[T]{}, &BadStdDevError{}
	}
	return Measured[T]{Value: value, StdDev: stdDev}, nil
}

// Exact packs an exact value, with standard deviation zero.
func Exact[T Float](value T) Measured[T] { return Measured[T]{Value: value} }

// Validate returns a *BadStdDevError naming input when the standard deviation is invalid.
func (m Measured[T]) Validate(input string) error {
	if !isFinite(m.StdDev) || m.StdDev < 0 {
		return &BadStdDevError{Input: input}
	}
	return nil
}

// WarningKind is the category of a nonfatal warning.
type WarningKind int

// The warning categories.
const (
	// NearLimit says that the two-standard-deviation interval crosses a domain edge or corner.
	NearLimit WarningKind = iota + 1
)

// Warning identifies the input that is responsible for a nonfatal condition.
type Warning struct {
	Kind  WarningKind // the category
	Input string      // the input name
}

// String returns the same text as the Rust Display.
func (w Warning) String() string { return "near_limit: " + w.Input }

// Uncertain is a nominal output and its standard deviation, in the plain output's unit.
type Uncertain[T Float] struct {
	Value   T        // the plain result
	StdDev  T        // the propagated standard deviation
	Warning *Warning // a nonfatal domain or corner warning, or nil
}

// String returns the same text as the Rust Display.
func (u Uncertain[T]) String() string {
	s := fmt.Sprintf("%v +/- %v", u.Value, u.StdDev)
	if u.Warning != nil {
		s += " (warning: " + u.Warning.String() + ")"
	}
	return s
}

// Field is one independently available output of a multi-output calculation. When Err is
// not nil, Value and StdDev are NaN and Err explains why (it matches ErrUnavailable).
type Field[T Float] struct {
	Uncertain[T]
	Err error
}

// Propagated is an uncertain scalar output together with every partial derivative.
type Propagated[T Float] struct {
	Output   Uncertain[T] // the output including its warning
	Gradient []T          // the full gradient, including exact inputs
}

// Range is the closed domain of an input; use -Inf or +Inf for no bound.
type Range struct {
	Lo, Hi float64
}

// Unbounded is the range with no bound.
var Unbounded = Range{Lo: math.Inf(-1), Hi: math.Inf(1)}

// Input is one measured input of a propagation.
type Input[T Float] struct {
	Name     string // the name used in errors and warnings
	Measured Measured[T]
	Range    Range // the domain; the zero value means Unbounded
}

func (in Input[T]) bounds() Range {
	if in.Range == (Range{}) {
		return Unbounded
	}
	return in.Range
}

// Seam is a place where the formula, a clamp or a regime changes.
type Seam[T Float] struct {
	Name string // the name used in the warning
	// Offset is the nominal value of the branch-deciding quantity minus its threshold.
	Offset T
	// Gradient is the gradient of that quantity in the inputs; it gives its deviation.
	Gradient []T
	// Step is the runtime size of the jump of the output across the seam.
	Step T
}

// Output is one result of a calculation over the inputs.
type Output[T Float] struct {
	Name  string
	Value T
	// Gradient is the complete gradient when the output has no seam.
	Gradient []T
	// Seams lists the seams of the output. Branch must then be set.
	Seams []Seam[T]
	// Branch returns the complete gradient for one choice of side per seam: true is the side
	// above the threshold. Propagation calls it for every combination of nearby seams.
	Branch func(above []bool) []T
}

// cornerRatio is the largest ratio of a seam step to the deviation that is still a corner.
const cornerRatio = 0.01

// maxSeams limits the 2^n side combinations of one output.
const maxSeams = 8

func badCorr(reason string) error { return &BadCorrelationError{Reason: reason} }

// cholesky checks a correlation matrix and returns its lower triangle factor. A nil matrix
// is the identity.
func cholesky[T Float](r [][]T, n int) ([][]float64, error) {
	a := make([][]float64, n)
	for i := range a {
		a[i] = make([]float64, n)
		a[i][i] = 1
	}
	if r != nil {
		if len(r) != n {
			return nil, badCorr("must have one row per input")
		}
		for i, row := range r {
			if len(row) != n {
				return nil, badCorr("must be square")
			}
			for j, x := range row {
				a[i][j] = float64(x)
			}
		}
	}
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			x, y := a[i][j], a[j][i]
			if math.IsNaN(x) || math.IsInf(x, 0) || (x != y) {
				return nil, badCorr("must be finite and symmetric")
			}
			if i == j && x != 1 {
				return nil, badCorr("must have diagonal 1")
			}
			if math.Abs(x) > 1 {
				return nil, badCorr("must be positive semidefinite")
			}
		}
	}
	const tol = 64 * 0x1p-52
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for i := 0; i < n; i++ {
		for j := 0; j <= i; j++ {
			x := a[i][j]
			for k := 0; k < j; k++ {
				x -= l[i][k] * l[j][k]
			}
			switch {
			case i == j:
				if x < -tol {
					return nil, badCorr("must be positive semidefinite")
				}
				l[i][j] = math.Sqrt(math.Max(x, 0))
			case l[j][j] > 0:
				l[i][j] = x / l[j][j]
			default:
				if math.Abs(x) > tol {
					return nil, badCorr("must be positive semidefinite")
				}
			}
		}
	}
	return l, nil
}

// deviation is sqrt(sum g[i] g[j] s[i] s[j] r[i][j]) for r = l l^T. Exact inputs add nothing.
func deviation(g, s []float64, l [][]float64) (float64, error) {
	norm := 0.0
	for k := range g {
		dot := 0.0
		for i := range g {
			if s[i] != 0 {
				dot += g[i] * s[i] * l[i][k]
			}
		}
		norm = math.Hypot(norm, dot)
	}
	if math.IsNaN(norm) || math.IsInf(norm, 0) {
		return 0, unavailable("propagated standard deviation is not finite")
	}
	return norm, nil
}

func toF64[T Float](x []T) []float64 {
	out := make([]float64, len(x))
	for i, v := range x {
		out[i] = float64(v)
	}
	return out
}

// checkInputs validates the standard deviations and the nominal ranges, then returns the
// standard deviations and the near_limit warning of the first input whose interval leaves
// its range.
func checkInputs[T Float](in []Input[T]) (s []float64, warning *Warning, err error) {
	s = make([]float64, len(in))
	for i, x := range in {
		if err = x.Measured.Validate(x.Name); err != nil {
			return nil, nil, err
		}
		s[i] = float64(x.Measured.StdDev)
	}
	for _, x := range in {
		r, v := x.bounds(), float64(x.Measured.Value)
		if math.IsNaN(v) || math.IsInf(v, 0) || v < r.Lo || v > r.Hi {
			return nil, nil, &InvalidInputError{Name: x.Name, Reason: "outside its domain"}
		}
	}
	for i, x := range in {
		r, v := x.bounds(), float64(x.Measured.Value)
		if s[i] > 0 && (v-2*s[i] < r.Lo || v+2*s[i] > r.Hi) {
			warning = &Warning{Kind: NearLimit, Input: x.Name}
			break
		}
	}
	return s, warning, nil
}

// finish rounds the result to T and rejects an overflow.
func finish[T Float](value T, sd float64, g []float64, w *Warning) (Propagated[T], error) {
	out := Propagated[T]{Output: Uncertain[T]{Value: value, StdDev: T(sd), Warning: w}}
	out.Gradient = make([]T, len(g))
	for i, x := range g {
		out.Gradient[i] = T(x)
		if !isFinite(out.Gradient[i]) {
			return Propagated[T]{}, unavailable("output uncertainty or gradient overflows the result type")
		}
	}
	if !isFinite(out.Output.StdDev) {
		return Propagated[T]{}, unavailable("output uncertainty or gradient overflows the result type")
	}
	return out, nil
}

// clean replaces a non-finite partial derivative of an exact input by zero. For an input
// with uncertainty (or when full is set) it is an unavailable output.
func clean(g, s []float64, names []string, full bool) error {
	for i := range g {
		if math.IsNaN(g[i]) || math.IsInf(g[i], 0) {
			if full || s[i] > 0 {
				return unavailable(names[i])
			}
			g[i] = 0
		}
	}
	return nil
}

// propagateOne computes one output given the checked inputs.
func propagateOne[T Float](in []Input[T], s []float64, l [][]float64, w *Warning, o Output[T]) (Propagated[T], error) {
	names := make([]string, len(in))
	for i, x := range in {
		names[i] = x.Name
	}
	n := len(in)
	if len(o.Seams) == 0 {
		g := toF64(o.Gradient)
		if len(g) != n {
			return Propagated[T]{}, unavailable("gradient length differs from the input count")
		}
		if err := clean(g, s, names, false); err != nil {
			return Propagated[T]{}, err
		}
		sd, err := deviation(g, s, l)
		if err != nil {
			return Propagated[T]{}, err
		}
		return finish(o.Value, sd, g, w)
	}
	return propagateSeams(in, s, l, w, o, names)
}

func propagateSeams[T Float](in []Input[T], s []float64, l [][]float64, w *Warning, o Output[T], names []string) (Propagated[T], error) {
	if o.Branch == nil || len(o.Seams) > maxSeams {
		return Propagated[T]{}, unavailable("seam gradients are not available")
	}
	n := len(in)
	k := len(o.Seams)
	above := make([]bool, k)
	near := make([]bool, k)
	step, anyNear := 0.0, false
	for i, sm := range o.Seams {
		q, err := deviation(toF64(sm.Gradient), s, l)
		if err != nil {
			return Propagated[T]{}, err
		}
		off := float64(sm.Offset)
		above[i] = off >= 0
		if math.Abs(off) <= 2*q {
			near[i], anyNear = true, true
			step += math.Abs(float64(sm.Step))
			if w == nil {
				w = &Warning{Kind: NearLimit, Input: sm.Name}
			}
		}
	}
	// Compare the complete gradient of every side combination of the nearby seams.
	var best []float64
	u := -1.0
	var free []int
	for i, b := range near {
		if b {
			free = append(free, i)
		}
	}
	for mask := 0; mask < 1<<len(free); mask++ {
		side := append([]bool(nil), above...)
		for j, idx := range free {
			side[idx] = mask>>j&1 == 1
		}
		g := toF64(o.Branch(side))
		if len(g) != n {
			return Propagated[T]{}, unavailable("gradient length differs from the input count")
		}
		if err := clean(g, s, names, false); err != nil {
			return Propagated[T]{}, err
		}
		d, err := deviation(g, s, l)
		if err != nil {
			return Propagated[T]{}, err
		}
		if d > u {
			u, best = d, g
		}
	}
	if !anyNear {
		return finish(o.Value, u, best, w)
	}
	if step > cornerRatio*u {
		reason := o.Seams[free[0]].Name
		return Propagated[T]{}, unavailable(reason + ": output jumps across the seam")
	}
	if u > 0 {
		f := (u + step) / u
		for i := range best {
			best[i] *= f
		}
	}
	return finish(o.Value, u+step, best, w)
}

// PropagateOutputs computes several outputs of the same inputs. corr is nil for identity
// correlation, or a symmetric positive semidefinite matrix with unit diagonal. An output
// that has no usable linear uncertainty has NaN fields and an Err that matches
// ErrUnavailable; the others stay usable. When every output is lost it returns an error.
func PropagateOutputs[T Float](in []Input[T], corr [][]T, outs []Output[T]) ([]Field[T], error) {
	s, w, err := checkInputs(in)
	if err != nil {
		return nil, err
	}
	l, err := cholesky(corr, len(in))
	if err != nil {
		return nil, err
	}
	fields := make([]Field[T], len(outs))
	lost := 0
	nan := T(math.NaN())
	for i, o := range outs {
		p, perr := propagateOne(in, s, l, w, o)
		if perr != nil {
			var ue *UnavailableError
			if !errors.As(perr, &ue) {
				return nil, perr
			}
			fields[i] = Field[T]{Uncertain: Uncertain[T]{Value: nan, StdDev: nan}, Err: perr}
			lost++
			continue
		}
		fields[i] = Field[T]{Uncertain: p.Output}
	}
	if len(outs) > 0 && lost == len(outs) {
		return nil, fields[0].Err
	}
	return fields, nil
}

// Propagate computes one output of the inputs. An output with no usable linear uncertainty
// is an error that matches ErrUnavailable.
func Propagate[T Float](in []Input[T], corr [][]T, o Output[T]) (Propagated[T], error) {
	s, w, err := checkInputs(in)
	if err != nil {
		return Propagated[T]{}, err
	}
	l, err := cholesky(corr, len(in))
	if err != nil {
		return Propagated[T]{}, err
	}
	return propagateOne(in, s, l, w, o)
}
