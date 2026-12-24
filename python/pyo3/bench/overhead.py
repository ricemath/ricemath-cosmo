"""Measure call overhead for ctypes and pyo3; batch timings are per redshift."""

import argparse
import array
import platform
import sys
import timeit
from collections.abc import Callable
from functools import partial
from statistics import median

import pyrmathcosmo as rc
from pyrmathcosmo import _native_pyo3 as rp  # pyright: ignore[reportMissingModuleSource]


def nanoseconds(call: Callable[[], object], number: int, lanes: int = 1) -> float:
    """Return the median of five repeats, in nanoseconds per call or batch lane."""
    return median(timeit.repeat(call, number=number, repeat=5)) * 1e9 / (number * lanes)


def main() -> None:
    """Print scalar comparisons and a batch-versus-loop comparison."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--quick", action="store_true", help="use short smoke-test repeats"
    )
    quick = parser.parse_args().quick
    models = [
        package.Cosmology.flat(67.66, 0.3111, t_cmb0=2.7255, n_eff=3.046)
        for package in (rc, rp)
    ]
    print("| function | ctypes ns/call | pyo3 ns/call | ratio |")
    print("| --- | ---: | ---: | ---: |")
    for name in ("e_function", "luminosity_distance", "redshift_at_age"):
        argument = rp.age(models[1], 1) if name == "redshift_at_age" else 1.0
        timings = []
        for package, model in zip((rc, rp), models, strict=True):
            function = getattr(package, name)
            timings.append(
                nanoseconds(partial(function, model, argument), 2 if quick else 2000)
            )
        left, right = timings
        print(f"| {name} | {left:.2f} | {right:.2f} | {left / right:.2f} |")
    z = array.array("d", (index / 1000 for index in range(10_000)))
    values, codes = array.array("d", [0] * len(z)), array.array("i", [0] * len(z))
    model = models[1]
    number = 1 if quick else 100
    loop = nanoseconds(
        lambda: [rp.inv_e_function(model, value) for value in z], number, len(z)
    )
    batch = nanoseconds(
        lambda: rp.inv_e_function_batch(model, z, values, codes), number, len(z)
    )
    print(
        f"| inv_e_function_batch (10 000) | {loop:.2f} | {batch:.2f} | {loop / batch:.2f} |"
    )
    print(
        "Batch row: first timing is a pyo3 scalar Python loop; both timings are per redshift."
    )
    print(
        f"Machine: {platform.machine()}, Python {sys.version.split()[0]}, {rp.batch_kernel()}"
    )


if __name__ == "__main__":
    main()
