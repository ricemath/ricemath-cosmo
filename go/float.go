package cosmo

import "math"

// sqrt gives the libm bits (correctly rounded, also for float32). The other
// wrappers use different algorithms from libm, computing float32 in float64;
// results agree with Rust within fixture tolerances, not bit for bit.
func is32[T Float]() bool { return T(1)+T(0x1p-24) == T(1) }

func epsilon[T Float]() T {
	if is32[T]() {
		return 0x1p-23
	}
	return 0x1p-52
}
func fromF64[T Float](v float64) T { return T(v) }
func fmin[T Float](x, y T) T {
	if x < y {
		return x
	}
	return y
}

func fmax[T Float](x, y T) T {
	if x > y {
		return x
	}
	return y
}
func isFinite[T Float](x T) bool { return !math.IsNaN(float64(x)) && !math.IsInf(float64(x), 0) }
func sqrt[T Float](x T) T        { return T(math.Sqrt(float64(x))) }
func cbrt[T Float](x T) T        { return T(math.Cbrt(float64(x))) }
func exp[T Float](x T) T         { return T(math.Exp(float64(x))) }
func expm1[T Float](x T) T       { return T(math.Expm1(float64(x))) }
func ln[T Float](x T) T          { return T(math.Log(float64(x))) }
func ln1p[T Float](x T) T        { return T(math.Log1p(float64(x))) }
func log10[T Float](x T) T       { return T(math.Log10(float64(x))) }
func powf[T Float](x, y T) T     { return T(math.Pow(float64(x), float64(y))) }
func sin[T Float](x T) T         { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T         { return T(math.Cos(float64(x))) }
func sinh[T Float](x T) T        { return T(math.Sinh(float64(x))) }
func cosh[T Float](x T) T        { return T(math.Cosh(float64(x))) }
func asin[T Float](x T) T        { return T(math.Asin(float64(x))) }
func asinh[T Float](x T) T       { return T(math.Asinh(float64(x))) }
func checkFinite[T Float](name string, v T) error {
	if !isFinite(v) {
		return &InvalidInputError{Name: name, Reason: "must be finite"}
	}
	return nil
}

func checkPositive[T Float](name string, v T) error {
	if !isFinite(v) || v <= 0 {
		return &InvalidInputError{Name: name, Reason: "must be finite and greater than 0"}
	}
	return nil
}

func checkNonNegative[T Float](name string, v T) error {
	if !isFinite(v) || v < 0 {
		return &InvalidInputError{Name: name, Reason: "must be finite and at least 0"}
	}
	return nil
}
