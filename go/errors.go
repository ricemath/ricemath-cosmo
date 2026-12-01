package cosmo

import "errors"

// The sentinels of the three kinds of error, for errors.Is. They are the variants of the
// Rust type Error.
var (
	// ErrInvalidInput matches every InvalidInputError.
	ErrInvalidInput = errors.New("invalid input")
	// ErrNoValue matches every NoValueError.
	ErrNoValue = errors.New("no value")
	// ErrNoConvergence matches every NoConvergenceError.
	ErrNoConvergence = errors.New("no convergence")
)

// InvalidInputError says that an input is NaN, infinite or outside its domain.
type InvalidInputError struct {
	Name   string // the name of the input
	Reason string // what is wrong
}

// Error returns the same text as the Rust Display.
func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// NoValueError says that the inputs are valid but the quantity has no finite value there.
type NoValueError struct {
	Reason string // why
}

// Error returns the same text as the Rust Display.
func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (e *NoValueError) Is(target error) bool { return target == ErrNoValue }

// NoConvergenceError says that an iteration did not meet its stop rule within its limit.
type NoConvergenceError struct {
	Reason string // which iteration
}

// Error returns the same text as the Rust Display.
func (e *NoConvergenceError) Error() string { return "no convergence: " + e.Reason }

// Is reports whether target is ErrNoConvergence.
func (e *NoConvergenceError) Is(target error) bool { return target == ErrNoConvergence }
