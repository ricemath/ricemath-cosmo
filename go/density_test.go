package cosmo

import (
	"math"
	"testing"
)

func checkDensityReplay[T Float](t *testing.T, name string, f func(*Cosmology[T], T) (T, error)) {
	t.Helper()
	r := replayZ(t, name, func(_ string, c *Cosmology[T], z T) (T, error) { return f(c, z) })
	if r.rows == 0 {
		t.Errorf("%s: no rows", name)
	}
}

func checkBoth(t *testing.T, name string, f64 func(*Cosmology[float64], float64) (float64, error), f32 func(*Cosmology[float32], float32) (float32, error)) {
	checkDensityReplay(t, name, f64)
	checkDensityReplay(t, name, f32)
}

func TestOmegaMatterReplaysTheFixtures(t *testing.T) {
	checkBoth(t, "omega_matter", OmegaMatter[float64], OmegaMatter[float32])
}

func TestOmegaDarkEnergyReplaysTheFixtures(t *testing.T) {
	checkBoth(t, "omega_dark_energy", OmegaDarkEnergy[float64], OmegaDarkEnergy[float32])
}

func TestOmegaPhotonReplaysTheFixtures(t *testing.T) {
	checkBoth(t, "omega_photon", OmegaPhoton[float64], OmegaPhoton[float32])
}

func TestOmegaNeutrinoReplaysTheFixtures(t *testing.T) {
	checkBoth(t, "omega_neutrino", OmegaNeutrino[float64], OmegaNeutrino[float32])
}

func TestOmegaCurvatureReplaysTheFixtures(t *testing.T) {
	checkBoth(t, "omega_curvature", OmegaCurvature[float64], OmegaCurvature[float32])
}

func TestCriticalDensityReplaysTheFixtures(t *testing.T) {
	checkBoth(t, "critical_density", CriticalDensity[float64], CriticalDensity[float32])
}

func TestDarkEnergyDensityScaleReplaysTheFixtures(t *testing.T) {
	checkBoth(t, "dark_energy_density_scale", DarkEnergyDensityScale[float64], DarkEnergyDensityScale[float32])
}

func TestDarkEnergyWReplaysTheFixtures(t *testing.T) {
	checkBoth(t, "dark_energy_w", DarkEnergyW[float64], DarkEnergyW[float32])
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
				s, _ := DarkEnergyDensityScale(&c, z)
				w, _ := DarkEnergyW(&c, z)
				if s != 1 || w != -1 {
					t.Errorf("%s z=%v: Lambda scale %v w %v", id, z, s, w)
				}
			}
			om, err := OmegaMatter(&c, z)
			if err != nil {
				continue
			}
			ode, _ := OmegaDarkEnergy(&c, z)
			og, _ := OmegaPhoton(&c, z)
			on, _ := OmegaNeutrino(&c, z)
			ok, _ := OmegaCurvature(&c, z)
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
			rc, _ := CriticalDensity(&c, z)
			rc0, _ := CriticalDensity(&c, 0)
			e, _ := EFunction(&c, z)
			e2 := e * e
			if ratio := rc / rc0; !(math.Abs(ratio-e2) <= 64*eps*tt*math.Abs(e2)) {
				t.Errorf("%s z=%v: rho ratio %v, E^2 %v", id, z, ratio, e2)
			}
		}
	}
}
