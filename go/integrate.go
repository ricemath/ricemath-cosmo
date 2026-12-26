package cosmo

// The integration rule of the package, as src/integrate.rs: an 8-point Gauss-Legendre rule
// on sub-intervals, with bisection where the rule is not exact enough. The stack is a
// fixed array: no allocation per call.

// The values of the nodes and weights come from src/generated/gauss.rs (GL8_X, GL8_W).
// Do not edit them: TestGaussNodesMatchTheGeneratedTable compares them with that file.
var (
	gl8X = [4]float64{0.1834346424956498, 0.525532409916329, 0.7966664774136267, 0.9602898564975363}
	gl8W = [4]float64{0.362683783378362, 0.31370664587788727, 0.22238103445337448, 0.10122853629037626}
)

// maxDepth: the stack holds maxDepth+1 waiting intervals. maxIntervals: the most one call examines.
const maxDepth, maxIntervals = 30, 2000

// tolerance is 2^-39 for float64 and 2^-17 for float32.
func tolerance[T Float]() T {
	if is32[T]() {
		return T(0x1p-17)
	}
	return T(0x1p-39)
}

// gl8 is the 8-point Gauss-Legendre rule on [a, b]. Each product is converted to T, so
// no product fuses into a sum.
func gl8[T Float](f func(T) T, a, b T) T {
	center := T(0.5) * (a + b)
	half := T(0.5) * (b - a)
	var sum T
	for i := range gl8X {
		d := T(half * T(gl8X[i]))
		lower := f(center - d)
		upper := f(center + d)
		pair := lower + upper
		sum += T(T(gl8W[i]) * pair)
	}
	return T(sum * half)
}

type interval[T Float] struct{ a, b, whole T }

// integrate returns the integral of f over [lo, hi] (lo <= hi, both finite). lo == hi gives
// 0 with no call of f. NoValueError: a value of f is not finite. NoConvergenceError: a limit
// of the rule was reached.
func integrate[T Float](f func(T) T, lo, hi T) (T, error) {
	if lo == hi {
		return 0, nil
	}
	tol := tolerance[T]()
	eps := epsilon[T]()
	width := hi - lo
	var stack [maxDepth + 1]interval[T]
	stack[0] = interval[T]{lo, hi, gl8(f, lo, hi)}
	n, intervals := 1, 0
	var first, total T
	for n > 0 {
		n--
		cur := stack[n]
		a, b := cur.a, cur.b
		m := T(0.5) * (a + b)
		left, right := gl8(f, a, m), gl8(f, m, b)
		halves := left + right
		if !isFinite(halves) || !isFinite(cur.whole) {
			return 0, &NoValueError{Reason: "the integrand is not finite inside the interval"}
		}
		if intervals == 0 {
			first = abs(halves)
		}
		intervals++
		diff := abs(halves - cur.whole)
		relative := T(tol * abs(halves))
		share := T((b - a) / width)
		epsFirst := T(eps * first)
		absolute := T(epsFirst * share)
		if diff <= relative || diff <= absolute {
			total += halves
			continue
		}
		if n+2 > len(stack) || intervals >= maxIntervals || m <= a || m >= b {
			return 0, &NoConvergenceError{Reason: "the integration rule reached its bisection or interval limit"}
		}
		stack[n] = interval[T]{m, b, right}
		stack[n+1] = interval[T]{a, m, left}
		n += 2
	}
	return total, nil
}

func abs[T Float](x T) T {
	if x < 0 {
		return -x
	}
	return x
}

// integratePowerTail integrates f over [0, hi] where f(s) behaves like s^beta at 0 with
// -1 < beta < 0 (convergent but singular). The change of variable s = u^k, k = 1/(beta+1),
// makes the integrand finite at 0; below s_c the integrand is the power law continued
// from s_c (a constant after the change), as in src/integrate.rs.
func integratePowerTail[T Float](f func(T) T, hi, beta T) (T, error) {
	k := 1 / (beta + 1)
	sc := T(1e-15)
	if isFloat32[T]() {
		sc = T(1e-4)
	}
	return integrate(func(u T) T {
		s := powf(u, k)
		if s < sc {
			return T(f(sc) * k / powf(sc, beta))
		}
		return T(f(s) * k * powf(u, k-1))
	}, 0, powf(hi, beta+1))
}
