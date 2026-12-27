"""Writes the Measured overloads and the Propagate methods of java/.../Cosmo.java.

Reads the plain double methods of Cosmo.java and the _propagate declarations of
capi/include/ricemath_cosmo_uncertain.h. The block between the two marker lines is
replaced on each run.
Run from the repository root: python3 tools/java/gen_uncertain_java.py
"""

import re
import sys
from pathlib import Path

COSMO = "java/src/main/java/com/ricemath/cosmo/Cosmo.java"
HEADER = "capi/include/ricemath_cosmo_uncertain.h"
BEGIN = "    // BEGIN GENERATED UNCERTAIN METHODS (tools/java/gen_uncertain_java.py)\n"
END = "    // END GENERATED UNCERTAIN METHODS\n"
ANCHOR = "    /** Returns the native library version.\n"


def snake(name: str) -> str:
    """Return the snake_case form of a camelCase name."""
    return re.sub(r"([A-Z])", lambda m: "_" + m.group(1).lower(), name)


def main() -> None:
    """Write the Java measured wrappers into the source file."""
    text = Path(COSMO).read_text()
    if BEGIN in text:
        text = text[: text.index(BEGIN)] + text[text.index(END) + len(END) :]
    header = Path(HEADER).read_text()
    out = [BEGIN]
    helper = (
        "    private static Uncertain measured(String name, Params "
        "params, Measured... inputs) {\n"
        "        int model = params == null ? 0 : 7;\n"
        "        double[] value = new double[model + inputs.length];\n"
        "        double[] stdDev = new double[model + inputs.length];\n"
        "        if (params != null) {\n"
        "            double[] fields = {params.h0(), params.om0(), "
        "params.ode0(), params.tCmb0(), params.nEff(), params.w0(), "
        "params.wa()};\n"
        "            System.arraycopy(fields, 0, value, 0, 7);\n"
        "        }\n"
        "        for (int i = 0; i < inputs.length; i++) {\n"
        "            value[model + i] = inputs[i].value();\n"
        "            stdDev[model + i] = inputs[i].stdDev();\n"
        "        }\n"
        "        return NativeLibrary.propagate(name, params, "
        "value.length, value, stdDev, null);\n"
        "    }\n"
    )
    out.append(helper)
    pattern = re.compile(
        r"public static double (\w+)\((Params params)?(?:, )?((?:double \w+(?:, )?)*)\) \{"
    )
    count = 0
    for m in pattern.finditer(text):
        java, has_params, args = m.group(1), m.group(2), m.group(3)
        c = snake(java)
        if f"rm_cosmo_{c}_propagate(" not in header:
            continue
        names = [a.split()[1] for a in args.split(", ") if a]
        model = 7 if has_params else 0
        n = model + len(names)
        p = "Params params, " if has_params else ""
        pdoc = "     * @param params model parameters\n" if has_params else ""
        req = '        java.util.Objects.requireNonNull(params, "params");\n' if has_params else ""
        if names:
            mparams = p + ", ".join("Measured " + a for a in names)
            mdoc = pdoc + "".join(
                f"     * @param {a} the input with its standard deviation\n" for a in names
            )
            first = "params, " if has_params else "null, "
            out.append(
                f"    /** Same as the plain method with every real input measured; "
                f"calls {{@code rm_cosmo_{c}_propagate}}\n"
                f"     * with independent inputs and exact model fields.\n{mdoc}"
                "     * @return the plain result, its standard deviation, the gradient "
                "and any warnings\n"
                "     * @throws CosmoException if the C library rejects the call\n     */\n"
                f"    public static Uncertain {java}({mparams}) {{\n{req}"
                f'        return measured("{c}", {first}{", ".join(names)});\n    }}\n'
            )
        extra = (
            ": the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs"
            if has_params
            else ""
        )
        arg_doc = f"the {n} numbers of the C call{extra}"
        target = "params" if has_params else "null"
        out.append(
            f"    /** Calls {{@code rm_cosmo_{c}_propagate}} with arrays and a "
            f"correlation matrix.\n{pdoc}"
            f"     * @param value {arg_doc}\n"
            "     * @param stdDev the standard deviations in the same order, zero "
            "for an exact input\n"
            f"     * @param corr the {n} by {n} correlation matrix in row-major "
            f"order, or null for independent inputs\n"
            "     * @return the plain result, its standard deviation, the gradient "
            "and any warnings\n"
            "     * @throws CosmoException if the C library rejects the call\n"
            "     * @throws IllegalArgumentException if an array has the wrong length\n     */\n"
            f"    public static Uncertain {java}Propagate({p}double[] value, "
            f"double[] stdDev, double[] corr) {{\n"
            f'{req}        return NativeLibrary.propagate("{c}", {target}, {n}, '
            f"value, stdDev, corr);\n    }}\n"
        )
        count += 1
    out.append(END)
    block = "".join(out)
    if ANCHOR not in text:
        sys.exit("anchor missing")
    text = text.replace(ANCHOR, block + ANCHOR, 1)
    Path(COSMO).write_text(text)
    print("methods:", count)


main()
