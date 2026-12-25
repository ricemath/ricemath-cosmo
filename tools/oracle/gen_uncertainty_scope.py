"""Write docs/uncertainty-scope.md: which public functions take uncertain numbers, and the seams.

Run from the repository root: python3 tools/oracle/gen_uncertainty_scope.py
It reads the pinned signatures of tests/data/plain_api.txt (the function list); the seam values
come from mpmath at 50 digits. Route O only: no code of the crate is called.
"""

import re
from collections.abc import Callable
from pathlib import Path
from typing import Any

import mpmath as mp

mp.mp.dps = 50
STD = mp.mpf("1e-3")  # a typical relative std_dev of an input (0.1 %) used to judge a step
Num = Any  # mpmath numbers have no static type
Fn = Callable[[Num], Num]


def g_sinh(v: Num) -> Num:
    """Return the closed form of volume_factor in src/volume.rs for v > 0."""
    t = mp.sqrt(v)
    return 6 * (mp.sinh(t) / t - 1) / v


def g_sin(v: Num) -> Num:
    """Return the closed form of volume_factor in src/volume.rs for v < 0."""
    t = mp.sqrt(-v)
    return 6 * (mp.sin(t) / t - 1) / v


def seam_row(name: str, left: Fn, right: Fn, x0: Num) -> tuple:
    """Return the step, both slopes and the corner or jump result at one seam."""
    a, b = left(x0), right(x0)
    step = abs(a - b)
    sl, sr = mp.diff(left, x0), mp.diff(right, x0)
    kind = "corner" if step <= STD * abs(a) / 100 else "jump"
    return (name, step, sl, sr, kind)


def seams() -> list[tuple]:
    """Return the seams of src/ with the values calculated at 50 digits."""

    def series(v: Num) -> Num:
        s, term = mp.mpf(1), mp.mpf(1)
        for n in range(200):
            term = term * v / ((2 * n + 4) * (2 * n + 5))
            s += term
        return s

    tiny = mp.mpf("1e-30")
    return [
        seam_row("volume_factor v=4 (series to sinh form)", series, g_sinh, mp.mpf(4)),
        seam_row("volume_factor v=-4 (series to sin form)", series, g_sin, mp.mpf(-4)),
        seam_row(
            "transfer_eh98 x=1e-8 (1 to sin x / x)",
            lambda _x: mp.mpf(1),
            lambda x: mp.sin(x) / x,
            mp.mpf("1e-8"),
        ),
        seam_row(
            "curvature factor ok0=0 (chi to sinh(r chi)/r), chi=1, r=1e-30",
            lambda c: c,
            lambda c: mp.sinh(tiny * c) / tiny,
            mp.mpf(1),
        ),
    ]


SCALAR_Z = "z >= 0, finite"
NOTE_P = "E(z)^2 > 0 at the redshift, else NoValue"
H2 = "0.0025 <= baryon_h2 <= 0.25; 0.025 <= matter_h2; baryon_h2 <= matter_h2"
LIMITS = {
    "e_function": SCALAR_Z + "; " + NOTE_P,
    "inv_e_function": SCALAR_Z + "; " + NOTE_P,
    "hubble_parameter": SCALAR_Z + "; " + NOTE_P,
    "comoving_distance": SCALAR_Z + "; integral finite",
    "luminosity_distance": SCALAR_Z + "; integral finite",
    "angular_diameter_distance": SCALAR_Z + "; integral finite",
    "transverse_comoving_distance": SCALAR_Z + "; closed model below the antipode",
    "comoving_distance_between": "z1, z2 >= 0, finite; either order",
    "angular_diameter_distance_between": "z1, z2 >= 0, finite; either order",
    "particle_horizon": SCALAR_Z + "; integral finite",
    "sound_horizon": SCALAR_Z + "; 0 < ob0 <= om0",
    "lookback_time": SCALAR_Z,
    "age": SCALAR_Z + "; integral finite",
    "comoving_volume": SCALAR_Z + "; closed model below the antipode",
    "comoving_volume_between": "z1, z2 >= 0, finite; closed model below the antipode",
    "differential_comoving_volume": SCALAR_Z,
    "distance_modulus": "z > 0 (distance must be positive)",
    "proper_kpc_per_arcmin": SCALAR_Z,
    "comoving_kpc_per_arcmin": SCALAR_Z,
    "omega_matter": SCALAR_Z,
    "omega_dark_energy": SCALAR_Z,
    "omega_photon": SCALAR_Z,
    "omega_neutrino": SCALAR_Z,
    "omega_curvature": SCALAR_Z,
    "critical_density": SCALAR_Z,
    "dark_energy_density_scale": SCALAR_Z,
    "dark_energy_w": SCALAR_Z,
    "growth_factor": SCALAR_Z + "; Lambda model, no radiation",
    "growth_rate": SCALAR_Z + "; Lambda model, no radiation",
    "redshift_at_comoving_distance": "value > 0 and below the horizon of the model",
    "redshift_at_luminosity_distance": "value > 0 and below the horizon of the model",
    "redshift_at_distance_modulus": "finite value in the range of the model",
    "redshift_at_lookback_time": "value > 0 and below the age of the model",
    "redshift_at_age": "0 < value <= age today",
    "transfer_eh98": "k > 0; 0 < omega_b <= omega_m; h, t_cmb > 0",
    "transfer_eh98_nowiggle": "k >= 0; 0 < omega_b <= omega_m; h, t_cmb > 0",
    "power_spectrum_eh98": "k >= 0, z >= 0, finite n_s, amplitude >= 0",
    "sigma8_from_amplitude": "amplitude >= 0, finite n_s",
    "amplitude_from_sigma8": "sigma8 > 0, finite n_s",
    "recombination_redshift_hs96": H2,
    "drag_redshift_eh98": H2,
    "hubble_time": "none (model values only)",
    "hubble_distance": "none (model values only)",
}
SEAMS = {
    "luminosity_distance": "curvature sign at ok0 = 0 (analytic corner, step 0)",
    "angular_diameter_distance": "curvature sign at ok0 = 0 (analytic corner, step 0)",
    "comoving_volume": "volume_factor |v| = 4 (series to closed form); curvature sign at ok0 = 0",
    "comoving_volume_between": "volume_factor |v| = 4; curvature sign at ok0 = 0",
    "differential_comoving_volume": "curvature sign at ok0 = 0",
    "transverse_comoving_distance": "curvature sign at ok0 = 0 (sinh, linear, sin)",
    "comoving_distance_between": "curvature sign at ok0 = 0",
    "angular_diameter_distance_between": "curvature sign at ok0 = 0",
    "transfer_eh98": "sinc at x = 1e-8 (series to sin x / x)",
    "transfer_eh98_nowiggle": "sinc at x = 1e-8 is not used",
    "sound_horizon": "ogamma0 = 0 regime; ob0 = om0 edge",
    "power_spectrum_eh98": "k = 0 regime; integration pieces",
    "sigma8_from_amplitude": "integration pieces at x = 0.5",
    "amplitude_from_sigma8": "integration pieces at x = 0.5",
}
READS = "helper: reads a model field"
OUT = {
    "new": "helper: builds a value, takes no uncertain number",
    "flat": "helper: builds a model; its inputs are in scope through the functions that use them",
    "h0": READS,
    "om0": READS,
    "ode0": READS,
    "ogamma0": READS,
    "onu0": READS,
    "or0": READS,
    "ok0": READS,
    "dark_energy": "helper: returns an enum, not a number",
    "radiation": "helper: returns a record of model settings",
    "is_flat": "exact: returns a bool",
}


def main() -> None:
    """Write the table."""
    root = Path(__file__).resolve().parents[2]
    names: list[str] = []
    for line in (root / "tests/data/plain_api.txt").read_text().splitlines():
        m = re.match(r"sig src/(\w+)\.rs pub (?:const )?fn (\w+)", line)
        if m and (m.group(2) not in names):
            names.append(m.group(2))
    out = [
        "# Which functions take uncertain numbers",
        "",
        (
            "Written by `tools/oracle/gen_uncertainty_scope.py`; do not edit by hand. The list of "
            "functions is the list"
        ),
        (
            "pinned in `tests/data/plain_api.txt`; `tests/uncertainty_scope_doc.rs` checks that "
            "every public function"
        ),
        "of `src/` is a row of this table.",
        "",
        (
            "Ada: every function that has a `_u` or `_propagate` form below has a measured form in "
            "the `Ricemath_Cosmo.Uncertain_*` units of `ada/`; `tests/ada_uncertain_coverage.rs` "
            "checks this against the C header."
        ),
        "",
        (
            "In scope: a function that takes real numbers (f64 or f32) and returns a number. Not "
            "in scope: exact and"
        ),
        (
            "integer functions, functions that take arrays or callbacks (the `batch` and `simd` "
            "modules), and helpers."
        ),
        (
            "A seam is a place where the formula, a clamp or a regime changes. Rule: the result is"
            " a corner when the"
        ),
        (
            "step is at most 1 % of the std_dev the caller can expect, else a jump. The typical "
            "std_dev used here is"
        ),
        "0.1 % of the value.",
        "",
        "| function | scope | input limits | seams |",
        "|---|---|---|---|",
    ]
    none_found = "none found in src/ (smooth formula or integral)"
    for n in names:
        if n in LIMITS:
            out.append(f"| `{n}` | in scope | {LIMITS[n]} | {SEAMS.get(n, none_found)} |")
        else:
            out.append(f"| `{n}` | not in scope | {OUT.get(n, 'helper')} | none |")
    for module in (
        "density",
        "distance",
        "hubble",
        "inverse",
        "recombination",
        "scale",
        "time",
        "inverse_time",
        "transfer_eh98",
        "transverse",
        "volume",
    ):
        source = (root / "src" / f"{module}.rs").read_text()
        for name in re.findall(r"^pub fn (\w+_(?:u|propagate))<", source, re.MULTILINE):
            base = name.removesuffix("_propagate").removesuffix("_u")
            limits = LIMITS[base]
            seam = SEAMS.get(base, none_found)
            out.append(f"| `{name}` | in scope | {limits}; checked uncertainties | {seam} |")
    out += [
        "",
        "## Seams, calculated with mpmath at 50 digits",
        "",
        "| seam | step of the value | slope left | slope right | result |",
        "|---|---:|---:|---:|---|",
    ]
    for name, step, sl, sr, kind in seams():
        out.append(
            f"| {name} | {mp.nstr(step, 6)} | {mp.nstr(sl, 8)} | {mp.nstr(sr, 8)} | {kind} |"
        )
    out += [
        "",
        (
            "The domain edges of the limits column (for example `z = 0` for `distance_modulus`) "
            "are errors, not seams:"
        ),
        (
            "the function returns no value there. The curvature sign at `ok0 = 0` changes the "
            "formula but not the value"
        ),
        "or the slope, so it is a corner of step 0.",
        "",
    ]
    (root / "docs/uncertainty-scope.md").write_text("\n".join(out))


if __name__ == "__main__":
    main()
