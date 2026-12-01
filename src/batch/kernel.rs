//! Scalar reference kernels; callers supply equal-length slices.

use crate::Float;

pub(crate) fn scale<T: Float>(z: &[T], y: &mut [T], a: &mut [T]) {
    for ((&z, y), a) in z.iter().zip(y).zip(a) {
        *y = T::ONE + z;
        *a = T::ONE / *y;
    }
}

pub(crate) fn lambda_term<T: Float>(a: &[T], term: &mut [T]) {
    for (&a, term) in a.iter().zip(term) {
        let a2 = a * a;
        *term = a2 * a2;
    }
}

pub(crate) fn scaled_e2<T: Float>(
    or0: T,
    om0: T,
    ok0: T,
    ode0: T,
    a: &[T],
    term: &[T],
    p: &mut [T],
) {
    for ((&a, &term), p) in a.iter().zip(term).zip(p) {
        *p = or0 + a * (om0 + a * ok0);
        if ode0 != T::ZERO {
            *p = *p + ode0 * term;
        }
    }
}

pub(crate) fn e_value<T: Float>(y: &[T], p: &[T], e: &mut [T]) {
    for ((&y, &p), e) in y.iter().zip(p).zip(e) {
        *e = y * y * p.sqrt();
    }
}

pub(crate) fn inv_e_value<T: Float>(y: &[T], p: &[T], e: &mut [T]) {
    for ((&y, &p), e) in y.iter().zip(p).zip(e) {
        *e = T::ONE / (y * y * p.sqrt());
    }
}

pub(crate) fn hubble_value<T: Float>(h0: T, y: &[T], p: &[T], out: &mut [T]) {
    for ((&y, &p), out) in y.iter().zip(p).zip(out) {
        *out = h0 * (y * y * p.sqrt());
    }
}
