"""Write the settings sections of docs/c-api.md: run each C example and put its output after it.

Usage: python3 -I tools/capi_docs/gen_settings_sections.py <repo> <static-library>
Prints the sections on stdout. Standard library only.
"""

import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

PRE = (
    '#include <stdio.h>\n#include <stdlib.h>\n#include <string.h>\n#include "ricemath_cosmo.h"\n'
    "static void check(int32_t s) { if (s != RM_COSMO_OK) { exit(EXIT_FAILURE); } }\nint "
    "main(void)\n{\n"
)
B = "uint64_t b[256];\ncheck(rm_cosmo_settings_default(b));\n"
D = "rm_cosmo_error_detail *detail"
DET = (
    "`detail`",
    "`rm_cosmo_error_detail *`",
    "none",
    "where the error detail goes. May be null",
    ("valid and writable, or NULL"),
)
SET = (
    "`settings`",
    "`void *`",
    "none",
    "the settings block. Not null",
    ("written by `rm_cosmo_settings_default`, aligned"),
)


def OUT(t: str, what: str) -> tuple[str, ...]:
    """Return the table row of the `out` argument."""
    return ("`out`", f"`{t} *`", "see Result", f"{what}. Not null", "valid and writable")


KEY = (
    "`key`",
    "`const char *`",
    "text",
    "the key, or the key with `_sd`. Not null",
    ("a key of the settings"),
)
Z = ("`z`", "`double`", "none", "the redshift", "at least 0")
NULLERR = "- status `RM_COSMO_NULL_POINTER`: a pointer that must not be null is null."
BADERR = (
    "- status `RM_COSMO_INVALID_INPUT`: the key is unknown or the number is outside its "
    "range. The detail has the line (`index`) and the byte range (`expected`, `found`) of a "
    "config text; nothing changes."
)


def sig(name: str, params: str) -> str:
    """Return the C declaration of one function."""
    return f"int32_t rm_cosmo_{name}({params});"


F = []  # (name, plain, params, rows, result, errors, example, method)


def add(*a: object) -> None:
    """Add one function to the list."""
    F.append(a)


add(
    "settings_size",
    "Gives the size in bytes of the settings block.",
    "void",
    [],
    ("The size, as a `size_t`. The function has the return type `size_t`."),
    [],
    'printf("%d\\n", rm_cosmo_settings_size() <= sizeof b);',
    ("It gives the size of the Rust settings record."),
    ("uint64_t b[256];\n"),
)
add(
    "settings_align",
    "Gives the alignment in bytes of the settings block.",
    "void",
    [],
    ("The alignment, as a `size_t`."),
    [],
    'printf("%d\\n", rm_cosmo_settings_align() <= 8);',
    ("It gives the alignment of the Rust settings record."),
    "",
)
add(
    "settings_default",
    "Writes the default settings into a block of the caller.",
    "void *settings",
    [SET],
    ("The block holds the default settings, with the cited defaults of the Rust crate."),
    [NULLERR],
    (
        'double h0;\ncheck(rm_cosmo_settings_get(b, "parameters.h0", &h0, '
        'NULL));\nprintf("%.15g\\n", '
        "h0);"
    ),
    "It writes `Settings::DEFAULT` into the block.",
    B[:0] + ("uint64_t b[256];\ncheck(rm_cosmo_settings_default(b));\n"),
)
add(
    "settings_get",
    "Reads one number of the settings.",
    f"void *settings, const char *key, double *out, {D}",
    [SET, KEY, OUT(("double"), ("where the number goes")), DET],
    ("The value, or the standard deviation for a key with `_sd`, in the unit of the key."),
    [BADERR, NULLERR],
    'double w0;\ncheck(rm_cosmo_settings_get(b, "w0", &w0, NULL));\nprintf("%.15g\\n", w0);',
    ("It calls `Settings::get`."),
    B,
)
add(
    "settings_set",
    ("Sets one number of the settings. A key with `_sd` sets the standard deviation."),
    f"void *settings, const char *key, double value, {D}",
    [
        SET,
        KEY,
        (
            ("`value`"),
            ("`double`"),
            ("the unit of the key"),
            ("the new number"),
            ("inside the range of the key"),
        ),
        DET,
    ],
    ("The number is set."),
    [BADERR, NULLERR],
    (
        'double w0;\ncheck(rm_cosmo_settings_set(b, "w0", -0.9, '
        'NULL));\ncheck(rm_cosmo_settings_get(b, "w0", &w0, NULL));\nprintf("%.15g\\n", w0);'
    ),
    ("It calls `Settings::set`."),
    B,
)
add(
    "settings_set_with_sd",
    ("Sets one number and its standard deviation. Nothing changes on an error."),
    f"void *settings, const char *key, double value, double std_dev, {D}",
    [
        SET,
        KEY,
        (
            ("`value`"),
            ("`double`"),
            ("the unit of the key"),
            ("the new number"),
            ("inside the range of the key"),
        ),
        (
            ("`std_dev`"),
            ("`double`"),
            ("the unit of the key"),
            ("the new standard deviation"),
            ("at least 0"),
        ),
        DET,
    ],
    ("The number and its standard deviation are set."),
    [BADERR, NULLERR],
    (
        'double sd;\ncheck(rm_cosmo_settings_set_with_sd(b, "parameters.h0", 68.0, 0.5, '
        'NULL));\ncheck(rm_cosmo_settings_get(b, "parameters.h0_sd", &sd, '
        'NULL));\nprintf("%.15g\\n", '
        "sd);"
    ),
    "It calls `Settings::set` for the key and for the key with `_sd`, on a copy.",
    B,
)
add(
    "settings_set_named",
    "Sets a set or a choice of the settings by its name.",
    f"void *settings, const char *key, const char *name, {D}",
    [
        SET,
        KEY,
        (
            ("`name`"),
            ("`const char *`"),
            ("text"),
            ("the name of the set or the choice. Not null"),
            ("a known name"),
        ),
        DET,
    ],
    ("The set or the choice is set."),
    [BADERR, NULLERR],
    (
        'double om0;\ncheck(rm_cosmo_settings_set_named(b, "parameters", '
        '"planck2018_ttteee_lowe_lensing_bao", NULL));\ncheck(rm_cosmo_settings_get(b, '
        '"parameters.om0", &om0, NULL));\nprintf("%.15g\\n", om0);'
    ),
    ("It calls `Settings::set_named`."),
    B,
)
TXT = ("`text`", "`const char *`", "text", "the config text. Not null", "zero-terminated UTF-8")
APP = (
    "`applied`",
    "`size_t *`",
    "none",
    "where the number of lines applied goes. May be null",
    ("valid and writable, or NULL"),
)
add(
    "settings_apply_yaml",
    ("Applies the text of a `.yml` file. C reads no file: the caller gives the text."),
    f"void *settings, const char *text, size_t *applied, {D}",
    [SET, TXT, APP, DET],
    ("The settings have the values of the text; `applied` has the number of lines."),
    [BADERR, NULLERR],
    (
        'size_t n;\ncheck(rm_cosmo_settings_apply_yaml(b, "cosmo:\\n  parameters.h0: 70\\n  w0: '
        '-0.9\\n", &n, NULL));\nprintf("%zu\\n", n);'
    ),
    "It calls `Settings::apply_yaml`.",
    B,
)
add(
    "settings_apply_env_text",
    ("Applies the text of a `.env` file. A name without the prefix `RICEMATH_COSMO_` is ignored."),
    f"void *settings, const char *text, size_t *applied, {D}",
    [SET, TXT, APP, DET],
    ("The settings have the values of the text; `applied` has the number of lines."),
    [BADERR, NULLERR],
    (
        "size_t n;\ncheck(rm_cosmo_settings_apply_env_text(b, "
        '"RICEMATH_COSMO_W0=-0.9\\nOTHER=1\\n", '
        '&n, NULL));\nprintf("%zu\\n", n);'
    ),
    "It calls `Settings::apply_env_text`.",
    B,
)
add(
    "settings_apply_env_var",
    "Applies one environment variable that the caller read.",
    f"void *settings, const char *name, const char *value, int32_t *applied, {D}",
    [
        SET,
        (
            ("`name`"),
            ("`const char *`"),
            ("text"),
            ("the name of the variable. Not null"),
            ("zero-terminated UTF-8"),
        ),
        (
            ("`value`"),
            ("`const char *`"),
            ("text"),
            ("the value. Not null"),
            ("zero-terminated UTF-8"),
        ),
        (
            ("`applied`"),
            ("`int32_t *`"),
            ("none"),
            ("1 when the name has the prefix, else 0. May be null"),
            ("valid and writable, or NULL"),
        ),
        DET,
    ],
    ("The settings have the value when `applied` is 1."),
    [BADERR, NULLERR],
    (
        "int32_t used;\ncheck(rm_cosmo_settings_apply_env_var(b, "
        '"RICEMATH_COSMO_HALO_OVERDENSITY", '
        '"500", &used, NULL));\nprintf("%d\\n", used);'
    ),
    "It calls `Settings::apply_env_var`.",
    B,
)
add(
    "settings_yaml",
    "Writes the settings as `.yml` text into a buffer of the caller.",
    f"void *settings, char *buffer, size_t capacity, size_t *needed, {D}",
    [
        SET,
        (
            ("`buffer`"),
            ("`char *`"),
            ("text"),
            ("where the text goes. Null only with capacity 0"),
            ("valid for `capacity` bytes"),
        ),
        (("`capacity`"), ("`size_t`"), ("bytes"), ("the size of the buffer"), ("any")),
        (
            ("`needed`"),
            ("`size_t *`"),
            ("bytes"),
            ("the length of the whole text without the zero. May be null"),
            ("valid and writable, or NULL"),
        ),
        DET,
    ],
    ("The text, zero-terminated."),
    [
        (
            "-"
            " "
            "s"
            "t"
            "a"
            "t"
            "u"
            "s"
            " "
            "`"
            "R"
            "M"
            "_"
            "C"
            "O"
            "S"
            "M"
            "O"
            "_"
            "I"
            "N"
            "V"
            "A"
            "L"
            "I"
            "D"
            "_"
            "I"
            "N"
            "P"
            "U"
            "T"
            "`"
            ":"
            " "
            "t"
            "h"
            "e"
            " "
            "b"
            "u"
            "f"
            "f"
            "e"
            "r"
            " "
            "i"
            "s"
            " "
            "t"
            "o"
            "o"
            " "
            "s"
            "m"
            "a"
            "l"
            "l"
            ";"
            " "
            "i"
            "t"
            " "
            "h"
            "a"
            "s"
            " "
            "t"
            "h"
            "e"
            " "
            "c"
            "u"
            "t"
            " "
            "t"
            "e"
            "x"
            "t"
            " "
            "a"
            "n"
            "d"
            " "
            "`"
            "n"
            "e"
            "e"
            "d"
            "e"
            "d"
            "`"
            " "
            "h"
            "a"
            "s"
            " "
            "t"
            "h"
            "e"
            " "
            "s"
            "i"
            "z"
            "e"
            " "
            "t"
            "o"
            " "
            "u"
            "s"
            "e"
            "."
        ),
        NULLERR,
    ],
    (
        "char t[8192];\nsize_t n;\ncheck(rm_cosmo_settings_yaml(b, t, sizeof t, &n, "
        'NULL));\nprintf("%d\\n", t[0] != 0 && n > 6);'
    ),
    "It writes `Settings::yaml`.",
    B,
)
add(
    "settings_fingerprint",
    "Gives the 64-bit fingerprint of the settings.",
    f"void *settings, uint64_t *out, {D}",
    [SET, OUT(("uint64_t"), ("where the number goes")), DET],
    ("The FNV-1a hash of the `.yml` text of the settings."),
    [NULLERR],
    (
        "uint64_t f1, f2;\ncheck(rm_cosmo_settings_fingerprint(b, &f1, "
        'NULL));\ncheck(rm_cosmo_settings_set(b, "w0", -0.9, '
        'NULL));\ncheck(rm_cosmo_settings_fingerprint(b, &f2, NULL));\nprintf("%d\\n", f1 != f2);'
    ),
    ("It calls `Settings::fingerprint`."),
    B,
)
add(
    "settings_validate",
    "Checks each number of the settings against the range of its key.",
    f"void *settings, {D}",
    [SET, DET],
    ("Status 0 when each number is allowed."),
    [BADERR, NULLERR],
    'printf("%d\\n", (int)rm_cosmo_settings_validate(b, NULL));',
    "It calls `Settings::validate`.",
    B,
)
add(
    "settings_info_count",
    "Gives the number of keys that `rm_cosmo_settings_info` documents.",
    ("void"),
    [],
    ("The number, as a `size_t`."),
    [],
    'printf("%d\\n", rm_cosmo_settings_info_count() > 10);',
    "It counts `Settings::info`.",
    "",
)
add(
    "settings_info",
    ("Reads the documentation of one key: unit, citation, locator, limits and default."),
    f"size_t index, rm_cosmo_key_info *out, {D}",
    [
        ("`index`", ("`size_t`"), ("none"), ("the number of the key"), ("below the count")),
        OUT(("rm_cosmo_key_info"), ("where the record goes")),
        DET,
    ],
    ("The record, with zero-terminated text fields."),
    [("- status `RM_COSMO_INVALID_INPUT`: the index is out of range."), NULLERR],
    (
        'rm_cosmo_key_info k;\ncheck(rm_cosmo_settings_info(0, &k, NULL));\nprintf("%d\\n", '
        "k.key[0] "
        "!= 0 && k.citation[0] != 0);"
    ),
    "It reads the entry of `Settings::info`.",
    "",
)
add(
    "settings_cosmology",
    "Builds the parameter record of the flat model of the settings.",
    f"void *settings, rm_cosmo_params *out, {D}",
    [SET, OUT(("rm_cosmo_params"), ("where the record goes")), DET],
    ("A model record that the other functions take as `params`."),
    [
        ("- status `RM_COSMO_NO_VALUE`: the set has no `t_cmb0` or `n_eff` and radiation is on."),
        NULLERR,
    ],
    (
        'rm_cosmo_params q;\ncheck(rm_cosmo_settings_cosmology(b, &q, NULL));\nprintf("%.15g '
        '%.15g\\n", q.h0, q.om0);'
    ),
    "It calls `settings::cosmology` and copies the numbers.",
    B,
)
for n, w in (
    ("comoving_distance", "the comoving distance in Mpc"),
    ("luminosity_distance", ("the luminosity distance in Mpc")),
    (("angular_diameter_distance"), ("the angular diameter distance in Mpc")),
    (("distance_modulus"), ("the distance modulus in mag")),
    (("lookback_time"), ("the lookback time in Gyr")),
    (("age"), ("the age in Gyr")),
    (("proper_kpc_per_arcsec"), ("the proper size of one arcsecond in kpc")),
):
    add(
        f"settings_{n}",
        f"Gives {w} for the model of the settings.",
        f"void *settings, double z, double *out, {D}",
        [SET, Z, OUT(("double"), ("where the value goes")), DET],
        f"{w[0].upper() + w[1:]}.",
        [("- status `RM_COSMO_INVALID_INPUT`: `z` is not allowed."), NULLERR],
        f'double v;\ncheck(rm_cosmo_settings_{n}(b, 1.0, &v, NULL));\nprintf("%.6g\\n", v);',
        f"It calls `settings::{n}_with`.",
        B,
    )
for n, a, b2, w in (
    ("luminosity_erg_s", "z", "flux", ("the luminosity in erg/s of a flux in erg/s/cm^2")),
    ("halo_radius_kpc", "z", ("mass_msun"), ("the halo radius in kpc")),
    (("halo_mass_msun"), "z", ("radius_kpc"), ("the halo mass in Msun")),
    (("halo_concentration"), ("mass_msun"), "z", ("the halo concentration")),
    (("halo_multiplicity"), ("sigma"), "z", ("the halo multiplicity function")),
):
    add(
        f"settings_{n}",
        f"Gives {w} for the settings.",
        f"void *settings, double x, double y, double *out, {D}",
        [
            SET,
            (
                ("`x`"),
                ("`double`"),
                ("see the function"),
                f"the number `{a}`",
                ("allowed by the function"),
            ),
            (
                ("`y`"),
                ("`double`"),
                ("see the function"),
                f"the number `{b2}`",
                ("allowed by the function"),
            ),
            OUT(("double"), ("where the value goes")),
            DET,
        ],
        f"{w[0].upper() + w[1:]}.",
        [("- status `RM_COSMO_INVALID_INPUT`: an input is not allowed."), NULLERR],
        {
            "luminosity_erg_s": (
                "double v;\ncheck(rm_cosmo_settings_luminosity_erg_s(b, 1.0, 1e-13, "
                '&v, NULL));\nprintf("%.6g\\n", v);'
            ),
            "halo_radius_kpc": (
                "double v;\ncheck(rm_cosmo_settings_halo_radius_kpc(b, 0.0, 1e12, &v, "
                'NULL));\nprintf("%.6g\\n", v);'
            ),
            "halo_mass_msun": (
                "double v;\ncheck(rm_cosmo_settings_halo_mass_msun(b, 0.0, 200.0, &v, "
                'NULL));\nprintf("%.6g\\n", v);'
            ),
            "halo_concentration": (
                "double v;\ncheck(rm_cosmo_settings_halo_concentration(b, 1e12, "
                '0.0, &v, NULL));\nprintf("%.6g\\n", v);'
            ),
            "halo_multiplicity": (
                "double v;\ncheck(rm_cosmo_settings_halo_multiplicity(b, 0.8, 0.0, "
                '&v, NULL));\nprintf("%.6g\\n", v);'
            ),
        }[n],
        f"It calls `settings::{n}_with`.",
        B,
    )


def run(repo: str, lib: str, code: str) -> str:
    """Compile the example, run it and return its output."""
    cc = shutil.which("cc")
    if cc is None:
        sys.exit("cc is missing")
    with tempfile.TemporaryDirectory() as d:
        c = Path(d) / "a.c"
        c.write_text(PRE + "{\n" + code + "\n}\nreturn 0;\n}\n")
        command = [
            cc,
            "-std=c99",
            "-I",
            f"{repo}/capi/include",
            str(c),
            lib,
            "-ldl",
            "-lpthread",
            "-lm",
            "-o",
            f"{d}/a",
        ]
        run_command(command, capture=False)
        return run_command([f"{d}/a"], capture=True).rstrip("\n")


def run_command(command: list[str], *, capture: bool) -> str:
    """Run a resolved executable directly, optionally capturing both text streams."""
    if not capture:
        pid = os.posix_spawn(command[0], command, os.environ)
        _, status = os.waitpid(pid, 0)
        code = os.waitstatus_to_exitcode(status)
        if code:
            raise subprocess.CalledProcessError(code, command)
        return ""
    # Private files avoid blocking on a full stdout or stderr pipe.
    with tempfile.TemporaryFile(mode="w+t") as stdout, tempfile.TemporaryFile(mode="w+t") as stderr:
        pid = os.posix_spawn(
            command[0],
            command,
            os.environ,
            file_actions=[
                (os.POSIX_SPAWN_DUP2, stdout.fileno(), 1),
                (os.POSIX_SPAWN_DUP2, stderr.fileno(), 2),
            ],
        )
        _, status = os.waitpid(pid, 0)
        stdout.seek(0)
        stderr.seek(0)
        output, errors = stdout.read(), stderr.read()
    code = os.waitstatus_to_exitcode(status)
    if code:
        raise subprocess.CalledProcessError(code, command, output, errors)
    return output


def main() -> None:
    """Print the sections."""
    repo, lib = sys.argv[1], sys.argv[2]
    for name, plain, params, rows, result, errs, ex, method, pre in F:
        if name in ("settings_size", "settings_align", "settings_info_count"):
            continue
        out = [
            f"### {name} (`rm_cosmo_{name}`)\n",
            f"**In plain words:** {plain}\n",
            f"**Call:**\n\n```c\n{sig(name, params)}\n```\n",
            "**Inputs:**\n",
        ]
        if rows:
            out.append("| Name | Type | Unit | Meaning | Limits |\n| --- | --- | --- | --- | --- |")
            out.extend("| " + " | ".join(r) + " |" for r in rows)
        else:
            out.append("The function has no input.")
        out.extend(
            (
                f"\n**Result:** {result}\n",
                "**Errors:**" if errs else "**Errors:** None.",
            )
        )
        out.extend(errs)
        code = pre + ex
        text = run(repo, lib, code)
        out.extend(
            (
                f"\n**Example:**\n\n```c\n{code}\n```\n\n```text\n{text}\n```\n",
                f"**Method:** {method}\n",
            )
        )
        print("\n".join(out))


if __name__ == "__main__":
    main()
