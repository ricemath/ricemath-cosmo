package com.ricemath.cosmo;

/** A nominal value and a checked standard uncertainty, in the same unit.
 * @param value the nominal value
 * @param stdDev the standard uncertainty, zero for an exact input
 */
public record Measured(double value, double stdDev) {
    /** Checks the standard deviation.
     * @throws CosmoException of kind BAD_STD_DEV with field std_dev when it is negative, infinite or NaN
     */
    public Measured {
        if (!Double.isFinite(stdDev) || stdDev < 0) {
            throw new CosmoException(CosmoException.Kind.BAD_STD_DEV, "std_dev", "std_dev is negative, infinite or NaN");
        }
    }

    /** Makes an input with no uncertainty.
     * @param x the value
     * @return a measured input with a standard deviation of zero
     */
    public static Measured exact(double x) {
        return new Measured(x, 0.0);
    }
}
