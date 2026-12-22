package com.ricemath.cosmo;

/** Checked model values.
 * @param h0 Hubble constant in km/s/Mpc
 * @param om0 dimensionless density fraction
 * @param ode0 dimensionless density fraction
 * @param ogamma0 dimensionless density fraction
 * @param onu0 dimensionless density fraction
 * @param or0 dimensionless density fraction
 * @param ok0 dimensionless density fraction
 * @param flat whether curvature is exactly zero
 */
public record ModelValuesF32(float h0, float om0, float ode0, float ogamma0, float onu0, float or0, float ok0, boolean flat) { }
