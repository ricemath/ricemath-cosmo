//go:build cgo

package cosmocgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_cosmo_capi.a -ldl -lpthread -lm
#include "ricemath_cosmo.h"
*/
import "C"

import (
	"fmt"

	cosmo "github.com/ricemath/ricemath-cosmo-rust/go"
)

func params(c *cosmo.Cosmology[float64]) C.rm_cosmo_params {
	de, rad := c.DarkEnergy(), c.Radiation()
	p := C.rm_cosmo_params{
		h0: C.double(c.H0()), om0: C.double(c.Om0()), ode0: C.double(c.Ode0()),
		t_cmb0: C.double(rad.TCMB0), n_eff: C.double(rad.NEff),
		kind: C.RM_COSMO_KIND_CURVED,
	}
	if c.IsFlat() {
		p.kind = C.RM_COSMO_KIND_FLAT
	}
	switch de.Kind {
	case cosmo.DarkEnergyLambda:
		p.dark_energy = C.RM_COSMO_DE_LAMBDA
	case cosmo.DarkEnergyConstantW:
		p.dark_energy, p.w0 = C.RM_COSMO_DE_CONSTANT_W, C.double(de.W)
	case cosmo.DarkEnergyW0Wa:
		p.dark_energy, p.w0, p.wa = C.RM_COSMO_DE_W0WA, C.double(de.W0), C.double(de.Wa)
	default:
		p.dark_energy = -1
	}
	return p
}

// Each call owns its detail; the C library keeps no thread-local error state.
func evaluate(p C.rm_cosmo_params, f func(*C.rm_cosmo_params, *C.double, *C.rm_cosmo_error_detail) C.int32_t) (float64, error) {
	var out C.double
	var detail C.rm_cosmo_error_detail
	code := f(&p, &out, &detail)
	if code == C.RM_COSMO_OK {
		return float64(out), nil
	}
	reason := C.GoString(&detail.reason[0])
	switch C.rm_cosmo_error_kind(code) {
	case C.RM_COSMO_INVALID_INPUT:
		return 0, &cosmo.InvalidInputError{Name: C.GoString(&detail.field[0]), Reason: reason}
	case C.RM_COSMO_NO_VALUE:
		return 0, &cosmo.NoValueError{Reason: reason}
	case C.RM_COSMO_NO_CONVERGENCE:
		return 0, &cosmo.NoConvergenceError{Reason: reason}
	default:
		return 0, fmt.Errorf("cosmocgo: C status %d (%s): %s", int32(code), C.GoString(C.rm_cosmo_error_kind_name(code)), reason)
	}
}

func age(p C.rm_cosmo_params, z float64) (float64, error) {
	return evaluate(p, func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_age(p, C.double(z), out, detail)
	})
}

// EFunction returns the float64 Rust result; units and domains match cosmo.EFunction.
func EFunction(c *cosmo.Cosmology[float64], z float64) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_e_function(p, C.double(z), out, detail)
	})
}

// InvEFunction returns the float64 Rust result; units and domains match cosmo.InvEFunction.
func InvEFunction(c *cosmo.Cosmology[float64], z float64) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_inv_e_function(p, C.double(z), out, detail)
	})
}

// HubbleParameter returns the float64 Rust result; units and domains match cosmo.HubbleParameter.
func HubbleParameter(c *cosmo.Cosmology[float64], z float64) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_hubble_parameter(p, C.double(z), out, detail)
	})
}

// CriticalDensity returns the float64 Rust result; units and domains match cosmo.CriticalDensity.
func CriticalDensity(c *cosmo.Cosmology[float64], z float64) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_critical_density(p, C.double(z), out, detail)
	})
}

// DarkEnergyDensityScale returns the float64 Rust result; units and domains match cosmo.DarkEnergyDensityScale.
func DarkEnergyDensityScale(c *cosmo.Cosmology[float64], z float64) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_dark_energy_density_scale(p, C.double(z), out, detail)
	})
}

// DarkEnergyW returns the float64 Rust result; units and domains match cosmo.DarkEnergyW.
func DarkEnergyW(c *cosmo.Cosmology[float64], z float64) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_dark_energy_w(p, C.double(z), out, detail)
	})
}

// OmegaCurvature returns the float64 Rust result; units and domains match cosmo.OmegaCurvature.
func OmegaCurvature(c *cosmo.Cosmology[float64], z float64) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_omega_curvature(p, C.double(z), out, detail)
	})
}

// OmegaDarkEnergy returns the float64 Rust result; units and domains match cosmo.OmegaDarkEnergy.
func OmegaDarkEnergy(c *cosmo.Cosmology[float64], z float64) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_omega_dark_energy(p, C.double(z), out, detail)
	})
}

// OmegaMatter returns the float64 Rust result; units and domains match cosmo.OmegaMatter.
func OmegaMatter(c *cosmo.Cosmology[float64], z float64) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_omega_matter(p, C.double(z), out, detail)
	})
}

// OmegaNeutrino returns the float64 Rust result; units and domains match cosmo.OmegaNeutrino.
func OmegaNeutrino(c *cosmo.Cosmology[float64], z float64) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_omega_neutrino(p, C.double(z), out, detail)
	})
}

// OmegaPhoton returns the float64 Rust result; units and domains match cosmo.OmegaPhoton.
func OmegaPhoton(c *cosmo.Cosmology[float64], z float64) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_omega_photon(p, C.double(z), out, detail)
	})
}

// AngularDiameterDistance returns the float64 Rust result; units and domains match cosmo.AngularDiameterDistance.
func AngularDiameterDistance(c *cosmo.Cosmology[float64], z float64) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_angular_diameter_distance(p, C.double(z), out, detail)
	})
}

// ComovingDistance returns the float64 Rust result; units and domains match cosmo.ComovingDistance.
func ComovingDistance(c *cosmo.Cosmology[float64], z float64) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_comoving_distance(p, C.double(z), out, detail)
	})
}

// LuminosityDistance returns the float64 Rust result; units and domains match cosmo.LuminosityDistance.
func LuminosityDistance(c *cosmo.Cosmology[float64], z float64) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_luminosity_distance(p, C.double(z), out, detail)
	})
}

// AngularDiameterDistanceBetween returns the float64 Rust result; units and domains match cosmo.AngularDiameterDistanceBetween.
func AngularDiameterDistanceBetween(c *cosmo.Cosmology[float64], z1, z2 float64) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_angular_diameter_distance_between(p, C.double(z1), C.double(z2), out, detail)
	})
}

// ComovingDistanceBetween returns the float64 Rust result; units and domains match cosmo.ComovingDistanceBetween.
func ComovingDistanceBetween(c *cosmo.Cosmology[float64], z1, z2 float64) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_comoving_distance_between(p, C.double(z1), C.double(z2), out, detail)
	})
}

// HubbleDistance returns the float64 Rust result; units and domains match cosmo.HubbleDistance.
func HubbleDistance(c *cosmo.Cosmology[float64]) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_hubble_distance(p, out, detail)
	})
}

// TransverseComovingDistance returns the float64 Rust result; units and domains match cosmo.TransverseComovingDistance.
func TransverseComovingDistance(c *cosmo.Cosmology[float64], z float64) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_transverse_comoving_distance(p, C.double(z), out, detail)
	})
}

// Age returns the float64 Rust result; units and domains match cosmo.Age.
func Age(c *cosmo.Cosmology[float64], z float64) (float64, error) {
	return age(params(c), z)
}

// HubbleTime returns the float64 Rust result; units and domains match cosmo.HubbleTime.
func HubbleTime(c *cosmo.Cosmology[float64]) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_hubble_time(p, out, detail)
	})
}

// LookbackTime returns the float64 Rust result; units and domains match cosmo.LookbackTime.
func LookbackTime(c *cosmo.Cosmology[float64], z float64) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_lookback_time(p, C.double(z), out, detail)
	})
}

// ComovingKpcPerArcmin returns the float64 Rust result; units and domains match cosmo.ComovingKpcPerArcmin.
func ComovingKpcPerArcmin(c *cosmo.Cosmology[float64], z float64) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_comoving_kpc_per_arcmin(p, C.double(z), out, detail)
	})
}

// DistanceModulus returns the float64 Rust result; units and domains match cosmo.DistanceModulus.
func DistanceModulus(c *cosmo.Cosmology[float64], z float64) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_distance_modulus(p, C.double(z), out, detail)
	})
}

// ProperKpcPerArcmin returns the float64 Rust result; units and domains match cosmo.ProperKpcPerArcmin.
func ProperKpcPerArcmin(c *cosmo.Cosmology[float64], z float64) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_proper_kpc_per_arcmin(p, C.double(z), out, detail)
	})
}

// ComovingVolume returns the float64 Rust result; units and domains match cosmo.ComovingVolume.
func ComovingVolume(c *cosmo.Cosmology[float64], z float64) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_comoving_volume(p, C.double(z), out, detail)
	})
}

// DifferentialComovingVolume returns the float64 Rust result; units and domains match cosmo.DifferentialComovingVolume.
func DifferentialComovingVolume(c *cosmo.Cosmology[float64], z float64) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_differential_comoving_volume(p, C.double(z), out, detail)
	})
}

// RedshiftAtComovingDistance returns the float64 Rust result; units and domains match cosmo.RedshiftAtComovingDistance.
func RedshiftAtComovingDistance(c *cosmo.Cosmology[float64], value float64) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_redshift_at_comoving_distance(p, C.double(value), out, detail)
	})
}

// RedshiftAtLuminosityDistance returns the float64 Rust result; units and domains match cosmo.RedshiftAtLuminosityDistance.
func RedshiftAtLuminosityDistance(c *cosmo.Cosmology[float64], value float64) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_redshift_at_luminosity_distance(p, C.double(value), out, detail)
	})
}

// RedshiftAtDistanceModulus returns the float64 Rust result; units and domains match cosmo.RedshiftAtDistanceModulus.
func RedshiftAtDistanceModulus(c *cosmo.Cosmology[float64], value float64) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_redshift_at_distance_modulus(p, C.double(value), out, detail)
	})
}

// RedshiftAtLookbackTime returns the float64 Rust result; units and domains match cosmo.RedshiftAtLookbackTime.
func RedshiftAtLookbackTime(c *cosmo.Cosmology[float64], value float64) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_redshift_at_lookback_time(p, C.double(value), out, detail)
	})
}

// RedshiftAtAge returns the float64 Rust result; units and domains match cosmo.RedshiftAtAge.
func RedshiftAtAge(c *cosmo.Cosmology[float64], value float64) (float64, error) {
	return evaluate(params(c), func(p *C.rm_cosmo_params, out *C.double, detail *C.rm_cosmo_error_detail) C.int32_t {
		return C.rm_cosmo_redshift_at_age(p, C.double(value), out, detail)
	})
}
