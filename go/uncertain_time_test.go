package cosmo

import (
	"errors"
	"math"
	"strings"
	"testing"

	"ricemath.com/cosmo/internal/repotest"
)

func timeFns() map[string]densityFn {
	return map[string]densityFn{
		"lookback_time":                   {LookbackTime[float64], LookbackTimeU[float64], LookbackTimePropagate[float64]},
		"age":                             {Age[float64], AgeU[float64], AgePropagate[float64]},
		"comoving_volume":                 {ComovingVolume[float64], ComovingVolumeU[float64], ComovingVolumePropagate[float64]},
		"differential_comoving_volume":    {DifferentialComovingVolume[float64], DifferentialComovingVolumeU[float64], DifferentialComovingVolumePropagate[float64]},
		"redshift_at_comoving_distance":   {RedshiftAtComovingDistance[float64], RedshiftAtComovingDistanceU[float64], RedshiftAtComovingDistancePropagate[float64]},
		"redshift_at_luminosity_distance": {RedshiftAtLuminosityDistance[float64], RedshiftAtLuminosityDistanceU[float64], RedshiftAtLuminosityDistancePropagate[float64]},
		"redshift_at_distance_modulus":    {RedshiftAtDistanceModulus[float64], RedshiftAtDistanceModulusU[float64], RedshiftAtDistanceModulusPropagate[float64]},
		"redshift_at_lookback_time":       {RedshiftAtLookbackTime[float64], RedshiftAtLookbackTimeU[float64], RedshiftAtLookbackTimePropagate[float64]},
		"redshift_at_age":                 {RedshiftAtAge[float64], RedshiftAtAgeU[float64], RedshiftAtAgePropagate[float64]},
	}
}

// Test file: go/uncertain_time_test.go. The mpmath rows of tests/data/uncertain_reference.tsv
// for the time and inverse functions, with the tolerance of the Rust test.
func TestTimeGroupReplaysReference(t *testing.T) {
	text := repotest.File(t, "tests/data/uncertain_reference.tsv")
	fns, seen := timeFns(), 0
	for _, row := range strings.Split(string(text), "\n") {
		cells := strings.Split(row, "\t")
		if strings.HasPrefix(row, "#") || len(cells) < 4 {
			continue
		}
		if f, ok := fns[cells[2]]; ok {
			seen++
			replayDensityRow(t, cells, f)
		}
	}
	if seen < 21 {
		t.Fatalf("replayed %d rows", seen)
	}
}

// The volumes and the inverses have gradients that agree with a central difference of the plain call.
func TestTimeGroupGradientsMatchCentralDifference(t *testing.T) {
	inputs := map[string]float64{
		"lookback_time": 0.7, "age": 0.7, "comoving_volume": 0.7, "differential_comoving_volume": 0.7,
		"redshift_at_comoving_distance": 2500, "redshift_at_luminosity_distance": 4000,
		"redshift_at_distance_modulus": 43, "redshift_at_lookback_time": 5, "redshift_at_age": 6,
	}
	for _, flat := range []bool{false, true} {
		c := curvedModel(t)
		if flat {
			var err error
			c, err = Flat(67.5, 0.31, W0Wa(-0.9, 0.2), NewRadiation(2.725, 3.046))
			if err != nil {
				t.Fatal(err)
			}
		}
		for name, f := range timeFns() {
			v := []float64{67.5, 0.31, 0.5, 2.725, 3.046, -0.9, 0.2, inputs[name]}
			p, err := f.prop(&c, v, make([]float64, 8), nil)
			if err != nil {
				t.Fatalf("%s: %v", name, err)
			}
			want := centralGradient(t, &c, v, func(m *Cosmology[float64], x []float64) (float64, error) {
				return f.plain(m, x[7])
			})
			if flat {
				want[2] = 0 // ode0 is derived in a flat model
			}
			checkGradient(t, name, p.Gradient, want)
			if w, werr := f.plain(&c, v[7]); werr != nil || math.Float64bits(w) != math.Float64bits(p.Output.Value) {
				t.Errorf("%s: value bits differ", name)
			}
		}
	}
}

// The volume between two redshifts: gradient against a central difference, value bits, 9 derivatives.
func TestVolumeBetweenGradientMatchesCentralDifference(t *testing.T) {
	for _, flat := range []bool{false, true} {
		c := curvedModel(t)
		if flat {
			var err error
			c, err = Flat(67.5, 0.31, W0Wa(-0.9, 0.2), NewRadiation(2.725, 3.046))
			if err != nil {
				t.Fatal(err)
			}
		}
		v := []float64{67.5, 0.31, 0.5, 2.725, 3.046, -0.9, 0.2, 0.4, 1.3}
		p, err := ComovingVolumeBetweenPropagate(&c, v, make([]float64, 9), nil)
		if err != nil {
			t.Fatal(err)
		}
		if len(p.Gradient) != 9 {
			t.Fatalf("%d derivatives", len(p.Gradient))
		}
		want := centralGradient(t, &c, v, func(m *Cosmology[float64], x []float64) (float64, error) {
			return ComovingVolumeBetween(m, x[7], x[8])
		})
		if flat {
			want[2] = 0
		}
		checkGradient(t, "volume_between", p.Gradient, want)
		w, err := ComovingVolumeBetween(&c, v[7], v[8])
		if err != nil {
			t.Fatal(err)
		}
		if math.Float64bits(p.Output.Value) != math.Float64bits(w) {
			t.Error("value bits differ")
		}
	}
}

// Exact inputs give zero deviation and the plain bits through every U form.
func TestTimeGroupExactInputs(t *testing.T) {
	c := curvedModel(t)
	m := ExactCosmology(c)
	for name, f := range timeFns() {
		x := 0.9
		if strings.HasPrefix(name, "redshift_at_") {
			x = map[string]float64{
				"redshift_at_comoving_distance": 2500, "redshift_at_luminosity_distance": 4000,
				"redshift_at_distance_modulus": 43, "redshift_at_lookback_time": 5, "redshift_at_age": 6,
			}[name]
		}
		u, err := f.u(m, Measured[float64]{Value: x})
		want, perr := f.plain(&c, x)
		if perr != nil {
			t.Fatal(perr)
		}
		if err != nil || u.StdDev != 0 || u.Value != want || u.Warning != nil {
			t.Errorf("%s: exact U: %v %v", name, u, err)
		}
	}
	u, err := ComovingVolumeBetweenU(m, Measured[float64]{Value: 0.2}, Measured[float64]{Value: 0.9})
	want, perr := ComovingVolumeBetween(&c, 0.2, 0.9)
	if perr != nil {
		t.Fatal(perr)
	}
	if err != nil || u.StdDev != 0 || u.Value != want {
		t.Errorf("between exact U: %v %v", u, err)
	}
}

// Linked inputs: a correlation in the volume-between block changes the deviation as the formula says.
func TestTimeGroupLinkedInputs(t *testing.T) {
	c := curvedModel(t)
	v := []float64{67.5, 0.31, 0.5, 2.725, 3.046, -0.9, 0.2, 0.3, 1.1}
	s := []float64{0.7, 0.02, 0, 0, 0, 0, 0, 0.01, 0.01}
	r := make([][]float64, 9)
	for i := range r {
		r[i] = make([]float64, 9)
		r[i][i] = 1
	}
	r[7][8], r[8][7] = 0.8, 0.8
	r[0][1], r[1][0] = -0.6, -0.6
	linked, err := ComovingVolumeBetweenPropagate(&c, v, s, r)
	if err != nil {
		t.Fatal(err)
	}
	g := linked.Gradient
	a := []float64{g[0] * s[0], g[1] * s[1], g[7] * s[7], g[8] * s[8]}
	want := math.Sqrt(a[0]*a[0] + a[1]*a[1] + a[2]*a[2] + a[3]*a[3] + 2*(-0.6*a[0]*a[1]+0.8*a[2]*a[3]))
	if math.Abs(linked.Output.StdDev-want) > 1e-9*want {
		t.Errorf("linked deviation %g, want %g", linked.Output.StdDev, want)
	}
	indep, err := ComovingVolumeBetweenPropagate(&c, v, s, nil)
	if err != nil {
		t.Fatal(err)
	}
	if indep.Output.StdDev == linked.Output.StdDev {
		t.Error("the correlation did not change the deviation")
	}
	v8 := []float64{67.5, 0.31, 0.5, 2.725, 3.046, -0.9, 0.2, 0.7}
	s8 := []float64{0.7, 0.02, 0, 0, 0, 0, 0, 0.01}
	r8 := make([][]float64, 8)
	for i := range r8 {
		r8[i] = make([]float64, 8)
		r8[i][i] = 1
	}
	r8[0][1], r8[1][0] = -0.6, -0.6
	a8, err := LookbackTimePropagate(&c, v8, s8, r8)
	if err != nil {
		t.Fatal(err)
	}
	b8, err := LookbackTimePropagate(&c, v8, s8, nil)
	if err != nil {
		t.Fatal(err)
	}
	if a8.Output.StdDev == b8.Output.StdDev {
		t.Error("lookback: the correlation did not change the deviation")
	}
}

// Seams and input limits: errors of the plain call, bad deviations, near-limit warnings.
func TestTimeGroupLimitsAndSeams(t *testing.T) {
	flat, err := Flat(70.0, 0.3, Lambda[float64](), NoRadiation[float64]())
	if err != nil {
		t.Fatal(err)
	}
	var in *InvalidInputError
	var bad *BadStdDevError
	if _, err := LookbackTimeU(ExactCosmology(flat), Measured[float64]{Value: -1}); !errors.As(err, &in) || in.Name != "z" {
		t.Errorf("negative z: %v", err)
	}
	if _, err := ComovingVolumeU(ExactCosmology(flat), Measured[float64]{Value: 1, StdDev: math.NaN()}); !errors.As(err, &bad) || bad.Input != "z" {
		t.Errorf("bad std_dev: %v", err)
	}
	u, err := AgeU(ExactCosmology(flat), Measured[float64]{Value: 1, StdDev: 0.7})
	if err != nil || u.Warning == nil || u.Warning.Input != "z" {
		t.Errorf("near limit z: %v %v", u, err)
	}
	// an inverse age within two deviations of the age today
	now, err := Age(&flat, 0)
	if err != nil {
		t.Fatal(err)
	}
	u, err = RedshiftAtAgeU(ExactCosmology(flat), Measured[float64]{Value: now - 0.1, StdDev: 0.1})
	if err != nil || u.Warning == nil || u.Warning.Input != "value" {
		t.Errorf("near limit age: %v %v", u, err)
	}
	// a curvature within two deviations of zero
	m, err := NewMeasuredCosmology(Measured[float64]{Value: 70}, Measured[float64]{Value: 0.3, StdDev: 0.01},
		Measured[float64]{Value: 0.7}, MeasuredDarkEnergy[float64]{Kind: DarkEnergyLambda}, MeasuredRadiation[float64]{})
	if err != nil {
		t.Fatal(err)
	}
	u, err = ComovingVolumeU(m, Measured[float64]{Value: 1})
	if err != nil || u.Warning == nil || u.Warning.Input != "ok0" {
		t.Errorf("near limit ok0: %v %v", u, err)
	}
}

// The between form: order of the checks, empty interval, warnings, wrong length.
func TestTimeGroupBetweenSeams(t *testing.T) {
	flat, err := Flat(70.0, 0.3, Lambda[float64](), NoRadiation[float64]())
	if err != nil {
		t.Fatal(err)
	}
	var in *InvalidInputError
	z := Measured[float64]{Value: 1}
	if _, err = ComovingVolumeBetweenU(ExactCosmology(flat), z, Measured[float64]{Value: 0.5}); !errors.As(err, &in) || in.Name != "z2" {
		t.Errorf("z2 < z1: %v", err)
	}
	if _, err = ComovingVolumeBetweenU(ExactCosmology(flat), Measured[float64]{Value: -1}, z); !errors.As(err, &in) || in.Name != "z1" {
		t.Errorf("negative z1: %v", err)
	}
	e, err := ComovingVolumeBetweenU(ExactCosmology(flat), z, z)
	if err != nil || e.Value != 0 || e.StdDev != 0 {
		t.Errorf("empty interval: %v %v", e, err)
	}
	u, err := ComovingVolumeBetweenU(ExactCosmology(flat), Measured[float64]{Value: 1, StdDev: 0.7}, Measured[float64]{Value: 2})
	if err != nil || u.Warning == nil || u.Warning.Input != "z1" {
		t.Errorf("between near limit z1: %v %v", u, err)
	}
	if _, err = ComovingVolumeBetweenPropagate(&flat, make([]float64, 8), make([]float64, 9), nil); err == nil {
		t.Error("eight coordinates must fail")
	}
}
