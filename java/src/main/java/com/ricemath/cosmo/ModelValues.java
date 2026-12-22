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
public record ModelValues(double h0, double om0, double ode0, double ogamma0, double onu0, double or0, double ok0, boolean flat) { }
