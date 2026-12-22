package com.ricemath.cosmo;

/** Immutable C model parameters; validated by each native call.
 * @param h0 Hubble constant in km/s/Mpc
 * @param om0 matter density fraction
 * @param ode0 dark energy density fraction (ignored for flat models)
 * @param tCmb0 CMB temperature in K
 * @param nEff effective massless neutrino count
 * @param w0 constant w or present w0
 * @param wa evolution coefficient wa
 * @param kind 0 for flat, 1 for curved
 * @param darkEnergy 0 for Lambda, 1 for constant w, 2 for w0wa
 */
public record ParamsF32(float h0, float om0, float ode0, float tCmb0, float nEff, float w0, float wa, int kind, int darkEnergy) {
    /** Makes a flat Lambda model without radiation.
     * @param h0 Hubble constant in km/s/Mpc
     * @param om0 matter density fraction
     * @return model parameters
     */
    public static ParamsF32 flat(float h0, float om0) {
        return new ParamsF32(h0, om0, 0, 0, 0, -1, 0, 0, 0);
    }
}
