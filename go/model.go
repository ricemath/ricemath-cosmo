package cosmo

// DarkEnergyKind identifies the dark energy equation of state.
type DarkEnergyKind int

// The supported dark energy equations of state.
const (
	DarkEnergyLambda DarkEnergyKind = iota
	DarkEnergyConstantW
	DarkEnergyW0Wa
)

func (k DarkEnergyKind) String() string {
	switch k {
	case DarkEnergyLambda:
		return "Lambda"
	case DarkEnergyConstantW:
		return "ConstantW"
	case DarkEnergyW0Wa:
		return "W0Wa"
	default:
		return "unknown"
	}
}

// DarkEnergy specifies a cosmological constant, constant w, or w(a) = w0 + wa(1-a).
type DarkEnergy[T Float] struct {
	Kind      DarkEnergyKind
	W, W0, Wa T
}

// Lambda returns a cosmological constant.
func Lambda[T Float]() DarkEnergy[T] { return DarkEnergy[T]{Kind: DarkEnergyLambda} }

// ConstantW returns a constant equation of state.
func ConstantW[T Float](w T) DarkEnergy[T] { return DarkEnergy[T]{Kind: DarkEnergyConstantW, W: w} }

// W0Wa returns the linear equation of state in scale factor.
func W0Wa[T Float](w0, wa T) DarkEnergy[T] {
	return DarkEnergy[T]{Kind: DarkEnergyW0Wa, W0: w0, Wa: wa}
}

// Radiation specifies the CMB temperature in K and effective massless neutrino count.
type Radiation[T Float] struct{ TCMB0, NEff T }

// NewRadiation returns radiation inputs, checked by the model constructors.
func NewRadiation[T Float](tCMB0, nEff T) Radiation[T] { return Radiation[T]{TCMB0: tCMB0, NEff: nEff} }

// NoRadiation returns zero photons and neutrinos.
func NoRadiation[T Float]() Radiation[T] { return Radiation[T]{} }

// Cosmology holds checked FLRW parameters. Construct it with Flat or NewCosmology.
type Cosmology[T Float] struct {
	h0, om0, ode0, ogamma0, onu0, ok0 T
	darkEnergy                        DarkEnergy[T]
	radiation                         Radiation[T]
	flat                              bool
}

func checkedRadiation[T Float](h0, om0 T, de DarkEnergy[T], rad Radiation[T]) (T, T, error) {
	if err := checkPositive("h0", h0); err != nil {
		return 0, 0, err
	}
	if err := checkNonNegative("om0", om0); err != nil {
		return 0, 0, err
	}
	var err error
	switch de.Kind {
	case DarkEnergyLambda:
	case DarkEnergyConstantW:
		err = checkFinite("w", de.W)
	case DarkEnergyW0Wa:
		err = checkFinite("w0", de.W0)
		if err == nil {
			err = checkFinite("wa", de.Wa)
		}
	default:
		err = &InvalidInputError{Name: "dark_energy", Reason: "unknown dark energy kind"}
	}
	if err != nil {
		return 0, 0, err
	}
	if err = checkNonNegative("t_cmb0", rad.TCMB0); err != nil {
		return 0, 0, err
	}
	if err = checkNonNegative("n_eff", rad.NEff); err != nil {
		return 0, 0, err
	}
	r := rad.TCMB0 * rad.TCMB0 / h0
	og := fromF64[T](PhotonDensityH2PerK4) * r * r
	on := rad.NEff * fromF64[T](NeutrinoDensityPerPhotonDensity) * og
	if !isFinite(og + on) {
		return 0, 0, &InvalidInputError{Name: "t_cmb0", Reason: "the radiation density is not a finite value of the type"}
	}
	return og, on, nil
}

// Flat derives dark energy density and sets curvature to exactly zero.
func Flat[T Float](h0, om0 T, de DarkEnergy[T], rad Radiation[T]) (Cosmology[T], error) {
	og, on, err := checkedRadiation(h0, om0, de, rad)
	if err != nil {
		return Cosmology[T]{}, err
	}
	ode := 1 - om0 - (og + on)
	if ode != ode || ode < 0 {
		return Cosmology[T]{}, &InvalidInputError{Name: "om0", Reason: "flat model: om0 plus the radiation density must be at most 1"}
	}
	return Cosmology[T]{h0: h0, om0: om0, ode0: ode, ogamma0: og, onu0: on, darkEnergy: de, radiation: rad, flat: true}, nil
}

// NewCosmology preserves the given dark energy density and derives curvature.
func NewCosmology[T Float](h0, om0, ode0 T, de DarkEnergy[T], rad Radiation[T]) (Cosmology[T], error) {
	og, on, err := checkedRadiation(h0, om0, de, rad)
	if err != nil {
		return Cosmology[T]{}, err
	}
	if err = checkNonNegative("ode0", ode0); err != nil {
		return Cosmology[T]{}, err
	}
	return Cosmology[T]{h0: h0, om0: om0, ode0: ode0, ogamma0: og, onu0: on, ok0: 1 - om0 - ode0 - (og + on), darkEnergy: de, radiation: rad}, nil
}

// H0 returns the Hubble constant in km/s/Mpc.
func (c *Cosmology[T]) H0() T { return c.h0 }

// Om0 returns the matter density parameter today.
func (c *Cosmology[T]) Om0() T { return c.om0 }

// Ode0 returns the dark energy density parameter today.
func (c *Cosmology[T]) Ode0() T { return c.ode0 }

// Ogamma0 returns the photon density parameter today.
func (c *Cosmology[T]) Ogamma0() T { return c.ogamma0 }

// Onu0 returns the massless neutrino density parameter today.
func (c *Cosmology[T]) Onu0() T { return c.onu0 }

// Or0 returns the total radiation density parameter today.
func (c *Cosmology[T]) Or0() T { return c.ogamma0 + c.onu0 }

// Ok0 returns curvature, exactly zero for Flat.
func (c *Cosmology[T]) Ok0() T { return c.ok0 }

// DarkEnergy returns the dark energy input.
func (c *Cosmology[T]) DarkEnergy() DarkEnergy[T] { return c.darkEnergy }

// Radiation returns the radiation input.
func (c *Cosmology[T]) Radiation() Radiation[T] { return c.radiation }

// IsFlat reports whether Flat constructed the model.
func (c *Cosmology[T]) IsFlat() bool { return c.flat }

func (c *Cosmology[T]) darkEnergyTerm(a T) T {
	switch c.darkEnergy.Kind {
	case DarkEnergyLambda:
		a2 := a * a
		return a2 * a2
	case DarkEnergyConstantW:
		return powf(a, 1-T(3*c.darkEnergy.W))
	case DarkEnergyW0Wa:
		return powf(a, 1-T(3*(c.darkEnergy.W0+c.darkEnergy.Wa))) * exp(-3*c.darkEnergy.Wa*(1-a))
	default:
		return T(0) / T(0)
	}
}
func (c *Cosmology[T]) scaledE2(a T) T {
	p := c.Or0() + T(a*(c.om0+T(a*c.ok0)))
	if c.ode0 == 0 {
		return p
	}
	return p + T(c.ode0*c.darkEnergyTerm(a))
}
func (c *Cosmology[T]) hubbleDistanceMpc() T { return fromF64[T](SpeedOfLightKMS) / c.h0 }
