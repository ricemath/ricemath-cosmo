package cosmo

// bracket is an interval lo..hi of redshift with the residuals f-target at its ends.
type bracket[T Float] struct{ lo, hi, fl, fh T }

// nearer returns the end of the bracket whose residual is smaller in size.
func (b *bracket[T]) nearer() T {
	if abs(b.fl) <= abs(b.fh) {
		return b.lo
	}
	return b.hi
}

// growBracket finds lo..hi with f(lo) < target <= f(hi). Each step makes 1+hi four times
// larger, up to the search limit 1e12; above the limit it returns NoValueError.
func growBracket[T Float](f func(T) (T, error), target, f0 T) (bracket[T], error) {
	limit := T(1e12)
	b := bracket[T]{lo: 0, hi: 1, fl: f0 - target}
	v, err := f(b.hi)
	if err != nil {
		return b, err
	}
	b.fh = v - target
	for b.fh < 0 {
		if b.hi == limit {
			return b, &NoValueError{Reason: "target is above the value at the search limit"}
		}
		b.lo, b.fl = b.hi, b.fh
		b.hi = fmin(4*b.hi+3, limit)
		if v, err = f(b.hi); err != nil {
			return b, err
		}
		b.fh = v - target
	}
	return b, nil
}

// solveRising returns the redshift z >= 0 with f(z) = target for a function that rises with z.
// Rule: (1) f(0) decides a target at or below the value at zero; (2) the bracket grows from
// 1 by the factor 4 up to 1e12; (3) bisection in x = ln(1+z), with the Illinois secant step
// when it is inside the bracket, stops at an exact hit, at a width of 2 eps hi, or when the
// new point is outside the bracket, and gives up after 200 steps; (4) an error of f passes.
func solveRising[T Float](f func(T) (T, error), target T) (T, error) {
	f0, err := f(0)
	if err != nil {
		return 0, err
	}
	if target < f0 {
		return 0, &NoValueError{Reason: "target is below the value at zero"}
	}
	if target == f0 {
		return 0, nil
	}
	b, err := growBracket(f, target, f0)
	if err != nil {
		return 0, err
	}
	wl, wh := b.fl, b.fh
	side := 0
	for step := 0; step < 200; step++ {
		if b.fh == 0 {
			return b.hi, nil
		}
		if b.hi-b.lo <= 2*epsilon[T]()*b.hi {
			return b.nearer(), nil
		}
		// The offsets are relative to lo, which keeps precision when the bracket is narrow.
		width := ln1p((b.hi - b.lo) / (1 + b.lo))
		dx := width / 2
		if secant := width * (-wl / (wh - wl)); step%4 != 3 && secant > 0 && secant < width {
			dx = secant
		}
		z := b.lo + (1+b.lo)*expm1(dx)
		if z <= b.lo || z >= b.hi {
			return b.nearer(), nil
		}
		residual, err := f(z)
		if err != nil {
			return 0, err
		}
		residual -= target
		if residual == 0 {
			return z, nil
		}
		if residual < 0 {
			b.lo, b.fl, wl = z, residual, residual
			if side == -1 {
				wh /= 2
			} else {
				wh = b.fh
			}
			side = -1
		} else {
			b.hi, b.fh, wh = z, residual, residual
			if side == 1 {
				wl /= 2
			} else {
				wl = b.fl
			}
			side = 1
		}
	}
	return 0, &NoConvergenceError{Reason: "the inverse solver reached 200 refinement steps"}
}

// RedshiftAtComovingDistance returns z with D_C(z) = value, value in Mpc. InvalidInputError
// names value when it is negative or not finite. NoValueError means no z up to 1e12 has the
// value. NoConvergenceError means refinement failed. Errors of ComovingDistance pass.
func RedshiftAtComovingDistance[T Float](c *Cosmology[T], value T) (T, error) {
	if err := checkNonNegative("value", value); err != nil {
		return 0, err
	}
	return solveRising(func(z T) (T, error) { return ComovingDistance(c, z) }, value)
}

// RedshiftAtLuminosityDistance returns z with D_L(z) = value, value in Mpc. The errors are
// those of RedshiftAtComovingDistance. The luminosity distance must rise up to the answer.
func RedshiftAtLuminosityDistance[T Float](c *Cosmology[T], value T) (T, error) {
	if err := checkNonNegative("value", value); err != nil {
		return 0, err
	}
	return solveRising(func(z T) (T, error) { return LuminosityDistance(c, z) }, value)
}

// RedshiftAtDistanceModulus returns z with 5 log10(D_L/Mpc) + 25 = value. InvalidInputError
// names value when it is not finite. NoValueError means the distance 10^((value-25)/5) is
// not finite, or no z up to 1e12 has it.
func RedshiftAtDistanceModulus[T Float](c *Cosmology[T], value T) (T, error) {
	if err := checkFinite("value", value); err != nil {
		return 0, err
	}
	d := powf(10, (value-25)/5)
	if !isFinite(d) {
		return 0, &NoValueError{Reason: "the distance from the modulus is not finite"}
	}
	return RedshiftAtLuminosityDistance(c, d)
}

// RedshiftAtLookbackTime returns z with t_L(z) = value, value in Gyr. InvalidInputError
// names value when it is negative or not finite. NoValueError means no z has the time.
func RedshiftAtLookbackTime[T Float](c *Cosmology[T], value T) (T, error) {
	if err := checkNonNegative("value", value); err != nil {
		return 0, err
	}
	return solveRising(func(z T) (T, error) { return LookbackTime(c, z) }, value)
}

// RedshiftAtAge returns z with t(z) = value, value in Gyr. The age falls with z, so the
// solver inverts -t(z) = -value. InvalidInputError names value when it is not finite and
// above 0. NoValueError means no z has the age, for example an age above the age today.
func RedshiftAtAge[T Float](c *Cosmology[T], value T) (T, error) {
	if err := checkPositive("value", value); err != nil {
		return 0, err
	}
	return solveRising(func(z T) (T, error) {
		t, err := Age(c, z)
		return -t, err
	}, -value)
}
