# pyrmathcosmo

FLRW cosmology for Python: LCDM, wCDM and CPL distances, universe age, lookback time, comoving
volume, density parameters and redshift inversion in f64 and f32. The package binds the C library
of ricemath-cosmo with ctypes; the platform wheel holds that library, so it has no runtime
dependency.

```sh
pip install pyrmathcosmo
```

```python
import pyrmathcosmo

model = pyrmathcosmo.Cosmology.flat(67.5, 0.31, pyrmathcosmo.Lambda())
print(pyrmathcosmo.luminosity_distance(model, 1.0))
```

Documentation: `docs/python.md` of https://github.com/ricemath/ricemath-cosmo-rust.
Licence: MIT OR Apache-2.0.
