# pyrmathcosmo: notes for Python users

## Number types

The standard functions take Python floats and integers.
They calculate in double precision (f64) and return a Python `float`.
Other real numbers, for example `Fraction`, are also accepted.
A string or a list causes `TypeError`.
The functions with the suffix `_f32` round the inputs to single precision.
They also return a Python `float`.

```python
from fractions import Fraction
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
print(pc.age(model, 1.0))
print(pc.age(model, 1))
print(pc.age(model, Fraction(1, 1)))
print(pc.age_f32(model, 1.0))
```

## Sequences and buffers

The functions in `pyrmathcosmo` take scalar inputs only.
The compiled module `pyrmathcosmo._native_pyo3` also has batch functions, for example `age_batch`.
A batch function takes a model, the redshifts, a buffer for the values and a buffer for the status codes.
Use C-contiguous buffers: format `d` for f64, `f` for f32 and `i` for the status codes.
An `array.array`, a `memoryview` or a NumPy array works.
The output buffers must be writable.
A bad buffer raises `BufferError`, and unequal lengths raise `LengthMismatchError`.
A lane that fails gets NaN and a status code that is not zero.

```python
# not run
import array
from pyrmathcosmo import _native_pyo3 as native

model = native.Cosmology.flat(67.5, 0.31)
z = array.array("d", [0.5, 1.0, 2.0])
values = array.array("d", [0.0] * 3)
codes = array.array("i", [0] * 3)
native.age_batch(model, z, values, codes)
print(list(values), list(codes))
```

## NaN and infinity

An input that is NaN or infinite is not permitted.
The function raises `InvalidInputError`.
An input that is valid but has no result raises `NoValueError`.

```python
import math
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31)
try:
    pc.age(model, math.nan)
except pc.InvalidInputError as error:
    print(error.name, error.reason)
try:
    pc.distance_modulus(model, 0.0)
except pc.NoValueError as error:
    print(error.status_name, error.reason)
```

## Errors

`CosmoError` is the base class of the calculation errors.
It is an `Exception`.
The class depends on the error kind of the Rust core and the C status.

| Rust error | Python class | Status | `status_name` |
|---|---|---|---|
| `InvalidInput` | `InvalidInputError` | 1 | `invalid_input` |
| `NoValue` | `NoValueError` | 2 | `no_value` |
| `NoConvergence` | `NoConvergenceError` | 3 | `no_convergence` |
| any other kind | `CosmoError` | 6 in the compiled module | `unknown_error` in the compiled module |

An error has the fields `status`, `status_name`, `name` and `reason`.
`name` is the model field or the function input that failed.
A `dark_energy` input that is not `Lambda`, `ConstantW` or `W0Wa` causes `TypeError`.
`LengthMismatchError` is a `ValueError` of the compiled module.
`LibraryNotFoundError` is an `OSError`.
It is not a `CosmoError`.

```python
import pyrmathcosmo as pc

try:
    pc.Cosmology.flat(-70.0, 0.31)
except pc.InvalidInputError as error:
    print(error.status, error.status_name, error.name, error.reason)
```

## Keyword arguments and defaults

The model constructors take keyword arguments.
`dark_energy` is `Lambda()` by default.
`t_cmb0` and `n_eff` are 0.0 by default.
The functions take the model first and then `z`, `z1`, `z2` or `value`.
The names are the names in the stub files.

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(h0=67.5, om0=0.31, dark_energy=pc.ConstantW(-0.9), t_cmb0=2.725)
print(pc.hubble_parameter(model, z=1.0))
```

## Threads and the GIL

The ctypes layer releases the GIL during each call to the C library.
The C library has no state, so threads can call it at the same time.
In the compiled module, the batch functions release the GIL during the calculation.
The scalar functions of the compiled module do not release it.
`python/tests/test_threads.py` runs 500 fixture lines in 8 threads.
It compares each outcome with the serial run.

## Compiled module or ctypes layer

`import pyrmathcosmo` uses the compiled module `pyrmathcosmo._native_pyo3` when it can find it.
A source checkout has no compiled module, so it uses the ctypes layer.
The module of `Cosmology` shows the layer in use.
It is `pyrmathcosmo._native_pyo3` or `pyrmathcosmo._model`.
The public names, error classes and fields are the same for both layers.

```python
import pyrmathcosmo as pc

print(pc.Cosmology.__module__ in ("pyrmathcosmo._native_pyo3", "pyrmathcosmo._model"))
```

## Differences from the Rust API

- A Rust function returns `Result`. A Python function raises a `CosmoError`.
- The Rust functions are generic over the float type. Python has one `_f32` function for each function.
- `Cosmology.flat` and `Cosmology.curved` build a checked model. The Rust core takes a `Radiation` value.
- Python takes the radiation as the two floats `t_cmb0` and `n_eff`.
- The dark energy is `Lambda()`, `ConstantW(w)` or `W0Wa(w0, wa)`.
- Distances are in Mpc, times in Gyr and `hubble_parameter` in km/s/Mpc.
- `model_values` returns a `ModelValues` object with the fields `h0`, `om0`, `ode0`, `ogamma0`, `onu0`, `or0`, `ok0` and `flat`.
- A model is checked when it is made. A bad model raises an error at that point.

## How the source package and the free-threaded wheels are built

- The source package holds the Rust sources of the root crate, `capi/` and `python/pyo3/`, and no built file. The compiled module links the `capi` crate and keeps every C export (the list in `python/pyo3/src/keep.rs` comes from `tools/gen_keep.py`), so the ctypes layer can load the C functions from the module file.
- The free-threaded wheel is built with `--no-default-features --features free-threaded`. The module then declares `gil_used = false`, and the `abi3` feature is off because PyO3 supports the free-threaded build only from Python 3.14.
- Both are built by the jobs `sdist` and `freethreaded` of `wheels.yml`. Their artifacts have names that start with `extra-`, so the job `publish` does not take them.
