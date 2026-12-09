# Python release: pyrmathcosmo on PyPI

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them on a `py-v*` tag,
using PyPI trusted publishing (no token, no secret). Nothing is uploaded by merging to `main`.

## Version

The Python version follows the crate version: `version` in `python/pyproject.toml` equals `version` in
the root `Cargo.toml`, and `tools/gate.sh` fails when they differ. The first PyPI release is `0.1.1`;
its tag is `py-v0.1.1`.

## Release steps

1. Bump `version` in `python/pyproject.toml` together with the crate version (for example `0.1.1`).
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main` (for example `py-v0.1.1`). The `publish` job checks that the
   tag matches the `version` in `python/pyproject.toml` and fails otherwise.

## One-time setup: the trusted publisher

The PyPI trusted publisher must exist before the first tag is pushed. Add it on PyPI for the project
`pyrmathcosmo` with these fields:

- PyPI project: `pyrmathcosmo`
- Owner: `ricemath`
- Repository: `ricemath-cosmo`
- Workflow: `wheels.yml`
- Environment: `pypi`
