# Install pyrmathcosmo

## Install from PyPI

Run this command:

```sh
pip install pyrmathcosmo
```

The package needs Python 3.11 or later.
It has no runtime dependency.
The wheel has the tag `cp311-abi3`.
One wheel works with Python 3.11 and with later versions on the same platform.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathcosmo
```

On Windows:

```bat
py -m venv .venv
.venv\Scripts\activate
pip install pyrmathcosmo
```

## Check the install

Run this code.
It uses the example of the package README.

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
print(f"luminosity distance at z 1: {pc.luminosity_distance(model, 1.0):.6f} Mpc")
```

It prints this line:

```text
luminosity distance at z 1: 6811.538511 Mpc
```

## Build from source

Use this procedure when no wheel matches your platform.
The steps are for Linux.

1. Install Rust.
   The file `rust-toolchain.toml` names the `stable` channel.
2. Install `maturin`.
3. Build the wheel in the root folder of the repository.
   Use the command of `tools/gate.sh`:

   ```sh
   cd python
   maturin build --offline --locked --release -i python3 -o ../target/wheels
   ```

4. Install the wheel:

   ```sh
   pip install ../target/wheels/pyrmathcosmo-*.whl
   ```

The option `--offline` stops network use.
Fetch the Rust crates before you run the command.
The wheel has the compiled module `pyrmathcosmo._native_pyo3`.
It does not have a C library.

## Use your own C library

A source checkout has no compiled module.
It uses the ctypes layer with a C library that you build.
Build the C library in the root folder of the repository:

```sh
cargo build --release -p ricemath-cosmo-capi
```

The package looks for the C library in this order:

1. The file that the environment variable `RICEMATH_COSMO_LIB` names.
2. The folder `_lib/` next to `_native.py`.
3. The folder `target/release/` of the repository.

When `RICEMATH_COSMO_LIB` is set, the package tries only that file.
The file name is `libricemath_cosmo_capi.so` on Linux.
It is `libricemath_cosmo_capi.dylib` on macOS and `ricemath_cosmo_capi.dll` on Windows.

```sh
PYTHONPATH=python RICEMATH_COSMO_LIB=target/release/libricemath_cosmo_capi.so \
  python3 -c "import pyrmathcosmo"
```

## Error when no library is found

When no library loads, `import pyrmathcosmo` raises `LibraryNotFoundError`.
The message names the value of `RICEMATH_COSMO_LIB`, the wheel library and the repository library.
It has this form:

```text
Cannot load RICEMATH_COSMO_LIB=None; wheel library: <path>; repository library: <path>
```

When a library file exists but does not load, the message ends with the system errors.

## Uninstall

Run this command:

```sh
pip uninstall pyrmathcosmo
```
