package cosmo

import (
	"math"
	"testing"
)

// Finding F4: age and particle horizon of a model with dark energy only converge (the
// closed forms 2 s^(3+3w)/(3+3w) and 2 s^(1+3w)/(1+3w) with s = 1/sqrt(1+z) are the
// reference), and f32 E and 1/E do not overflow early.
func TestF4DarkEnergyTailsMatchClosedForm(t *testing.T) {
	for _, z := range []float64{0, 0.53, 1e6} {
		s := 1 / math.Sqrt(1+z)
		c, err := Flat(70.0, 0.0, DarkEnergy[float64]{Kind: DarkEnergyConstantW, W: -0.9}, Radiation[float64]{})
		if err != nil {
			t.Fatal(err)
		}
		want := HubbleTime(&c) * 2 * math.Pow(s, 3-2.7) / (3 - 2.7)
		got, err := Age(&c, z)
		if err != nil || math.Abs(got-want) > 1e-11*want {
			t.Fatalf("f64 age z=%v: %v %v want %v", z, got, err, want)
		}
		c32, ec32 := Flat(float32(70), 0, DarkEnergy[float32]{Kind: DarkEnergyConstantW, W: -0.9}, Radiation[float32]{})
		if ec32 != nil {
			t.Fatal(ec32)
		}
		got32, err := Age(&c32, float32(z))
		if err != nil || math.Abs(float64(got32)-want) > 1e-4*want {
			t.Fatalf("f32 age z=%v: %v %v want %v", z, got32, err, want)
		}
		ch, ech := Flat(70.0, 0.0, DarkEnergy[float64]{Kind: DarkEnergyConstantW, W: -0.3}, Radiation[float64]{})
		if ech != nil {
			t.Fatal(ech)
		}
		wantH := ch.hubbleDistanceMpc() * 2 * math.Pow(s, 1-0.9) / (1 - 0.9)
		h, err := ParticleHorizon(&ch, z)
		if err != nil || math.Abs(h-wantH) > 1e-11*wantH {
			t.Fatalf("f64 horizon z=%v: %v %v want %v", z, h, err, wantH)
		}
		ch32, ech32 := Flat(float32(70), 0, DarkEnergy[float32]{Kind: DarkEnergyConstantW, W: -0.3}, Radiation[float32]{})
		if ech32 != nil {
			t.Fatal(ech32)
		}
		h32, err := ParticleHorizon(&ch32, float32(z))
		if err != nil || math.Abs(float64(h32)-wantH) > 1e-4*wantH {
			t.Fatalf("f32 horizon z=%v: %v %v want %v", z, h32, err, wantH)
		}
	}
}

func TestF4F32EDoesNotOverflowEarly(t *testing.T) {
	c, err := Flat(float32(67.5), 0.31, DarkEnergy[float32]{Kind: DarkEnergyLambda}, NewRadiation(float32(2.725), float32(3.046)))
	if err != nil {
		t.Fatal(err)
	}
	e, err := EFunction(&c, float32(3.1e19))
	if err != nil || !(e > 1e36 && e < 1e37) {
		t.Fatalf("E = %v, %v", e, err)
	}
	inv, err := InvEFunction(&c, float32(3.1e19))
	if err != nil || !(inv > 1e-38 && inv < 1e-36) {
		t.Fatalf("1/E = %v, %v", inv, err)
	}
}
