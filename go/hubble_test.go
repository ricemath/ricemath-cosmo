package cosmo

import (
	"math"
	"strings"
	"testing"
)

func checkHubbleReplay[T Float](t *testing.T, name string, f func(*Cosmology[T], T) (T, error)) {
	t.Helper()
	r := replayZ(t, name, func(_ string, c *Cosmology[T], z T) (T, error) { return f(c, z) })
	t.Logf("%s float32=%t: %+v", name, is32[T](), r)
	if r.rows != 360 || r.errorRows != 5 {
		t.Errorf("unexpected report: %+v", r)
	}
}

func TestEFunction(t *testing.T) {
	checkHubbleReplay(t, "e_function", EFunction[float64])
	checkHubbleReplay(t, "e_function", EFunction[float32])
}

func TestInvEFunction(t *testing.T) {
	checkHubbleReplay(t, "inv_e_function", InvEFunction[float64])
	checkHubbleReplay(t, "inv_e_function", InvEFunction[float32])
}

func TestHubbleParameter(t *testing.T) {
	checkHubbleReplay(t, "hubble_parameter", HubbleParameter[float64])
	checkHubbleReplay(t, "hubble_parameter", HubbleParameter[float32])
}

func checkValuesToday[T Float](t *testing.T) {
	t.Helper()
	eps := float64(epsilon[T]())
	for id, c := range fixtureModels[T](t) {
		e, err := EFunction(&c, 0)
		h, herr := HubbleParameter(&c, 0)
		if err != nil || herr != nil || !(math.Abs(float64(e)-1) <= 8*eps) || !(math.Abs(float64(h-c.H0())) <= 8*eps*float64(c.H0())) {
			t.Errorf("%s: today E=%v H=%v errors=%v, %v", id, e, h, err, herr)
		}
		for _, z := range []T{1e-8, 0.01, 0.3, 1, 5, 100, 1100, 1e6} {
			e, err = EFunction(&c, z)
			i, ierr := InvEFunction(&c, z)
			if err != nil || ierr != nil {
				continue
			}
			h, herr = HubbleParameter(&c, z)
			if herr != nil || !(math.Abs(float64(T(e*i))-1) <= 4*eps) || !(math.Abs(float64(h-T(c.H0()*e))) <= 2*eps*float64(h)) {
				t.Errorf("%s z=%v: product or Hubble relation failed: %v", id, z, herr)
			}
		}
	}
}

func TestValuesToday(t *testing.T) {
	checkValuesToday[float64](t)
	checkValuesToday[float32](t)
}

func TestEFunctionReplayRejectsBrokenResults(t *testing.T) {
	for _, kind := range []string{"value", "input"} {
		_, failures := collectReplay(t, "e_function", 1, func(_ string, c *Cosmology[float64], z, _ float64) (float64, error) {
			if kind == "input" && z == -1 {
				return 1, nil
			}
			y, err := EFunction(c, z)
			if kind == "value" {
				y *= 1 + 1e-6
			}
			return y, err
		})
		message := replayMessage(failures)
		want := "route O"
		if kind == "input" {
			want = "flat_lcdm z=-1: expected InvalidInput z"
		}
		if !strings.HasPrefix(message, "failed rows") || !strings.Contains(message, want) {
			t.Errorf("%s: missing failure %q in %s", kind, want, message)
		}
	}
}
