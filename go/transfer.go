package cosmo

import "math"

// The Eisenstein and Hu (1998) transfer functions, as src/transfer_eh98.rs.

func checkTransfer[T Float](k, omegaM, omegaB, h, tCMB T, allowZero bool) error {
	if err := checkNonNegative("k", k); err != nil {
		return err
	}
	if err := checkPositive("omega_m", omegaM); err != nil {
		return err
	}
	if allowZero {
		if err := checkNonNegative("omega_b", omegaB); err != nil {
			return err
		}
	} else if err := checkPositive("omega_b", omegaB); err != nil {
		return err
	}
	if omegaB > omegaM {
		return &InvalidInputError{Name: "omega_b", Reason: "must not exceed omega_m"}
	}
	if err := checkPositive("h", h); err != nil {
		return err
	}
	return checkPositive("t_cmb", tCMB)
}

// t0Tilde is the cold dark matter part of equations 19 and 20.
func t0Tilde[T Float](q, alpha, beta T) T {
	f := fromF64[T]
	l := ln(f(math.E) + T(f(1.8)*beta*q))
	cc := f(14.2)/alpha + f(386)/(1+T(f(69.9)*powf(q, f(1.08))))
	return l / (l + T(cc*q*q))
}

// ehCDM is the cold dark matter transfer function of equations 17 to 20.
func ehCDM[T Float](q, ks, wm, fb T) T {
	f := fromF64[T]
	fc := 1 - fb
	a1 := powf(f(46.9)*wm, f(0.670)) * (1 + powf(f(32.1)*wm, f(-0.532)))
	a2 := powf(f(12.0)*wm, f(0.424)) * (1 + powf(f(45.0)*wm, f(-0.582)))
	alphaC := powf(a1, -fb) * powf(a2, -T(fb*fb*fb))
	cb1 := f(0.944) / (1 + powf(f(458)*wm, f(-0.708)))
	cb2 := powf(f(0.395)*wm, f(-0.0266))
	betaC := 1 / (1 + T(cb1*(powf(fc, cb2)-1)))
	ff := 1 / (1 + powf(ks/f(5.4), 4))
	return T(ff*t0Tilde(q, 1, betaC)) + T((1-ff)*t0Tilde(q, alphaC, betaC))
}

// TransferEH98 returns the Eisenstein-Hu transfer function with baryon wiggles at the
// wavenumber k (h/Mpc) for omegaM, omegaB, the Hubble parameter h (H0/100) and the CMB
// temperature tCMB (K). InvalidInputError names k, omega_m, omega_b (positive here and not
// above omega_m), h or t_cmb. NoValueError means a non-finite result.
func TransferEH98[T Float](k, omegaM, omegaB, h, tCMB T) (T, error) {
	if err := checkTransfer(k, omegaM, omegaB, h, tCMB, false); err != nil {
		return 0, err
	}
	f := fromF64[T]
	theta := tCMB / f(2.7)
	th2 := T(theta * theta)
	th4 := T(th2 * th2)
	wm := T(omegaM * h * h)
	wb := T(omegaB * h * h)
	fb := omegaB / omegaM
	fc := 1 - fb
	kk := k * h
	zEq := f(2.50e4) * wm / th4
	kEq := f(7.46e-2) * wm / th2
	b1 := f(0.313) * powf(wm, f(-0.419)) * (1 + T(f(0.607)*powf(wm, f(0.674))))
	b2 := f(0.238) * powf(wm, f(0.223))
	zD := f(1291) * powf(wm, f(0.251)) / (1 + T(f(0.659)*powf(wm, f(0.828)))) * (1 + T(b1*powf(wb, b2)))
	r := func(z T) T { return f(31.5) * wb / th4 * f(1000) / z }
	rD, rEq := r(zD), r(zEq)
	s := f(2) / (3 * kEq) * sqrt(6/rEq) *
		ln((sqrt(1+rD)+sqrt(rD+rEq))/(1+sqrt(rEq)))
	kSilk := f(1.6) * powf(wb, f(0.52)) * powf(wm, f(0.73)) * (1 + powf(f(10.4)*wm, f(-0.95)))
	q := kk / (f(13.41) * kEq)
	ks := kk * s
	tc := ehCDM(q, ks, wm, fb)
	y := (1 + zEq) / (1 + zD)
	sy := sqrt(1 + y)
	g := y * (T(-6*sy) + T((2+T(3*y))*ln((sy+1)/(sy-1))))
	alphaB := f(2.07) * kEq * s * powf(1+rD, f(-0.75)) * g
	betaNode := f(8.41) * powf(wm, f(0.435))
	sTilde := s / cbrt(1+powf(betaNode/ks, 3))
	betaB := f(0.5) + fb + T((3-T(2*fb))*sqrt(T(powf(f(17.2)*wm, 2))+1))
	x := kk * sTilde
	j0 := T(1)
	if x >= f(1e-8) {
		j0 = sin(x) / x
	}
	silk := exp(-powf(kk/kSilk, f(1.4)))
	tb := (t0Tilde(q, 1, 1)/(1+powf(ks/f(5.2), 2)) +
		T(alphaB/(1+powf(betaB/ks, 3))*silk)) * j0
	return value(T(fb*tb) + T(fc*tc))
}

// TransferEH98NoWiggle returns the Eisenstein-Hu zero-baryon-oscillation transfer function
// (equations 26 to 31). The inputs and errors are those of TransferEH98, except that
// omegaB may be 0.
func TransferEH98NoWiggle[T Float](k, omegaM, omegaB, h, tCMB T) (T, error) {
	if err := checkTransfer(k, omegaM, omegaB, h, tCMB, true); err != nil {
		return 0, err
	}
	f := fromF64[T]
	theta := tCMB / f(2.7)
	wm := T(omegaM * h * h)
	wb := T(omegaB * h * h)
	fb := omegaB / omegaM
	s := f(44.5) * ln(f(9.83)/wm) / sqrt(1+T(f(10)*powf(wb, f(0.75))))
	alphaG := 1 - T(f(0.328)*ln(f(431)*wm)*fb) + T(f(0.38)*ln(f(22.3)*wm)*fb*fb)
	ks := k * h * s
	gamma := omegaM * h * (alphaG + (1-alphaG)/(1+powf(f(0.43)*ks, 4)))
	q := k * T(theta*theta) / gamma
	l0 := ln(f(2*math.E) + T(f(1.8)*q))
	c0 := f(14.2) + f(731)/(1+T(f(62.5)*q))
	return value(l0 / (l0 + T(c0*q*q)))
}
