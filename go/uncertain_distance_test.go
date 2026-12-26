package cosmo

import (
	"errors"
	"math"
	"strings"
	"testing"

	"ricemath.com/cosmo/internal/repotest"
)

func distanceFns() map[string]densityFn {
	return map[string]densityFn{
		"e_function":              {EFunction[float64], EFunctionU[float64], EFunctionPropagate[float64]},
		"inv_e_function":          {InvEFunction[float64], InvEFunctionU[float64], InvEFunctionPropagate[float64]},
		"hubble_parameter":        {HubbleParameter[float64], HubbleParameterU[float64], HubbleParameterPropagate[float64]},
		"comoving_distance":       {ComovingDistance[float64], ComovingDistanceU[float64], ComovingDistancePropagate[float64]},
		"transverse_comoving":     {TransverseComovingDistance[float64], TransverseComovingDistanceU[float64], TransverseComovingDistancePropagate[float64]},
		"luminosity_distance":     {LuminosityDistance[float64], LuminosityDistanceU[float64], LuminosityDistancePropagate[float64]},
		"angular_diameter_dist":   {AngularDiameterDistance[float64], AngularDiameterDistanceU[float64], AngularDiameterDistancePropagate[float64]},
		"distance_modulus":        {DistanceModulus[float64], DistanceModulusU[float64], DistanceModulusPropagate[float64]},
		"proper_kpc_per_arcmin":   {ProperKpcPerArcmin[float64], ProperKpcPerArcminU[float64], ProperKpcPerArcminPropagate[float64]},
		"comoving_kpc_per_arcmin": {ComovingKpcPerArcmin[float64], ComovingKpcPerArcminU[float64], ComovingKpcPerArcminPropagate[float64]},
	}
}

// referenceNames maps the function names of the reference file to the keys of distanceFns.
var referenceNames = map[string]string{
	"angular_diameter_distance": "angular_diameter_dist",
}

// The mpmath rows of tests/data/uncertain_reference.tsv for the expansion and distance group.
func TestDistanceGroupReplaysReference(t *testing.T) {
	text := repotest.File(t, "tests/data/uncertain_reference.tsv")
	fns, seen := distanceFns(), 0
	for _, row := range strings.Split(string(text), "\n") {
		cells := strings.Split(row, "\t")
		if strings.HasPrefix(row, "#") || len(cells) < 4 {
			continue
		}
		name := cells[2]
		if n, ok := referenceNames[name]; ok {
			name = n
		}
		f, ok := fns[name]
		if !ok {
			continue
		}
		seen++
		replayDensityRow(t, cells, f)
	}
	if seen < 21 {
		t.Fatalf("replayed %d rows", seen)
	}
}

// okOrPanic returns v and panics when err is set: the test inputs here are valid by construction.
func okOrPanic[V any](v V, err error) V {
	if err != nil {
		panic(err)
	}
	return v
}

func curvedModel(t *testing.T) Cosmology[float64] {
	t.Helper()
	c, err := NewCosmology(67.5, 0.31, 0.5, W0Wa(-0.9, 0.2), NewRadiation(2.725, 3.046))
	if err != nil {
		t.Fatal(err)
	}
	return c
}

// centralGradient differentiates a function of the coordinates (the model's eight and the
// redshifts) by central differences of the plain call.
func centralGradient(t *testing.T, tpl *Cosmology[float64], values []float64, f func(c *Cosmology[float64], v []float64) (float64, error)) []float64 {
	t.Helper()
	g := make([]float64, len(values))
	for i := range values {
		h := 1e-5 * math.Max(math.Abs(values[i]), 1e-2)
		at := func(d float64) float64 {
			v := append([]float64(nil), values...)
			v[i] += d
			c, err := modelFrom(tpl, v)
			if err != nil {
				t.Fatal(err)
			}
			y, err := f(&c, v)
			if err != nil {
				t.Fatal(err)
			}
			return y
		}
		g[i] = (at(h) - at(-h)) / (2 * h)
	}
	return g
}

func checkGradient(t *testing.T, name string, got, want []float64) {
	t.Helper()
	for i := range got {
		if math.Abs(got[i]-want[i]) > 1e-5*math.Abs(want[i])+1e-6 {
			t.Errorf("%s[%d]: gradient %g, central difference %g", name, i, got[i], want[i])
		}
	}
}

// The transverse distance has no reference row: its gradient agrees with a central difference.
func TestTransverseGradientMatchesCentralDifference(t *testing.T) {
	for _, flat := range []bool{false, true} {
		c := curvedModel(t)
		if flat {
			c = okOrPanic(Flat(67.5, 0.31, W0Wa(-0.9, 0.2), NewRadiation(2.725, 3.046)))
		}
		v := []float64{67.5, 0.31, 0.5, 2.725, 3.046, -0.9, 0.2, 0.7}
		p, err := TransverseComovingDistancePropagate(&c, v, make([]float64, 8), nil)
		if err != nil {
			t.Fatal(err)
		}
		want := centralGradient(t, &c, v, func(m *Cosmology[float64], x []float64) (float64, error) {
			return TransverseComovingDistance(m, x[7])
		})
		if flat {
			want[2] = 0 // ode0 is derived in a flat model
		}
		checkGradient(t, "transverse", p.Gradient, want)
	}
}

// The two functions of two redshifts: gradients agree with central differences of the plain call.
func TestBetweenGradientsMatchCentralDifference(t *testing.T) {
	c := curvedModel(t)
	v := []float64{67.5, 0.31, 0.5, 2.725, 3.046, -0.9, 0.2, 0.4, 1.3}
	for name, prop := range map[string]func(*Cosmology[float64], []float64, []float64, [][]float64) (Propagated[float64], error){
		"comoving": ComovingDistanceBetweenPropagate[float64], "angular": AngularDiameterDistanceBetweenPropagate[float64],
	} {
		plain := ComovingDistanceBetween[float64]
		if name == "angular" {
			plain = AngularDiameterDistanceBetween[float64]
		}
		p, err := prop(&c, v, make([]float64, 9), nil)
		if err != nil {
			t.Fatal(err)
		}
		if len(p.Gradient) != 9 {
			t.Fatalf("%s: %d derivatives", name, len(p.Gradient))
		}
		want := centralGradient(t, &c, v, func(m *Cosmology[float64], x []float64) (float64, error) {
			return plain(m, x[7], x[8])
		})
		checkGradient(t, name, p.Gradient, want)
		wantValue := okOrPanic(plain(&c, v[7], v[8]))
		if math.Float64bits(p.Output.Value) != math.Float64bits(wantValue) {
			t.Errorf("%s: value bits differ", name)
		}
	}
}

// Exact inputs give a zero deviation, and the U form of exact inputs has the plain bits.
func TestDistanceGroupExactInputs(t *testing.T) {
	c := curvedModel(t)
	m := ExactCosmology(c)
	z := Measured[float64]{Value: 0.9}
	for name, f := range distanceFns() {
		u, err := f.u(m, z)
		want := okOrPanic(f.plain(&c, 0.9))
		if err != nil || u.StdDev != 0 || u.Value != want || u.Warning != nil {
			t.Errorf("%s: exact U: %v %v", name, u, err)
		}
	}
	for name, f := range map[string]func(*MeasuredCosmology[float64], Measured[float64], Measured[float64]) (Uncertain[float64], error){
		"comoving": ComovingDistanceBetweenU[float64], "angular": AngularDiameterDistanceBetweenU[float64],
	} {
		u, err := f(m, Measured[float64]{Value: 0.2}, Measured[float64]{Value: 0.9})
		if err != nil || u.StdDev != 0 || u.Value <= 0 {
			t.Errorf("%s: exact between U: %v %v", name, u, err)
		}
	}
}

// Linked inputs: the deviation follows the correlation matrix, and a matrix of ones in the
// block of h0 and om0 changes it against the independent call.
func TestDistanceGroupLinkedInputs(t *testing.T) {
	c := curvedModel(t)
	v := []float64{67.5, 0.31, 0.5, 2.725, 3.046, -0.9, 0.2, 0.7}
	s := []float64{0.7, 0.02, 0, 0, 0, 0, 0, 0.01}
	corr := make([][]float64, 8)
	for i := range corr {
		corr[i] = make([]float64, 8)
		corr[i][i] = 1
	}
	corr[0][1], corr[1][0] = -0.6, -0.6
	linked, err := LuminosityDistancePropagate(&c, v, s, corr)
	if err != nil {
		t.Fatal(err)
	}
	indep, err := LuminosityDistancePropagate(&c, v, s, nil)
	if err != nil {
		t.Fatal(err)
	}
	g := linked.Gradient
	a0, a1, a7 := g[0]*s[0], g[1]*s[1], g[7]*s[7]
	want := math.Sqrt(a0*a0 + a1*a1 + a7*a7 + 2*(-0.6)*a0*a1)
	if math.Abs(linked.Output.StdDev-want) > 1e-9*want {
		t.Errorf("linked deviation %g, want %g", linked.Output.StdDev, want)
	}
	if linked.Output.StdDev == indep.Output.StdDev {
		t.Error("the correlation did not change the deviation")
	}
	v9 := append(append([]float64(nil), v[:7]...), 0.3, 1.1)
	s9 := []float64{0.7, 0.02, 0, 0, 0, 0, 0, 0.01, 0.01}
	c9 := make([][]float64, 9)
	for i := range c9 {
		c9[i] = make([]float64, 9)
		c9[i][i] = 1
	}
	c9[7][8], c9[8][7] = 0.8, 0.8
	a, err := ComovingDistanceBetweenPropagate(&c, v9, s9, c9)
	if err != nil {
		t.Fatal(err)
	}
	b := okOrPanic(ComovingDistanceBetweenPropagate(&c, v9, s9, nil))
	if a.Output.StdDev == b.Output.StdDev {
		t.Error("between: the correlation did not change the deviation")
	}
}

// Seams and input limits: errors of the plain call, bad deviations, near-limit warnings.
func TestDistanceGroupLimitsAndSeams(t *testing.T) {
	flat := okOrPanic(Flat(70.0, 0.3, Lambda[float64](), NoRadiation[float64]()))
	v := []float64{70, 0.3, 0.7, 0, 0, -1, 0, 1}
	var bad *BadStdDevError
	s := make([]float64, 8)
	s[7] = math.NaN()
	if _, err := HubbleParameterPropagate(&flat, v, s, nil); !errors.As(err, &bad) || bad.Input != "z" {
		t.Errorf("bad std_dev: %v", err)
	}
	v[7] = -1
	var in *InvalidInputError
	if _, err := ComovingDistancePropagate(&flat, v, make([]float64, 8), nil); !errors.As(err, &in) || in.Name != "z" {
		t.Errorf("nominal z: %v", err)
	}
	// z near zero
	u, err := ComovingDistanceU(ExactCosmology(flat), Measured[float64]{Value: 1, StdDev: 0.7})
	if err != nil || u.Warning == nil || u.Warning.Input != "z" {
		t.Errorf("near limit z: %v %v", u, err)
	}
	// a curvature within two deviations of zero
	m, err := NewMeasuredCosmology(Measured[float64]{Value: 70}, Measured[float64]{Value: 0.3, StdDev: 0.01},
		Measured[float64]{Value: 0.7}, MeasuredDarkEnergy[float64]{Kind: DarkEnergyLambda}, MeasuredRadiation[float64]{})
	if err != nil {
		t.Fatal(err)
	}
	u, err = LuminosityDistanceU(m, Measured[float64]{Value: 1})
	if err != nil || u.Warning == nil || u.Warning.Input != "ok0" {
		t.Errorf("near limit ok0: %v %v", u, err)
	}
}

// The between functions: order of the checks, empty interval, warnings.
func TestDistanceGroupBetweenSeams(t *testing.T) {
	flat := okOrPanic(Flat(70.0, 0.3, Lambda[float64](), NoRadiation[float64]()))
	var in *InvalidInputError
	var err error

	z := Measured[float64]{Value: 1}
	if _, err = ComovingDistanceBetweenU(ExactCosmology(flat), Measured[float64]{Value: 1}, Measured[float64]{Value: 0.5}); !errors.As(err, &in) || in.Name != "z2" {
		t.Errorf("z2 < z1: %v", err)
	}
	if _, err = AngularDiameterDistanceBetweenU(ExactCosmology(flat), Measured[float64]{Value: -1}, z); !errors.As(err, &in) || in.Name != "z1" {
		t.Errorf("negative z1: %v", err)
	}
	e, err := ComovingDistanceBetweenU(ExactCosmology(flat), z, z)
	if err != nil || e.Value != 0 || e.StdDev != 0 {
		t.Errorf("empty interval: %v %v", e, err)
	}
	u, err := ComovingDistanceBetweenU(ExactCosmology(flat), Measured[float64]{Value: 1, StdDev: 0.7}, Measured[float64]{Value: 2})
	if err != nil || u.Warning == nil || u.Warning.Input != "z1" {
		t.Errorf("between near limit z1: %v %v", u, err)
	}
	if _, err = ComovingDistanceBetweenPropagate(&flat, make([]float64, 8), make([]float64, 9), nil); err == nil {
		t.Error("eight coordinates must fail")
	}
}
