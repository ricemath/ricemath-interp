# Releasing the Python package pyrmathinterp

The wheels workflow `.github/workflows/wheels.yml` builds the wheels and publishes them to PyPI when a
tag `py-v*` is pushed. It uses PyPI trusted publishing: there is no API token and no secret.

The first PyPI release is 0.1.1, the version of the crate. Its tag is `py-v0.1.1`.

## Steps

1. Bump `version` in `python/pyproject.toml` with the crate: the Python version follows the crate version
   in the root `Cargo.toml`, and the gate fails when they differ. The publish job fails unless it equals the
   tag without `py-v`.
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.1`. This starts the wheels workflow.
   The `publish` job runs only after every build job has passed.

A `v*` tag (the Rust release) does not start this workflow.

## Trusted publisher (set up once on PyPI)

The PyPI trusted publisher must exist before the first tag is pushed. Its fields:

- PyPI project: `pyrmathinterp`
- Owner: `ricemath`
- Repository: `ricemath-interp`
- Workflow: `wheels.yml`
- Environment: `pypi`
