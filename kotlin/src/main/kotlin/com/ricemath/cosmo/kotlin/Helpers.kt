// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
package com.ricemath.cosmo.kotlin

/** One result with its standard deviation, gradient and warnings. */
data class Estimate(
    /** The value of the result. */
    val value: Double,
    /** The standard deviation of the value. */
    val stdDev: Double,
    /** The partial derivatives of the value, in the order of the inputs. */
    val gradient: List<Double>,
    /** The warnings of the call, for example `near_limit`. */
    val warnings: List<String>,
)

/** Reads the fields of an uncertain result. It throws CosmoException when none is available. */
fun Uncertain.toEstimate(): Estimate =
    Estimate(value(), stdDev(), gradient().toList(), warnings().toList())

/** Returns the fields of an uncertain result, or null when the output has no valid uncertainty. */
fun Uncertain.estimateOrNull(): Estimate? = if (isAvailable) toEstimate() else null

/** Makes a value with a standard deviation; the default is an exact value. */
fun measured(value: Double, stdDev: Double = 0.0): Measured = Measured(value, stdDev)

/** Makes a flat double-precision model from the Hubble constant and the matter density. */
fun flatParams(h0: Double, om0: Double): Params = com.ricemath.cosmo.Params.flat(h0, om0)

/** Makes a flat single-precision model from the Hubble constant and the matter density. */
fun flatParamsF32(h0: Float, om0: Float): ParamsF32 = com.ricemath.cosmo.ParamsF32.flat(h0, om0)

/** Makes a double-precision model; each input after `om0` has the default of a flat model. */
fun params(
    h0: Double,
    om0: Double,
    ode0: Double = 0.0,
    tCmb0: Double = 0.0,
    nEff: Double = 0.0,
    w0: Double = -1.0,
    wa: Double = 0.0,
    kind: Int = 0,
    darkEnergy: Int = 0,
): Params = Params(h0, om0, ode0, tCmb0, nEff, w0, wa, kind, darkEnergy)
