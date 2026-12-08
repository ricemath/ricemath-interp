# pyrmathinterp

Interpolation in Python over the C library of the Rust crate
[ricemath-interp](https://github.com/ricemath/ricemath-interp-rust): linear and cubic splines,
monotone PCHIP, Akima, makima, bilinear and bicubic grids, derivatives and integrals, in `f64` and `f32`.

```sh
pip install pyrmathinterp
```

```python
import pyrmathinterp
```

The wheel holds the C library and calls it through `ctypes`; it has no runtime dependency.
The results have the same bits as the Rust core. See `docs/python.md` in the repository.

Licence: MIT OR Apache-2.0.
