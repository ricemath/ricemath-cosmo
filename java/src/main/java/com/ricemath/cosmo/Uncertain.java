package com.ricemath.cosmo;

import java.util.List;

/** The result of a call with uncertain inputs: a value, its standard deviation, the gradient and any warnings.
 * An unavailable output has a reason, and reading its numbers throws.
 */
public final class Uncertain {
    private final String output;
    private final double value;
    private final double stdDev;
    private final double[] gradient;
    private final List<String> warnings;
    private final String reason;

    private Uncertain(String output, double value, double stdDev, double[] gradient, List<String> warnings, String reason) {
        this.output = output;
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        this.warnings = warnings;
        this.reason = reason;
    }

    /** Makes an available result.
     * @param value the plain result
     * @param stdDev the propagated standard deviation
     * @param gradient the partial derivatives, copied
     * @param warnings the warning texts, copied
     * @return the result
     */
    public static Uncertain available(double value, double stdDev, double[] gradient, List<String> warnings) {
        return new Uncertain("", value, stdDev, gradient.clone(), List.copyOf(warnings), null);
    }

    /** Makes an unavailable result.
     * @param output the name of the output
     * @param reason why it has no value
     * @return the result
     */
    public static Uncertain unavailable(String output, String reason) {
        return new Uncertain(output, Double.NaN, Double.NaN, new double[0], List.of(), reason);
    }

    /** Tells whether the output has a value.
     * @return false when the output is unavailable
     */
    public boolean isAvailable() {
        return reason == null;
    }

    private void check() {
        if (reason != null) {
            throw new CosmoException(CosmoException.Kind.UNAVAILABLE, output, reason);
        }
    }

    /** The plain result.
     * @return the value
     */
    public double value() {
        check();
        return value;
    }

    /** The propagated standard deviation.
     * @return the standard deviation
     */
    public double stdDev() {
        check();
        return stdDev;
    }

    /** The partial derivatives.
     * @return a copy of the gradient
     */
    public double[] gradient() {
        check();
        return gradient.clone();
    }

    /** The warning texts.
     * @return an unmodifiable list
     */
    public List<String> warnings() {
        check();
        return warnings;
    }

    @Override
    public String toString() {
        if (reason != null) {
            return "unavailable: " + output + ": " + reason;
        }
        String s = value + " +/- " + stdDev;
        return warnings.isEmpty() ? s : s + " (warning: " + String.join(", ", warnings) + ")";
    }
}
