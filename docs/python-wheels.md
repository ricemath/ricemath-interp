# pyrmathinterp wheels

## Platforms

The workflow [wheels.yml](../.github/workflows/wheels.yml) builds these wheels.

| Operating system | CPU | Wheel platform tag | ABI tag | Test of the installed wheel |
|---|---|---|---|---|
| Linux (glibc) | x86_64 | `manylinux*_x86_64` | `cp311-abi3` | yes |
| Linux (musl) | x86_64 | `musllinux_1_2_x86_64` | `cp311-abi3` | no |
| Linux (glibc) | aarch64 | `manylinux*_aarch64` | `cp311-abi3` | yes |
| Linux (musl) | aarch64 | `musllinux_1_2_aarch64` | `cp311-abi3` | no |
| macOS | x86_64 | `macosx_*_x86_64` | `cp311-abi3` | yes |
| macOS | arm64 | `macosx_*_arm64` | `cp311-abi3` | yes |
| Windows | amd64 | `win_amd64` | `cp311-abi3` | yes |

The `*` shows a version that the build tool selects.
The workflow sets `manylinux: auto` for glibc, so it names no minimum glibc version.
It names no minimum macOS version.
The musl wheels use the `musllinux_1_2` policy.

## Contents of a wheel

- The compiled pyo3 module `pyrmathinterp._native_pyo3`.
- The Python files of the package, which include the ctypes layer.
- The marker file `py.typed`.
- The type stub `__init__.pyi`.

A wheel does not contain the C library.

## Runtime dependencies

The package has no runtime dependency.

## Source distribution

The workflow builds no source distribution.
To build from source, see [the install guide](python-install.md).

## How a release is made

A maintainer pushes the tag `py-v<version>`.
The tag starts the wheels workflow.
The `publish` job starts only after all the build jobs pass.
It checks that the tag matches the version in `python/pyproject.toml`.
It uploads the wheels with PyPI trusted publishing, so it uses no API token.
See [the release steps](python-release.md).
