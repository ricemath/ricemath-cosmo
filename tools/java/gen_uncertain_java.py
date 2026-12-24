#!/usr/bin/env python3
"""Writes the Measured overloads and the Propagate methods of java/.../Cosmo.java.

Reads the plain double methods of Cosmo.java and the _propagate declarations of
capi/include/ricemath_cosmo_uncertain.h. The block between the two marker lines is replaced on each run.
Run from the repository root: python3 tools/java/gen_uncertain_java.py
"""
import re
import sys

COSMO = "java/src/main/java/com/ricemath/cosmo/Cosmo.java"
HEADER = "capi/include/ricemath_cosmo_uncertain.h"
BEGIN = "    // BEGIN GENERATED UNCERTAIN METHODS (tools/java/gen_uncertain_java.py)\n"
END = "    // END GENERATED UNCERTAIN METHODS\n"
ANCHOR = "    /** Returns the native library version.\n"
MODEL = ["h0", "om0", "ode0", "tCmb0", "nEff", "w0", "wa"]


def snake(name):
    return re.sub(r"([A-Z])", lambda m: "_" + m.group(1).lower(), name)


def main():
    text = open(COSMO).read()
    if BEGIN in text:
        text = text[:text.index(BEGIN)] + text[text.index(END) + len(END):]
    header = open(HEADER).read()
    out = [BEGIN]
    helper = '''    private static Uncertain measured(String name, Params params, Measured... inputs) {
        int model = params == null ? 0 : 7;
        double[] value = new double[model + inputs.length];
        double[] stdDev = new double[model + inputs.length];
        if (params != null) {
            double[] fields = {params.h0(), params.om0(), params.ode0(), params.tCmb0(), params.nEff(), params.w0(), params.wa()};
            System.arraycopy(fields, 0, value, 0, 7);
        }
        for (int i = 0; i < inputs.length; i++) {
            value[model + i] = inputs[i].value();
            stdDev[model + i] = inputs[i].stdDev();
        }
        return NativeLibrary.propagate(name, params, value.length, value, stdDev, null);
    }
'''
    out.append(helper)
    pattern = re.compile(r"public static double (\w+)\((Params params)?(?:, )?((?:double \w+(?:, )?)*)\) \{")
    count = 0
    for m in pattern.finditer(text):
        java, has_params, args = m.group(1), m.group(2), m.group(3)
        c = snake(java)
        if "rm_cosmo_%s_propagate(" % c not in header:
            continue
        names = [a.split()[1] for a in args.split(", ") if a]
        model = 7 if has_params else 0
        n = model + len(names)
        p = "Params params, " if has_params else ""
        pdoc = "     * @param params model parameters\n" if has_params else ""
        if names:
            mparams = p + ", ".join("Measured " + a for a in names)
            mdoc = pdoc + "".join("     * @param %s the input with its standard deviation\n" % a for a in names)
            req = "        java.util.Objects.requireNonNull(params, \"params\");\n" if has_params else ""
            out.append(
                "    /** Same as the plain method with every real input measured; calls {@code rm_cosmo_%s_propagate}\n"
                "     * with independent inputs and exact model fields.\n%s"
                "     * @return the plain result, its standard deviation, the gradient and any warnings\n"
                "     * @throws CosmoException if the C library rejects the call\n     */\n"
                "    public static Uncertain %s(%s) {\n%s        return measured(\"%s\", %s%s);\n    }\n"
                % (c, mdoc, java, mparams, req, c, "params, " if has_params else "null, ", ", ".join(names)))
        arg_doc = "the %d numbers of the C call%s" % (n, ": the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs" if has_params else "")
        out.append(
            "    /** Calls {@code rm_cosmo_%s_propagate} with arrays and a correlation matrix.\n%s"
            "     * @param value %s\n"
            "     * @param stdDev the standard deviations in the same order, zero for an exact input\n"
            "     * @param corr the %d by %d correlation matrix in row-major order, or null for independent inputs\n"
            "     * @return the plain result, its standard deviation, the gradient and any warnings\n"
            "     * @throws CosmoException if the C library rejects the call\n"
            "     * @throws IllegalArgumentException if an array has the wrong length\n     */\n"
            "    public static Uncertain %sPropagate(%sdouble[] value, double[] stdDev, double[] corr) {\n"
            "%s        return NativeLibrary.propagate(\"%s\", %s, %d, value, stdDev, corr);\n    }\n"
            % (c, pdoc.replace("model parameters", "model parameters"), arg_doc, n, n, java, p,
               "        java.util.Objects.requireNonNull(params, \"params\");\n" if has_params else "",
               c, "params" if has_params else "null", n))
        count += 1
    out.append(END)
    block = "".join(out)
    if ANCHOR not in text:
        sys.exit("anchor missing")
    text = text.replace(ANCHOR, block + ANCHOR, 1)
    open(COSMO, "w").write(text)
    print("methods:", count)


main()
