"""The example of docs/python.md. A test compares its output with the document."""

import sys

import pyrmathcosmo as rc


def write(text: str) -> None:
    """Write one output line."""
    sys.stdout.write(text + "\n")


def main() -> None:
    """Compute a few values and show two error classes."""
    model = rc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
    write(f"luminosity distance at z 1: {rc.luminosity_distance(model, 1.0):.15g} Mpc")
    write(f"age at z 1: {rc.age(model, 1.0):.15g} Gyr")
    write(
        f"f32 luminosity distance at z 1: {rc.luminosity_distance_f32(model, 1.0):.9g} Mpc"
    )
    write(f"f32 age at z 1: {rc.age_f32(model, 1.0):.9g} Gyr")
    write(f"redshift at age 5 Gyr: {rc.redshift_at_age(model, 5.0):.15g}")
    try:
        rc.Cosmology.flat(-70.0, 0.31)
    except rc.InvalidInputError as error:
        write(
            f"bad model: status {error.status} ({error.status_name}) "
            f"name {error.name}: {error.reason}"
        )
    try:
        rc.distance_modulus(model, 0.0)
    except rc.NoValueError as error:
        write(
            f"distance modulus at z 0: status {error.status} ({error.status_name}): {error.reason}"
        )


main()
