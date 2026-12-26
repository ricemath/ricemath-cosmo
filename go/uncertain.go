package cosmo

import (
	"errors"
	"fmt"
	"math"
)

// Native Go first-order uncertainty propagation, following src/uncertain.rs: a seam is a
// corner (add its step) or a jump (the output is unavailable).

// The sentinels of the uncertainty errors, for errors.Is.
var (
	ErrBadStdDev      = errors.New("bad standard deviation") // matches BadStdDevError
	ErrBadCorrelation = errors.New("bad correlation matrix") // matches BadCorrelationError
	ErrUnavailable    = errors.New("unavailable")            // matches UnavailableError
)

// BadStdDevError says that a standard deviation is negative, infinite or NaN.
type BadStdDevError struct {
	Input string // the input name, empty for an unnamed measurement
}

// Error returns the same text as the Rust Display.
func (e *BadStdDevError) Error() string {
	of := ""
	if e.Input != "" {
		of = " of input `" + e.Input + "`"
	}
	return "std_dev" + of + " is negative, infinite or NaN"
}

// Is reports whether target is ErrBadStdDev.
func (e *BadStdDevError) Is(target error) bool { return target == ErrBadStdDev }

// BadCorrelationError says that a correlation matrix is not a valid one.
type BadCorrelationError struct{ Reason string } // Reason is the violated condition

// Error returns the same text as the Rust Display.
func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// Is reports whether target is ErrBadCorrelation.
func (e *BadCorrelationError) Is(target error) bool { return target == ErrBadCorrelation }

// UnavailableError says that an output has no finite single-valued linear uncertainty.
type UnavailableError struct{ Reason string } // Reason names the affected input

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
	m := Measured[T]{Value: value, StdDev: stdDev}
	if err := m.Validate(""); err != nil {
		return Measured[T]{}, err
	}
	return m, nil
}

// Validate returns a *BadStdDevError naming input when the standard deviation is invalid.
func (m Measured[T]) Validate(input string) error {
	if !isFinite(m.StdDev) || m.StdDev < 0 {
		return &BadStdDevError{Input: input}
	}
	return nil
}

// WarningKind is the category of a nonfatal warning.
type WarningKind int

// NearLimit says that the two-standard-deviation interval crosses a domain edge or corner.
const NearLimit WarningKind = 1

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
type Range struct{ Lo, Hi float64 }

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
	Name     string // the name used in the warning
	Offset   T      // the branch-deciding quantity minus its threshold
	Gradient []T    // the gradient of that quantity in the inputs
	Step     T      // the runtime size of the jump of the output across the seam
}

// Output is one result of a calculation over the inputs.
type Output[T Float] struct {
	Name     string
	Value    T
	Gradient []T       // the complete gradient when the output has no seam
	Seams    []Seam[T] // the seams of the output; Branch must then be set
	// Branch returns the complete gradient for one side per seam (true is above the threshold).
	Branch func(above []bool) []T
}

// cornerRatio is the largest ratio of a seam step to the deviation that is still a corner.
// maxSeams limits the 2^n side combinations of one output.
const (
	cornerRatio = 0.01
	maxSeams    = 8
)

func badCorr(reason string) error { return &BadCorrelationError{Reason: reason} }

// corrMatrix copies r (nil is the identity) into an n by n matrix and checks its shape.
func corrMatrix[T Float](r [][]T, n int) ([][]float64, error) {
	a := make([][]float64, n)
	for i := range a {
		a[i] = make([]float64, n)
		a[i][i] = 1
	}
	if r == nil {
		return a, nil
	}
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
	return a, nil
}

// checkCorr checks that a is finite, symmetric, with unit diagonal and entries within one.
func checkCorr(a [][]float64) error {
	for i := range a {
		for j, x := range a[i] {
			switch {
			case math.IsNaN(x) || math.IsInf(x, 0) || x != a[j][i]:
				return badCorr("must be finite and symmetric")
			case i == j && x != 1:
				return badCorr("must have diagonal 1")
			case math.Abs(x) > 1:
				return badCorr("must be positive semidefinite")
			}
		}
	}
	return nil
}

// cholesky checks a correlation matrix and returns its lower triangle factor. A nil matrix
// is the identity.
func cholesky[T Float](r [][]T, n int) ([][]float64, error) {
	a, err := corrMatrix(r, n)
	if err != nil {
		return nil, err
	}
	if err := checkCorr(a); err != nil {
		return nil, err
	}
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	const tol = 64 * 0x1p-52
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
			case math.Abs(x) > tol:
				return nil, badCorr("must be positive semidefinite")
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
		if err := x.Measured.Validate(x.Name); err != nil {
			return nil, nil, err
		}
		s[i] = float64(x.Measured.StdDev)
		r, v := x.bounds(), float64(x.Measured.Value)
		if math.IsNaN(v) || math.IsInf(v, 0) || v < r.Lo || v > r.Hi {
			return nil, nil, &InvalidInputError{Name: x.Name, Reason: "outside its domain"}
		}
		if warning == nil && s[i] > 0 && (v-2*s[i] < r.Lo || v+2*s[i] > r.Hi) {
			warning = &Warning{Kind: NearLimit, Input: x.Name}
		}
	}
	return s, warning, nil
}

// finish rounds the result to T and rejects an overflow.
func finish[T Float](value T, sd float64, g []float64, w *Warning) (Propagated[T], error) {
	out := Propagated[T]{Output: Uncertain[T]{Value: value, StdDev: T(sd), Warning: w}}
	ok := isFinite(out.Output.StdDev)
	for _, x := range g {
		out.Gradient = append(out.Gradient, T(x))
		ok = ok && isFinite(T(x))
	}
	if !ok {
		return Propagated[T]{}, unavailable("output uncertainty or gradient overflows the result type")
	}
	return out, nil
}

// gradDev checks one gradient and returns it with its deviation. A non-finite partial
// derivative of an exact input becomes zero; for an uncertain input the output is unavailable.
func gradDev[T Float](gr []T, s []float64, l [][]float64, names []string) (g []float64, sd float64, err error) {
	g = toF64(gr)
	if len(g) != len(s) {
		return nil, 0, unavailable("gradient length differs from the input count")
	}
	for i := range g {
		if math.IsNaN(g[i]) || math.IsInf(g[i], 0) {
			if s[i] > 0 {
				return nil, 0, unavailable(names[i])
			}
			g[i] = 0
		}
	}
	sd, err = deviation(g, s, l)
	return g, sd, err
}

// propagateOne computes one output given the checked inputs.
func propagateOne[T Float](in []Input[T], s []float64, l [][]float64, w *Warning, o Output[T]) (Propagated[T], error) {
	names := make([]string, len(in))
	for i, x := range in {
		names[i] = x.Name
	}
	if len(o.Seams) > 0 {
		return propagateSeams(s, l, w, o, names)
	}
	g, sd, err := gradDev(o.Gradient, s, l, names)
	if err != nil {
		return Propagated[T]{}, err
	}
	return finish(o.Value, sd, g, w)
}

func propagateSeams[T Float](s []float64, l [][]float64, w *Warning, o Output[T], names []string) (Propagated[T], error) {
	if o.Branch == nil || len(o.Seams) > maxSeams {
		return Propagated[T]{}, unavailable("seam gradients are not available")
	}
	k := len(o.Seams)
	above := make([]bool, k)
	var free []int // the seams within two deviations
	step := 0.0
	for i, sm := range o.Seams {
		q, err := deviation(toF64(sm.Gradient), s, l)
		if err != nil {
			return Propagated[T]{}, err
		}
		off := float64(sm.Offset)
		above[i] = off >= 0
		if math.Abs(off) <= 2*q {
			free = append(free, i)
			step += math.Abs(float64(sm.Step))
			if w == nil {
				w = &Warning{Kind: NearLimit, Input: sm.Name}
			}
		}
	}
	// Compare the complete gradient of every side combination of the nearby seams.
	var best []float64
	u := -1.0
	for mask := 0; mask < 1<<len(free); mask++ {
		side := append([]bool(nil), above...)
		for j, idx := range free {
			side[idx] = mask>>j&1 == 1
		}
		g, d, err := gradDev(o.Branch(side), s, l, names)
		if err != nil {
			return Propagated[T]{}, err
		}
		if d > u {
			u, best = d, g
		}
	}
	if len(free) == 0 {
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
	s, w, l, err := prepare(in, corr)
	if err != nil {
		return nil, err
	}
	fields, lost := make([]Field[T], len(outs)), 0
	nan := T(math.NaN())
	for i, o := range outs {
		p, perr := propagateOne(in, s, l, w, o)
		var ue *UnavailableError
		switch {
		case perr == nil:
			fields[i] = Field[T]{Uncertain: p.Output}
		case errors.As(perr, &ue):
			fields[i], lost = Field[T]{Uncertain: Uncertain[T]{Value: nan, StdDev: nan}, Err: perr}, lost+1
		default:
			return nil, perr
		}
	}
	if len(outs) > 0 && lost == len(outs) {
		return nil, fields[0].Err
	}
	return fields, nil
}

// Propagate computes one output of the inputs. An output with no usable linear uncertainty
// is an error that matches ErrUnavailable.
func Propagate[T Float](in []Input[T], corr [][]T, o Output[T]) (Propagated[T], error) {
	s, w, l, err := prepare(in, corr)
	if err != nil {
		return Propagated[T]{}, err
	}
	return propagateOne(in, s, l, w, o)
}

// prepare checks the inputs and the correlation matrix.
func prepare[T Float](in []Input[T], corr [][]T) (s []float64, w *Warning, l [][]float64, err error) {
	if s, w, err = checkInputs(in); err == nil {
		l, err = cholesky(corr, len(in))
	}
	return
}
