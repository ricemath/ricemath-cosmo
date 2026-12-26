package cosmo

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"

	"ricemath.com/cosmo/internal/repotest"
)

type densityFn struct {
	plain func(*Cosmology[float64], float64) (float64, error)
	u     func(*MeasuredCosmology[float64], Measured[float64]) (Uncertain[float64], error)
	prop  func(*Cosmology[float64], []float64, []float64, [][]float64) (Propagated[float64], error)
}

func densityFns() map[string]densityFn {
	return map[string]densityFn{
		"omega_matter":              {OmegaMatter[float64], OmegaMatterU[float64], OmegaMatterPropagate[float64]},
		"omega_dark_energy":         {OmegaDarkEnergy[float64], OmegaDarkEnergyU[float64], OmegaDarkEnergyPropagate[float64]},
		"omega_photon":              {OmegaPhoton[float64], OmegaPhotonU[float64], OmegaPhotonPropagate[float64]},
		"omega_neutrino":            {OmegaNeutrino[float64], OmegaNeutrinoU[float64], OmegaNeutrinoPropagate[float64]},
		"omega_curvature":           {OmegaCurvature[float64], OmegaCurvatureU[float64], OmegaCurvaturePropagate[float64]},
		"critical_density":          {CriticalDensity[float64], CriticalDensityU[float64], CriticalDensityPropagate[float64]},
		"dark_energy_density_scale": {DarkEnergyDensityScale[float64], DarkEnergyDensityScaleU[float64], DarkEnergyDensityScalePropagate[float64]},
		"dark_energy_w":             {DarkEnergyW[float64], DarkEnergyWU[float64], DarkEnergyWPropagate[float64]},
		"growth_factor":             {GrowthFactor[float64], GrowthFactorU[float64], GrowthFactorPropagate[float64]},
		"growth_rate":               {GrowthRate[float64], GrowthRateU[float64], GrowthRatePropagate[float64]},
	}
}

func relNear(got, want float64) bool { return math.Abs(got-want) <= 1e-9*math.Abs(want)+1e-25 }

// The mpmath rows of tests/data/uncertain_reference.tsv for the density group: gradients and
// deviations agree, the value has the plain bits, and the U form agrees with Propagate.
func TestDensityGroupReplaysReference(t *testing.T) {
	text := repotest.File(t, "tests/data/uncertain_reference.tsv")
	fns, seen := densityFns(), 0
	for _, row := range strings.Split(string(text), "\n") {
		cells := strings.Split(row, "\t")
		if strings.HasPrefix(row, "#") || len(cells) < 4 {
			continue
		}
		f, ok := fns[cells[2]]
		if !ok {
			continue
		}
		seen++
		replayDensityRow(t, cells, f)
	}
	if seen < 20 {
		t.Fatalf("replayed %d rows", seen)
	}
}

// replayDensityRow checks one reference row against the plain, Propagate and U forms.
func replayDensityRow(t *testing.T, cells []string, f densityFn) {
	t.Helper()
	var err error
	{
		nums := make([]float64, 0, 25)
		for _, s := range cells[3:] {
			x, perr := strconv.ParseFloat(s, 64)
			if perr != nil {
				t.Fatal(perr)
			}
			nums = append(nums, x)
		}
		v, s := nums[:8], nums[8:16]
		de := Lambda[float64]()
		switch cells[1] {
		case "constant":
			de = ConstantW(v[5])
		case "cpl":
			de = W0Wa(v[5], v[6])
		}
		r := NewRadiation(v[3], v[4])
		var c Cosmology[float64]
		if cells[0] == "1" {
			c, err = Flat(v[0], v[1], de, r)
		} else {
			c, err = NewCosmology(v[0], v[1], v[2], de, r)
		}
		if err != nil {
			t.Fatal(err)
		}
		p, err := f.prop(&c, v, s, nil)
		if err != nil {
			t.Fatalf("%s: %v", cells[2], err)
		}
		want := okOrPanic(f.plain(&c, v[7]))
		if math.Float64bits(p.Output.Value) != math.Float64bits(want) {
			t.Errorf("%s: value bits differ", cells[2])
		}
		for i, g := range p.Gradient {
			if !relNear(g, nums[16+i]) {
				t.Errorf("%s[%d]: got %g want %g", cells[2], i, g, nums[16+i])
			}
		}
		if !relNear(p.Output.StdDev, nums[24]) {
			t.Errorf("%s: std_dev got %g want %g", cells[2], p.Output.StdDev, nums[24])
		}
		m := &MeasuredCosmology[float64]{plain: c, stdDev: [8]float64(s)}
		u, err := f.u(m, Measured[float64]{Value: v[7], StdDev: s[7]})
		if err != nil || u.StdDev != p.Output.StdDev || u.Value != p.Output.Value {
			t.Errorf("%s: U form differs: %v %v", cells[2], u, err)
		}
		exact, err := f.prop(&c, v, make([]float64, 8), nil)
		if err != nil || exact.Output.StdDev != 0 {
			t.Errorf("%s: all-exact call: %v %v", cells[2], exact.Output, err)
		}
	}
}

func TestDensityGroupErrors(t *testing.T) {
	c := okOrPanic(Flat(70.0, 0.3, Lambda[float64](), NoRadiation[float64]()))
	v := []float64{70, 0.3, 0.7, 0, 0, -1, 0, 1}
	var bad *BadStdDevError
	s := make([]float64, 8)
	s[1] = -1
	if _, err := OmegaMatterPropagate(&c, v, s, nil); !errors.As(err, &bad) || bad.Input != "om0" {
		t.Errorf("bad std_dev: %v", err)
	}
	r := [][]float64{{1, 0.5}, {0.5, 1}}
	var corr *BadCorrelationError
	if _, err := OmegaMatterPropagate(&c, v, make([]float64, 8), r); !errors.As(err, &corr) {
		t.Errorf("bad correlation: %v", err)
	}
	v[7] = -1
	var in *InvalidInputError
	if _, err := OmegaMatterPropagate(&c, v, make([]float64, 8), nil); !errors.As(err, &in) || in.Name != "z" {
		t.Errorf("nominal z: %v", err)
	}
	v[7] = 1
	s = make([]float64, 8)
	s[7] = 0.7 // 1 - 2*0.7 < 0 is a near_limit warning for z
	u, err := OmegaMatterU(ExactCosmology(c), Measured[float64]{Value: 1, StdDev: 0.7})
	if err != nil || u.Warning == nil || u.Warning.Input != "z" || !strings.Contains(u.String(), "near_limit: z") {
		t.Errorf("near limit: %v %v", u, err)
	}
}
