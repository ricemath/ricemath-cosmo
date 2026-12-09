package cosmo

import (
	"errors"
	"math"
	"testing"
)

func checkDensityReplay[T Float](t *testing.T, name string, f func(*Cosmology[T], T) (T, error)) {
	r := replayZ(t, name, func(_ string, c *Cosmology[T], z T) (T, error) { return f(c, z) })
	if r.rows == 0 {
		t.Errorf("%s: no rows", name)
	}
}

func TestOmegaAndOtherDensitiesReplayTheFixtures(t *testing.T) {
	both := func(name string, f64 func(*Cosmology[float64], float64) (float64, error), f32 func(*Cosmology[float32], float32) (float32, error)) {
		checkDensityReplay(t, name, f64)
		checkDensityReplay(t, name, f32)
	}
	both("omega_matter", OmegaMatter[float64], OmegaMatter[float32])
	both("omega_dark_energy", OmegaDarkEnergy[float64], OmegaDarkEnergy[float32])
	both("omega_photon", OmegaPhoton[float64], OmegaPhoton[float32])
	both("omega_neutrino", OmegaNeutrino[float64], OmegaNeutrino[float32])
	both("omega_curvature", OmegaCurvature[float64], OmegaCurvature[float32])
	both("critical_density", CriticalDensity[float64], CriticalDensity[float32])
	both("dark_energy_density_scale", DarkEnergyDensityScale[float64], DarkEnergyDensityScale[float32])
	both("dark_energy_w", DarkEnergyW[float64], DarkEnergyW[float32])
}

func TestRoutePSumTodayCriticalDensityAndLambda(t *testing.T) {
	const eps = 0x1p-52
	for id, c := range fixtureModels[float64](t) {
		if s, err := DarkEnergyDensityScale(&c, 0); s != 1 || err != nil {
			t.Errorf("%s: scale at 0: %v, %v", id, s, err)
		}
		tt := 1 + c.Om0() + c.Ode0() + c.Or0() + math.Abs(c.Ok0())
		for _, z := range []float64{0, 0.01, 1, 10, 1100} {
			if c.DarkEnergy().Kind == DarkEnergyLambda {
				s, errS := DarkEnergyDensityScale(&c, z)
				w, errW := DarkEnergyW(&c, z)
				if s != 1 || w != -1 || errS != nil || errW != nil {
					t.Errorf("%s z=%v: Lambda scale %v w %v: %v", id, z, s, w, errors.Join(errS, errW))
				}
			}
			om, err := OmegaMatter(&c, z)
			if err != nil {
				continue
			}
			ode, errDE := OmegaDarkEnergy(&c, z)
			og, errG := OmegaPhoton(&c, z)
			on, errNu := OmegaNeutrino(&c, z)
			ok, errK := OmegaCurvature(&c, z)
			if err := errors.Join(errDE, errG, errNu, errK); err != nil {
				t.Errorf("%s z=%v: density parameters: %v", id, z, err)
				continue
			}
			s := math.Abs(om) + math.Abs(ode) + math.Abs(og) + math.Abs(on) + math.Abs(ok)
			if sum := om + ode + og + on + ok; !(math.Abs(sum-1) <= 64*eps*s) {
				t.Errorf("%s z=%v: sum %v scale %v", id, z, sum, s)
			}
			if z == 0 {
				bound := func(p float64) float64 { return 16 * eps * tt * math.Abs(p) }
				for name, pair := range map[string][2]float64{
					"Om": {om, c.Om0()}, "Ode": {ode, c.Ode0()}, "Og": {og, c.Ogamma0()},
					"Onu": {on, c.Onu0()}, "Ok": {ok, c.Ok0()},
				} {
					if !(math.Abs(pair[0]-pair[1]) <= bound(pair[1])) {
						t.Errorf("%s %s(0): %v want %v", id, name, pair[0], pair[1])
					}
				}
			}
			rc, errRC := CriticalDensity(&c, z)
			rc0, errRC0 := CriticalDensity(&c, 0)
			e, errE := EFunction(&c, z)
			if err := errors.Join(errRC, errRC0, errE); err != nil {
				t.Errorf("%s z=%v: critical density or E: %v", id, z, err)
				continue
			}
			e2 := e * e
			if ratio := rc / rc0; !(math.Abs(ratio-e2) <= 64*eps*tt*math.Abs(e2)) {
				t.Errorf("%s z=%v: rho ratio %v, E^2 %v", id, z, ratio, e2)
			}
		}
	}
}
