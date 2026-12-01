package cosmo

import (
	"errors"
	"math"
	"os"
	"regexp"
	"strconv"
	"strings"
	"testing"
)

func closeTo[T Float](y T, want, k float64) bool {
	return math.Abs(float64(y)-want) <= k*float64(epsilon[T]())*math.Abs(want)
}

// rustArray parses the float literals of `const name: [f64; 4] = [ ... ];`.
func rustArray(t *testing.T, text, name string) [4]float64 {
	t.Helper()
	m := regexp.MustCompile(name + `: \[f64; 4\] = \[([^\]]*)\]`).FindStringSubmatch(text)
	if m == nil {
		t.Fatalf("array %s not found", name)
	}
	var out [4]float64
	parts := strings.FieldsFunc(m[1], func(r rune) bool { return r == ',' || r == '\n' || r == ' ' })
	if len(parts) != 4 {
		t.Fatalf("array %s has %d values", name, len(parts))
	}
	for i, p := range parts {
		v, err := strconv.ParseFloat(strings.ReplaceAll(p, "_", ""), 64)
		if err != nil {
			t.Fatal(err)
		}
		out[i] = v
	}
	return out
}

func TestGaussNodesMatchTheGeneratedTable(t *testing.T) {
	data, err := os.ReadFile("../src/generated/gauss.rs")
	if err != nil {
		t.Fatal(err)
	}
	for name, got := range map[string][4]float64{"GL8_X": gl8X, "GL8_W": gl8W} {
		want := rustArray(t, string(data), name)
		for i := range want {
			if math.Float64bits(got[i]) != math.Float64bits(want[i]) {
				t.Errorf("%s[%d]: got %v, want %v", name, i, got[i], want[i])
			}
		}
	}
}

func TestTolerancesArePowersOfTwo(t *testing.T) {
	if tolerance[float64]() != math.Pow(2, -39) || tolerance[float32]() != float32(math.Pow(2, -17)) {
		t.Error("wrong tolerance")
	}
}

func TestPolynomialsOfDegree15AreExactInOneStep(t *testing.T) {
	y, err := integrate(func(x float64) float64 { return 16 * math.Pow(x, 15) }, 0, 1)
	if err != nil || !closeTo(y, 1, 8) {
		t.Errorf("x^15: %v, %v", y, err)
	}
	z, err := integrate(func(x float32) float32 { return x * x * x }, -1, 2)
	if err != nil || !closeTo(z, 3.75, 8) {
		t.Errorf("x^3: %v, %v", z, err)
	}
	calls := 0
	_, _ = integrate(func(x float64) float64 { calls++; return 16 * math.Pow(x, 15) }, 0, 1)
	if calls != 24 { // whole (8) plus two halves (16): one interval
		t.Errorf("calls = %d, want 24", calls)
	}
}

func TestSmoothIntegrandsReachAFewEpsilon(t *testing.T) {
	check := func(name string, y float64, err error, want float64) {
		t.Helper()
		if err != nil || !closeTo(y, want, 8) {
			t.Errorf("%s: %v, %v", name, y, err)
		}
	}
	y, err := integrate(math.Exp, 0, 10)
	check("exp", y, err, math.Expm1(10))
	y32, err := integrate(func(x float32) float32 { return float32(math.Exp(float64(x))) }, 0, 10)
	if err != nil || !closeTo(y32, math.Expm1(10), 8) {
		t.Errorf("exp f32: %v, %v", y32, err)
	}
	y, err = integrate(func(x float64) float64 { return 1 / (1 + x*x) }, 0, 50)
	check("atan", y, err, math.Atan(50))
	y32, err = integrate(func(x float32) float32 { return 1 / (1 + x*x) }, 0, 50)
	if err != nil || !closeTo(y32, math.Atan(50), 8) {
		t.Errorf("atan f32: %v, %v", y32, err)
	}
	y, err = integrate(func(x float64) float64 { return math.Exp(-x) }, 0, 30)
	check("exp(-x)", y, err, -math.Expm1(-30))
}

func TestASmallIntervalKeepsItsRelativeAccuracy(t *testing.T) {
	y, err := integrate(func(x float64) float64 { return 1 / (1 + x) }, 0, 1e-9)
	if err != nil || !closeTo(y, math.Log1p(1e-9), 4) {
		t.Errorf("f64: %v, %v", y, err)
	}
	z, err := integrate(func(x float32) float32 { return 1 / (1 + x) }, 0, 1e-6)
	if err != nil || !closeTo(z, math.Log1p(float64(float32(1e-6))), 4) {
		t.Errorf("f32: %v, %v", z, err)
	}
}

func TestAnEndPointWithAFractionalPowerConverges(t *testing.T) {
	y, err := integrate(func(x float64) float64 { return x * x * math.Sqrt(x) }, 0, 1)
	if err != nil || math.Abs(y-2.0/7.0) >= 1e-13 {
		t.Errorf("%v, %v", y, err)
	}
}

func TestEmptyIntervalAndErrors(t *testing.T) {
	if y, err := integrate(func(float64) float64 { return math.NaN() }, 2, 2); y != 0 || err != nil {
		t.Errorf("empty interval: %v, %v", y, err)
	}
	_, err := integrate(func(x float64) float64 {
		if x > 0.5 {
			return math.NaN()
		}
		return 1
	}, 0, 1)
	var nv *NoValueError
	if !errors.As(err, &nv) {
		t.Errorf("NaN: %v", err)
	}
	_, err = integrate(func(x float64) float64 { return 1 / x }, 0, 1)
	var nc *NoConvergenceError
	if !errors.As(err, &nc) && !errors.As(err, &nv) {
		t.Errorf("1/x: %v", err)
	}
	_, err = integrate(func(x float64) float64 { return 1 / (x * x) }, 0, 1)
	if !errors.As(err, &nc) {
		t.Errorf("1/x^2: %v", err)
	}
	calls := 0
	v, err := integrate(func(x float64) float64 {
		calls++
		if x < 1.0/3.0 {
			return 0
		}
		return 1
	}, 0, 1)
	if calls > 16*maxIntervals+8 {
		t.Errorf("calls = %d", calls)
	}
	if err == nil && math.Abs(v-2.0/3.0) >= 1e-12 {
		t.Errorf("step: %v", v)
	}
}
