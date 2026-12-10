//go:build cgo

package cosmocgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_cosmo_capi.a -ldl -lpthread -lm
#include "ricemath_cosmo.h"
typedef int32_t (*model_fn)(const rm_cosmo_params *, double *, rm_cosmo_error_detail *);
typedef int32_t (*unary_fn)(const rm_cosmo_params *, double, double *, rm_cosmo_error_detail *);
typedef int32_t (*between_fn)(const rm_cosmo_params *, double, double, double *, rm_cosmo_error_detail *);
typedef void (*callback)(void);
static int32_t call(callback f, int n, const rm_cosmo_params *p, double z1, double z2, double *out, rm_cosmo_error_detail *d) {
    if (n == 0) return ((model_fn)f)(p, out, d);
    if (n == 1) return ((unary_fn)f)(p, z1, out, d);
    return ((between_fn)f)(p, z1, z2, out, d);
}
*/
import "C"

import (
	"fmt"

	cosmo "github.com/ricemath/ricemath-cosmo-rust/go"
)

type model = cosmo.Cosmology[float64]

func params(c *model) C.rm_cosmo_params {
	de, rad := c.DarkEnergy(), c.Radiation()
	p := C.rm_cosmo_params{
		h0: C.double(c.H0()), om0: C.double(c.Om0()), ode0: C.double(c.Ode0()),
		t_cmb0: C.double(rad.TCMB0), n_eff: C.double(rad.NEff),
		kind: C.RM_COSMO_KIND_CURVED,
	}
	if c.IsFlat() {
		p.kind = C.RM_COSMO_KIND_FLAT
	}
	p.dark_energy, p.w0, p.wa = C.int32_t(de.Kind), C.double(de.W0), C.double(de.Wa)
	if de.Kind == cosmo.DarkEnergyConstantW {
		p.w0 = C.double(de.W)
	}
	return p
}

// Each call owns its detail; the C library keeps no thread-local error state.
func evaluate(p C.rm_cosmo_params, z1, z2 float64, n C.int, f C.callback) (float64, error) {
	var out C.double
	var detail C.rm_cosmo_error_detail
	// The callback is a C symbol; call casts it back to its original signature.
	code := C.call(f, n, &p, C.double(z1), C.double(z2), &out, &detail)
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

func one(c *model, z float64, f C.callback) (float64, error) {
	return evaluate(params(c), z, 0, 1, f)
}

func age(p C.rm_cosmo_params, z float64) (float64, error) {
	return evaluate(p, z, 0, 1, C.callback(C.rm_cosmo_age))
}

// EFunction returns the Rust float64 result of cosmo.EFunction.
func EFunction(c *model, z float64) (float64, error) {
	return one(c, z, C.callback(C.rm_cosmo_e_function))
}

// InvEFunction returns the Rust float64 result of cosmo.InvEFunction.
func InvEFunction(c *model, z float64) (float64, error) {
	return one(c, z, C.callback(C.rm_cosmo_inv_e_function))
}

// HubbleParameter returns the Rust float64 result of cosmo.HubbleParameter.
func HubbleParameter(c *model, z float64) (float64, error) {
	return one(c, z, C.callback(C.rm_cosmo_hubble_parameter))
}

// CriticalDensity returns the Rust float64 result of cosmo.CriticalDensity.
func CriticalDensity(c *model, z float64) (float64, error) {
	return one(c, z, C.callback(C.rm_cosmo_critical_density))
}

// DarkEnergyDensityScale returns the Rust float64 result of cosmo.DarkEnergyDensityScale.
func DarkEnergyDensityScale(c *model, z float64) (float64, error) {
	return one(c, z, C.callback(C.rm_cosmo_dark_energy_density_scale))
}

// DarkEnergyW returns the Rust float64 result of cosmo.DarkEnergyW.
func DarkEnergyW(c *model, z float64) (float64, error) {
	return one(c, z, C.callback(C.rm_cosmo_dark_energy_w))
}

// OmegaCurvature returns the Rust float64 result of cosmo.OmegaCurvature.
func OmegaCurvature(c *model, z float64) (float64, error) {
	return one(c, z, C.callback(C.rm_cosmo_omega_curvature))
}

// OmegaDarkEnergy returns the Rust float64 result of cosmo.OmegaDarkEnergy.
func OmegaDarkEnergy(c *model, z float64) (float64, error) {
	return one(c, z, C.callback(C.rm_cosmo_omega_dark_energy))
}

// OmegaMatter returns the Rust float64 result of cosmo.OmegaMatter.
func OmegaMatter(c *model, z float64) (float64, error) {
	return one(c, z, C.callback(C.rm_cosmo_omega_matter))
}

// OmegaNeutrino returns the Rust float64 result of cosmo.OmegaNeutrino.
func OmegaNeutrino(c *model, z float64) (float64, error) {
	return one(c, z, C.callback(C.rm_cosmo_omega_neutrino))
}

// OmegaPhoton returns the Rust float64 result of cosmo.OmegaPhoton.
func OmegaPhoton(c *model, z float64) (float64, error) {
	return one(c, z, C.callback(C.rm_cosmo_omega_photon))
}

// AngularDiameterDistance returns the Rust float64 result of cosmo.AngularDiameterDistance.
func AngularDiameterDistance(c *model, z float64) (float64, error) {
	return one(c, z, C.callback(C.rm_cosmo_angular_diameter_distance))
}

// ComovingDistance returns the Rust float64 result of cosmo.ComovingDistance.
func ComovingDistance(c *model, z float64) (float64, error) {
	return one(c, z, C.callback(C.rm_cosmo_comoving_distance))
}

// LuminosityDistance returns the Rust float64 result of cosmo.LuminosityDistance.
func LuminosityDistance(c *model, z float64) (float64, error) {
	return one(c, z, C.callback(C.rm_cosmo_luminosity_distance))
}

// AngularDiameterDistanceBetween returns the Rust float64 result of cosmo.AngularDiameterDistanceBetween.
func AngularDiameterDistanceBetween(c *model, z1, z2 float64) (float64, error) {
	return evaluate(params(c), z1, z2, 2, C.callback(C.rm_cosmo_angular_diameter_distance_between))
}

// ComovingDistanceBetween returns the Rust float64 result of cosmo.ComovingDistanceBetween.
func ComovingDistanceBetween(c *model, z1, z2 float64) (float64, error) {
	return evaluate(params(c), z1, z2, 2, C.callback(C.rm_cosmo_comoving_distance_between))
}

// HubbleDistance returns the Rust float64 result of cosmo.HubbleDistance.
func HubbleDistance(c *model) (float64, error) {
	return evaluate(params(c), 0, 0, 0, C.callback(C.rm_cosmo_hubble_distance))
}

// TransverseComovingDistance returns the Rust float64 result of cosmo.TransverseComovingDistance.
func TransverseComovingDistance(c *model, z float64) (float64, error) {
	return one(c, z, C.callback(C.rm_cosmo_transverse_comoving_distance))
}

// Age returns the Rust float64 result of cosmo.Age.
func Age(c *model, z float64) (float64, error) { return age(params(c), z) }

// HubbleTime returns the Rust float64 result of cosmo.HubbleTime.
func HubbleTime(c *model) (float64, error) {
	return evaluate(params(c), 0, 0, 0, C.callback(C.rm_cosmo_hubble_time))
}

// LookbackTime returns the Rust float64 result of cosmo.LookbackTime.
func LookbackTime(c *model, z float64) (float64, error) {
	return one(c, z, C.callback(C.rm_cosmo_lookback_time))
}

// ComovingKpcPerArcmin returns the Rust float64 result of cosmo.ComovingKpcPerArcmin.
func ComovingKpcPerArcmin(c *model, z float64) (float64, error) {
	return one(c, z, C.callback(C.rm_cosmo_comoving_kpc_per_arcmin))
}

// DistanceModulus returns the Rust float64 result of cosmo.DistanceModulus.
func DistanceModulus(c *model, z float64) (float64, error) {
	return one(c, z, C.callback(C.rm_cosmo_distance_modulus))
}

// ProperKpcPerArcmin returns the Rust float64 result of cosmo.ProperKpcPerArcmin.
func ProperKpcPerArcmin(c *model, z float64) (float64, error) {
	return one(c, z, C.callback(C.rm_cosmo_proper_kpc_per_arcmin))
}

// ComovingVolume returns the Rust float64 result of cosmo.ComovingVolume.
func ComovingVolume(c *model, z float64) (float64, error) {
	return one(c, z, C.callback(C.rm_cosmo_comoving_volume))
}

// DifferentialComovingVolume returns the Rust float64 result of cosmo.DifferentialComovingVolume.
func DifferentialComovingVolume(c *model, z float64) (float64, error) {
	return one(c, z, C.callback(C.rm_cosmo_differential_comoving_volume))
}

// RedshiftAtComovingDistance returns the Rust float64 result of cosmo.RedshiftAtComovingDistance.
func RedshiftAtComovingDistance(c *model, value float64) (float64, error) {
	return one(c, value, C.callback(C.rm_cosmo_redshift_at_comoving_distance))
}

// RedshiftAtLuminosityDistance returns the Rust float64 result of cosmo.RedshiftAtLuminosityDistance.
func RedshiftAtLuminosityDistance(c *model, value float64) (float64, error) {
	return one(c, value, C.callback(C.rm_cosmo_redshift_at_luminosity_distance))
}

// RedshiftAtDistanceModulus returns the Rust float64 result of cosmo.RedshiftAtDistanceModulus.
func RedshiftAtDistanceModulus(c *model, value float64) (float64, error) {
	return one(c, value, C.callback(C.rm_cosmo_redshift_at_distance_modulus))
}

// RedshiftAtLookbackTime returns the Rust float64 result of cosmo.RedshiftAtLookbackTime.
func RedshiftAtLookbackTime(c *model, value float64) (float64, error) {
	return one(c, value, C.callback(C.rm_cosmo_redshift_at_lookback_time))
}

// RedshiftAtAge returns the Rust float64 result of cosmo.RedshiftAtAge.
func RedshiftAtAge(c *model, value float64) (float64, error) {
	return one(c, value, C.callback(C.rm_cosmo_redshift_at_age))
}
