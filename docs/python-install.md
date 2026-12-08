# Install pyrmathinterp

## Install from PyPI

```sh
pip install pyrmathinterp
```

The package needs CPython 3.11 or a later version (`requires-python = ">=3.11"`).
Each wheel has the tag `cp311-abi3`, so one wheel works for all these versions.
See [the wheel notes](python-wheels.md) for the platforms.

## Use a virtual environment

On Linux and macOS, run these commands:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathinterp
```

On Windows, run these commands in PowerShell:

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
pip install pyrmathinterp
```

In the Windows command prompt, run `.venv\Scripts\activate.bat` as the second command.

## Check the installation

Run this program:

```python
import pyrmathinterp as rm

x = [0.0, 1.0, 2.0, 4.0]
y = [1.0, 3.0, 2.0, 5.0]
print([round(s, 4) for s in rm.pchip_slopes(x, y)])
```

The program prints `[3.5, 0.0, 0.0, 3.1667]`.

## Build from source

Build from source when no wheel matches your platform.
No source distribution is built, so use a checkout of the repository.

```sh
git clone https://github.com/ricemath/ricemath-interp
cd ricemath-interp/python
```

You need these tools:

- The `stable` Rust toolchain, as `rust-toolchain.toml` sets. The Python module needs Rust 1.85 or later.
- `maturin`, version 1.9 or later and less than 2.
- CPython 3.11 or later.

The repository gate builds the wheel with this command in the `python/` folder:

```sh
maturin build --release --offline --locked -j 2 --compatibility linux --quiet -o ../target/wheels
```

Remove `--offline` when Cargo must download crates.
Remove `--compatibility linux` on macOS and Windows.
Then install the wheel:

```sh
pip install --no-deps ../target/wheels/*.whl
```

PowerShell does not expand `*` for `pip`.
On Windows, type the full name of the wheel file.

## Use a C library that you built

An installed wheel does not use the C library.
It uses its compiled module.
The package uses the C library only when the compiled module is absent, for example in a checkout.

1. Go to the root folder of the checkout.
2. Run `cargo build --release -p ricemath-interp-capi`.
3. Set `PYTHONPATH` to the `python` folder.
4. Set `RICEMATH_INTERP_LIB` to the full path of the library file.

The library file is `libricemath_interp_capi.so` on Linux and `libricemath_interp_capi.dylib` on macOS.
It is `ricemath_interp_capi.dll` on Windows.
The file is in `target/release/`.

If the package finds no library, the import raises `LibraryNotFoundError`.
This class is a subclass of `OSError`.
The message starts with `C library not found: RICEMATH_INTERP_LIB=`.
It then shows the value of the variable and the other paths of the library.

## Uninstall

```sh
pip uninstall pyrmathinterp
```
