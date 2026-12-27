package cosmo

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"

	"ricemath.com/cosmo/internal/repotest"
)

// specFn is one function of the spectrum and horizon group on a flat list of inputs: the
// plain call, the Propagate form and the U form (built from the same list).
type specFn struct {
	name   string
	values []float64
	skip   map[int]bool // inputs that a central difference cannot move (a bound or an unused input)
	plain  func(v []float64) (float64, error)
	prop   func(v, s []float64, corr [][]float64) (Propagated[float64], error)
	u      func(v, s []float64) (Uncertain[float64], error)
}

func specModel(t *testing.T, rad Radiation[float64]) Cosmology[float64] {
	t.Helper()
	c, err := Flat(70.0, 0.3, Lambda[float64](), rad)
	if err != nil {
		t.Fatal(err)
	}
	return c
}

func measuredOf(c Cosmology[float64], s []float64) *MeasuredCosmology[float64] {
	var sd [8]float64
	copy(sd[:], s[:7])
	return &MeasuredCosmology[float64]{plain: c, stdDev: sd}
}

func ms(v, s []float64, i int) Measured[float64] { return Measured[float64]{Value: v[i], StdDev: s[i]} }

func specFns(t *testing.T) []specFn {
	t.Helper()
	nr := specModel(t, NoRadiation[float64]())
	rad := specModel(t, NewRadiation(2.725, 3.046))
	build := func(tpl *Cosmology[float64], v []float64) Cosmology[float64] {
		c, err := modelFrom(tpl, v[:7:7])
		if err != nil {
			t.Fatal(err)
		}
		return c
	}
	return append(append(append(transferFns(), powerFns(nr, build)...), pairFns()...), soundFns(rad, build)...)
}

func withModel(m []float64, rest ...float64) []float64 {
	return append(append([]float64(nil), m...), rest...)
}

var (
	model7 = []float64{70, 0.3, 0.7, 0, 0, -1, 0}
	radio7 = []float64{70, 0.3, 0.7, 2.725, 3.046, -1, 0}
)

type buildFn = func(*Cosmology[float64], []float64) Cosmology[float64]

func transferFns() []specFn {
	return []specFn{
		{
			name: "transfer_eh98", values: []float64{0.1, 0.3, 0.05, 0.7, 2.725},
			plain: func(v []float64) (float64, error) { return TransferEH98(v[0], v[1], v[2], v[3], v[4]) },
			prop:  TransferEH98Propagate[float64],
			u: func(v, s []float64) (Uncertain[float64], error) {
				return TransferEH98U(ms(v, s, 0), ms(v, s, 1), ms(v, s, 2), ms(v, s, 3), ms(v, s, 4))
			},
		},
		{
			name: "transfer_eh98_nowiggle", values: []float64{0.1, 0.3, 0.05, 0.7, 2.725},
			plain: func(v []float64) (float64, error) { return TransferEH98NoWiggle(v[0], v[1], v[2], v[3], v[4]) },
			prop:  TransferEH98NoWigglePropagate[float64],
			u: func(v, s []float64) (Uncertain[float64], error) {
				return TransferEH98NoWiggleU(ms(v, s, 0), ms(v, s, 1), ms(v, s, 2), ms(v, s, 3), ms(v, s, 4))
			},
		},
	}
}

func powerFns(nr Cosmology[float64], build buildFn) []specFn {
	return []specFn{
		{
			name: "power_spectrum_eh98", values: withModel(model7, 0.1, 0.5, 0.96, 2.0e-9, 0.05, 2.725),
			skip: map[int]bool{3: true, 4: true},
			plain: func(v []float64) (float64, error) {
				c := build(&nr, v)
				return PowerSpectrumEH98(&c, v[7], v[8], v[9], v[10], v[11], v[12])
			},
			prop: func(v, s []float64, r [][]float64) (Propagated[float64], error) {
				return PowerSpectrumEH98Propagate(&nr, v, s, r)
			},
			u: func(v, s []float64) (Uncertain[float64], error) {
				return PowerSpectrumEH98U(measuredOf(nr, s), ms(v, s, 7), ms(v, s, 8), ms(v, s, 9), ms(v, s, 10), ms(v, s, 11), ms(v, s, 12))
			},
		},
		{
			name: "sigma8_from_amplitude", values: withModel(model7, 0.96, 2.0e-9, 0.05, 2.725),
			skip: map[int]bool{3: true, 4: true},
			plain: func(v []float64) (float64, error) {
				c := build(&nr, v)
				return Sigma8FromAmplitude(&c, v[7], v[8], v[9], v[10])
			},
			prop: func(v, s []float64, r [][]float64) (Propagated[float64], error) {
				return Sigma8FromAmplitudePropagate(&nr, v, s, r)
			},
			u: func(v, s []float64) (Uncertain[float64], error) {
				return Sigma8FromAmplitudeU(measuredOf(nr, s), ms(v, s, 7), ms(v, s, 8), ms(v, s, 9), ms(v, s, 10))
			},
		},
		{
			name: "amplitude_from_sigma8", values: withModel(model7, 0.96, 0.8, 0.05, 2.725),
			skip: map[int]bool{3: true, 4: true},
			plain: func(v []float64) (float64, error) {
				c := build(&nr, v)
				return AmplitudeFromSigma8(&c, v[7], v[8], v[9], v[10])
			},
			prop: func(v, s []float64, r [][]float64) (Propagated[float64], error) {
				return AmplitudeFromSigma8Propagate(&nr, v, s, r)
			},
			u: func(v, s []float64) (Uncertain[float64], error) {
				return AmplitudeFromSigma8U(measuredOf(nr, s), ms(v, s, 7), ms(v, s, 8), ms(v, s, 9), ms(v, s, 10))
			},
		},
	}
}

func pairFns() []specFn {
	return []specFn{
		{
			name: "recombination_redshift_hs96", values: []float64{0.0224, 0.143},
			plain: func(v []float64) (float64, error) { return RecombinationRedshiftHS96(v[0], v[1]) },
			prop:  RecombinationRedshiftHS96Propagate[float64],
			u: func(v, s []float64) (Uncertain[float64], error) {
				return RecombinationRedshiftHS96U(ms(v, s, 0), ms(v, s, 1))
			},
		},
		{
			name: "drag_redshift_eh98", values: []float64{0.0224, 0.143},
			plain: func(v []float64) (float64, error) { return DragRedshiftEH98(v[0], v[1]) },
			prop:  DragRedshiftEH98Propagate[float64],
			u: func(v, s []float64) (Uncertain[float64], error) {
				return DragRedshiftEH98U(ms(v, s, 0), ms(v, s, 1))
			},
		},
	}
}

func soundFns(rad Cosmology[float64], build buildFn) []specFn {
	return []specFn{
		{
			name: "sound_horizon", values: withModel(radio7, 0.049, 1100),
			plain: func(v []float64) (float64, error) {
				c := build(&rad, v)
				return SoundHorizon(&c, v[7], v[8])
			},
			prop: func(v, s []float64, r [][]float64) (Propagated[float64], error) {
				return SoundHorizonPropagate(&rad, v, s, r)
			},
			u: func(v, s []float64) (Uncertain[float64], error) {
				return SoundHorizonU(measuredOf(rad, s), ms(v, s, 7), ms(v, s, 8))
			},
		},
		{
			name: "particle_horizon", values: withModel(radio7, 1100),
			plain: func(v []float64) (float64, error) {
				c := build(&rad, v)
				return ParticleHorizon(&c, v[7])
			},
			prop: func(v, s []float64, r [][]float64) (Propagated[float64], error) {
				return ParticleHorizonPropagate(&rad, v, s, r)
			},
			u: func(v, s []float64) (Uncertain[float64], error) {
				return ParticleHorizonU(measuredOf(rad, s), ms(v, s, 7))
			},
		},
	}
}

func lookup(t *testing.T, name string) specFn {
	t.Helper()
	for _, f := range specFns(t) {
		if f.name == name {
			return f
		}
	}
	t.Fatalf("no function %s", name)
	return specFn{}
}

// Each function has a U and a Propagate form; the U form agrees with Propagate for independent
// inputs and the value has the bits of the plain call.
func TestSpectrumUAndPropagateAgree(t *testing.T) {
	for _, f := range specFns(t) {
		s := make([]float64, len(f.values))
		for i, v := range f.values {
			s[i] = 1e-3 * math.Abs(v)
		}
		if strings.Contains(f.name, "power") || strings.Contains(f.name, "sigma8") || strings.Contains(f.name, "amplitude") {
			s[3], s[4] = 0, 0
		}
		want, err := f.plain(f.values)
		if err != nil {
			t.Fatalf("%s: %v", f.name, err)
		}
		p, err := f.prop(f.values, s, nil)
		if err != nil {
			t.Fatalf("%s: propagate: %v", f.name, err)
		}
		u, err := f.u(f.values, s)
		if err != nil {
			t.Fatalf("%s: U: %v", f.name, err)
		}
		if math.Float64bits(p.Output.Value) != math.Float64bits(want) || math.Float64bits(u.Value) != math.Float64bits(want) {
			t.Errorf("%s: value bits differ from the plain call", f.name)
		}
		if !(p.Output.StdDev > 0) || u.StdDev != p.Output.StdDev {
			t.Errorf("%s: U %g and Propagate %g differ", f.name, u.StdDev, p.Output.StdDev)
		}
	}
}

// A function with no row in the reference file: each gradient against a central difference
// of the plain call.
func TestSpectrumGradientsMatchCentralDifference(t *testing.T) {
	for _, f := range specFns(t) {
		if strings.HasSuffix(f.name, "_hs96") || f.name == "drag_redshift_eh98" {
			continue // replayed against the reference rows
		}
		p, err := f.prop(f.values, make([]float64, len(f.values)), nil)
		if err != nil {
			t.Fatalf("%s: %v", f.name, err)
		}
		if len(p.Gradient) != len(f.values) {
			t.Fatalf("%s: gradient length %d", f.name, len(p.Gradient))
		}
		y := p.Output.Value
		for i, x := range f.values {
			if f.skip[i] {
				continue
			}
			h := 1e-4 * math.Abs(x)
			if x == 0 || (i == 2 && strings.Contains(f.name, "horizon")) {
				h = 1e-4
			}
			up := append([]float64(nil), f.values...)
			dn := append([]float64(nil), f.values...)
			up[i], dn[i] = x+h, x-h
			a, errA := f.plain(up)
			b, errB := f.plain(dn)
			if errA != nil || errB != nil {
				t.Fatalf("%s[%d]: plain %v %v", f.name, i, errA, errB)
			}
			want := (a - b) / (2 * h)
			scale := math.Abs(y/(x+1e-30)) + math.Abs(want)
			if math.Abs(p.Gradient[i]-want) > 1e-4*scale+1e-12*math.Abs(y) {
				t.Errorf("%s[%d]: gradient %g, central difference %g", f.name, i, p.Gradient[i], want)
			}
		}
	}
}

// The mpmath rows of the reference file for the two redshift fits, with the tolerance of the Rust test.
func TestSpectrumReplaysReferenceRows(t *testing.T) {
	text := repotest.File(t, "tests/data/uncertain_reference.tsv")
	seen := 0
	for _, row := range strings.Split(string(text), "\n") {
		cells := strings.Split(row, "\t")
		if strings.HasPrefix(row, "#") || len(cells) < 4 {
			continue
		}
		if !strings.HasSuffix(cells[2], "_hs96") && cells[2] != "drag_redshift_eh98" {
			continue
		}
		seen++
		f := lookup(t, cells[2])
		nums := make([]float64, 0, 24)
		for _, c := range cells[3:] {
			x, err := strconv.ParseFloat(c, 64)
			if err != nil {
				t.Fatal(err)
			}
			nums = append(nums, x)
		}
		v, s := nums[:2], nums[8:10]
		p, err := f.prop(v, s, nil)
		if err != nil {
			t.Fatalf("%s: %v", cells[2], err)
		}
		want, err := f.plain(v)
		if err != nil {
			t.Fatal(err)
		}
		if math.Float64bits(p.Output.Value) != math.Float64bits(want) {
			t.Errorf("%s: value bits differ", cells[2])
		}
		for i := 0; i < 2; i++ {
			if math.Abs(p.Gradient[i]-nums[16+i]) > 1e-9*math.Abs(nums[16+i]) {
				t.Errorf("%s[%d]: got %g want %g", cells[2], i, p.Gradient[i], nums[16+i])
			}
		}
		last := nums[len(nums)-1]
		if math.Abs(p.Output.StdDev-last) > 1e-9*math.Abs(last) {
			t.Errorf("%s: std_dev got %g want %g", cells[2], p.Output.StdDev, last)
		}
		u, err := f.u(v, s)
		if err != nil || u.StdDev != p.Output.StdDev {
			t.Errorf("%s: U form %v %v", cells[2], u, err)
		}
		if e, err := f.prop(v, []float64{0, 0}, nil); err != nil || e.Output.StdDev != 0 {
			t.Errorf("%s: exact call %v %v", cells[2], e.Output, err)
		}
	}
	if seen == 0 {
		t.Fatal("no reference rows")
	}
}

// Exact inputs: the deviation is zero, the value keeps the plain bits and Propagate still
// returns the complete gradient.
func TestSpectrumExactInputs(t *testing.T) {
	for _, f := range specFns(t) {
		z := make([]float64, len(f.values))
		u, err := f.u(f.values, z)
		want, perr := f.plain(f.values)
		if perr != nil {
			t.Fatal(perr)
		}
		if err != nil || u.StdDev != 0 || u.Warning != nil || math.Float64bits(u.Value) != math.Float64bits(want) {
			t.Errorf("%s: exact U %v %v", f.name, u, err)
		}
		p, err := f.prop(f.values, z, nil)
		if err != nil || p.Output.StdDev != 0 {
			t.Fatalf("%s: exact propagate %v %v", f.name, p.Output, err)
		}
		nonzero := 0
		for _, g := range p.Gradient {
			if g != 0 {
				nonzero++
			}
		}
		if nonzero == 0 {
			t.Errorf("%s: exact propagate has no gradient", f.name)
		}
	}
}

// Linked inputs: the deviation follows the correlation matrix, and a bad matrix or bad standard
// deviation is an error.
func TestSpectrumLinkedInputs(t *testing.T) {
	for _, f := range specFns(t) {
		n := len(f.values)
		s := make([]float64, n)
		for i, v := range f.values {
			s[i] = 1e-3 * math.Abs(v)
		}
		if strings.Contains(f.name, "power") || strings.Contains(f.name, "sigma8") || strings.Contains(f.name, "amplitude") {
			s[3], s[4] = 0, 0
		}
		corr := make([][]float64, n)
		for i := range corr {
			corr[i] = make([]float64, n)
			corr[i][i] = 1
		}
		corr[0][1], corr[1][0] = 0.9, 0.9
		p, err := f.prop(f.values, s, corr)
		if err != nil {
			t.Fatalf("%s: %v", f.name, err)
		}
		var sum float64
		for i := 0; i < n; i++ {
			for j := 0; j < n; j++ {
				sum += p.Gradient[i] * p.Gradient[j] * s[i] * s[j] * corr[i][j]
			}
		}
		if math.Abs(p.Output.StdDev-math.Sqrt(sum)) > 1e-9*math.Sqrt(sum) {
			t.Errorf("%s: std_dev %g, from the matrix %g", f.name, p.Output.StdDev, math.Sqrt(sum))
		}
		indep, err := f.prop(f.values, s, nil)
		if err != nil {
			t.Fatal(err)
		}
		if indep.Output.StdDev == p.Output.StdDev {
			t.Errorf("%s: the correlation changed nothing", f.name)
		}
		corr[0][1] = 2
		var bc *BadCorrelationError
		if _, err := f.prop(f.values, s, corr); !errors.As(err, &bc) {
			t.Errorf("%s: bad correlation: %v", f.name, err)
		}
		s[0] = -1
		var bs *BadStdDevError
		if _, err := f.prop(f.values, s, nil); !errors.As(err, &bs) {
			t.Errorf("%s: bad std_dev: %v", f.name, err)
		}
		if _, err := f.prop(f.values[:n-1], make([]float64, n-1), nil); err == nil {
			t.Errorf("%s: a short list is accepted", f.name)
		}
	}
}

// Input limits: nominal errors stay errors, and a two-deviation interval across a limit warns.
func TestSpectrumInputLimitsAndWarnings(t *testing.T) {
	pair := lookup(t, "recombination_redshift_hs96")
	var in *InvalidInputError
	if _, err := pair.prop([]float64{0.3, 0.2}, []float64{0, 0}, nil); !errors.As(err, &in) || in.Name != "baryon_h2" {
		t.Errorf("baryon above matter: %v", err)
	}
	u, err := DragRedshiftEH98U(Measured[float64]{Value: 0.003, StdDev: 0.001}, Measured[float64]{Value: 0.143})
	if err != nil || u.Warning == nil || u.Warning.Input != "baryon_h2" {
		t.Errorf("lower limit: %v %v", u, err)
	}
	u, err = DragRedshiftEH98U(Measured[float64]{Value: 0.1}, Measured[float64]{Value: 0.12, StdDev: 0.02})
	if err != nil || u.Warning == nil || u.Warning.Input != "baryon_h2" {
		t.Errorf("order limit: %v %v", u, err)
	}
	if u, err = DragRedshiftEH98U(Measured[float64]{Value: 0.0224, StdDev: 1e-4}, Measured[float64]{Value: 0.143, StdDev: 1e-3}); err != nil || u.Warning != nil {
		t.Errorf("interior point: %v %v", u, err)
	}
}

// The sound and particle horizon limits: ob0 against om0, photons, and z.
func TestSoundAndParticleHorizonLimits(t *testing.T) {
	var in *InvalidInputError
	sound := lookup(t, "sound_horizon")
	rad := specModel(t, NewRadiation(2.725, 3.046))
	m := measuredOf(rad, make([]float64, 7))
	u, err := SoundHorizonU(m, Measured[float64]{Value: 0.3, StdDev: 0.01}, Measured[float64]{Value: 1100})
	if err != nil || u.Warning == nil || u.Warning.Input != "ob0" {
		t.Errorf("ob0 = om0 edge: %v %v", u, err)
	}
	v := append([]float64(nil), sound.values...)
	v[7] = 0.4
	if _, err := sound.prop(v, make([]float64, 9), nil); !errors.As(err, &in) || in.Name != "ob0" {
		t.Errorf("ob0 above om0: %v", err)
	}
	var nv *NoValueError
	none := specModel(t, NoRadiation[float64]())
	if _, err := SoundHorizonU(ExactCosmology(none), Measured[float64]{Value: 0.05}, Measured[float64]{Value: 1100}); !errors.As(err, &nv) {
		t.Errorf("no photons: %v", err)
	}
	u, err = SoundHorizonU(m, Measured[float64]{Value: 0.049}, Measured[float64]{Value: 1, StdDev: 0.7})
	if err != nil || u.Warning == nil || u.Warning.Input != "z" {
		t.Errorf("z limit: %v %v", u, err)
	}
	if _, err := ParticleHorizonU(m, Measured[float64]{Value: -1}); !errors.As(err, &in) || in.Name != "z" {
		t.Errorf("particle horizon z: %v", err)
	}
}

// Seams: the k = 0 regime of the power spectrum, the sinc corner of the transfer function and
// outputs that are not available.
func TestSpectrumSeamsAndUnavailable(t *testing.T) {
	nr := specModel(t, NoRadiation[float64]())
	ex := ExactCosmology(nr)
	exact := func(v float64) Measured[float64] { return Measured[float64]{Value: v} }
	var nv *NoValueError
	if _, err := PowerSpectrumEH98U(ex, exact(0), exact(0.5), exact(0), exact(1), exact(0.05), exact(2.725)); !errors.As(err, &nv) {
		t.Errorf("k = 0 with n_s = 0: %v", err)
	}
	u, err := PowerSpectrumEH98U(ex, exact(0), exact(0.5), Measured[float64]{Value: 2, StdDev: 0.01}, exact(1), exact(0.05), exact(2.725))
	if err != nil || u.Value != 0 || !isFinite(u.StdDev) {
		t.Errorf("k = 0 with n_s = 2: %v %v", u, err)
	}
	// k = 0 with n_s = 1: the plain value is 0, and the transfer slope in k is not finite.
	_, err = PowerSpectrumEH98U(ex, Measured[float64]{Value: 0, StdDev: 1e-3}, exact(0.5), exact(1), exact(1), exact(0.05), exact(2.725))
	if !errors.Is(err, ErrUnavailable) {
		t.Errorf("k = 0, n_s = 1: %v", err)
	}
	// k = 0 with 0 < n_s < 1: the slope in k is infinite.
	_, err = PowerSpectrumEH98U(ex, Measured[float64]{Value: 0, StdDev: 1e-3}, exact(0.5), exact(0.96), exact(1), exact(0.05), exact(2.725))
	if !errors.Is(err, ErrUnavailable) {
		t.Errorf("k = 0, n_s < 1: %v", err)
	}
	// The sinc corner at x = 1e-8: the step is added and the warning names k.
	tiny, err := TransferEH98U(Measured[float64]{Value: 1e-11, StdDev: 1e-12}, exact(0.3), exact(0.05), exact(0.7), exact(2.725))
	if err != nil || tiny.Warning == nil || tiny.Warning.Input != "k" {
		t.Errorf("sinc corner: %v %v", tiny, err)
	}
	wide, err := TransferEH98U(Measured[float64]{Value: 0.1, StdDev: 1e-3}, exact(0.3), exact(0.05), exact(0.7), exact(2.725))
	if err != nil || wide.Warning != nil {
		t.Errorf("away from the corner: %v %v", wide, err)
	}
	// omega_b = 0 is allowed for the no-wiggle form but has no slope in omega_b.
	if _, err := TransferEH98NoWiggleU(exact(0.1), exact(0.3), exact(0), exact(0.7), exact(2.725)); err != nil {
		t.Errorf("exact omega_b = 0: %v", err)
	}
	_, err = TransferEH98NoWiggleU(exact(0.1), exact(0.3), Measured[float64]{Value: 0, StdDev: 0.01}, exact(0.7), exact(2.725))
	if !errors.Is(err, ErrUnavailable) {
		t.Errorf("uncertain omega_b = 0: %v", err)
	}
	// An amplitude of 0 has no slope of sigma8.
	_, err = Sigma8FromAmplitudeU(ex, exact(0.96), Measured[float64]{Value: 0, StdDev: 1e-10}, exact(0.05), exact(2.725))
	if !errors.Is(err, ErrUnavailable) {
		t.Errorf("amplitude 0: %v", err)
	}
	// The growth factor needs t_cmb0 without uncertainty.
	rad := specModel(t, NoRadiation[float64]())
	s := make([]float64, 13)
	s[3] = 0.01
	_, err = PowerSpectrumEH98Propagate(&rad, []float64{70, 0.3, 0.7, 0, 0, -1, 0, 0.1, 0.5, 0.96, 1, 0.05, 2.725}, s, nil)
	if !errors.Is(err, ErrUnavailable) {
		t.Errorf("t_cmb0 uncertainty: %v", err)
	}
}
