# tools/oracle

The Python tools that make the fixtures. They need mpmath, numpy and scipy (system Python is enough; no
virtual environment). The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `methods.py` | Every method three times. Route O: exact rational arithmetic (`fractions.Fraction`) of the defining equations (the spline conditions solved by dense elimination; PCHIP, Akima, makima, the local cubic and its integral from their formulas). Route S: mpmath at 60 digits by another way (the moment form of the spline systems, the Hermite basis, a 3-point Gauss-Legendre rule per piece, nested 1-D splines for bicubic). The float mirror: the stable forms of the stub docs, in the order of operations that a row writes, run with numpy float64 or float32. |
| `gen_fixtures.py` | Writes `tests/fixtures/slopes.tsv`, `points.tsv`, `integrals.tsv`, `grid2d.tsv`, the four `_f32` files and `MANIFEST`. It fails when route S differs from route O by more than 1e-40 times the scale of a row, when route X (scipy in double) differs by more than 1e-9 times the scale, or when the naive form of the evaluation (the cubic in powers of t about 0) reaches the tolerance of every row. The tolerance factor k of a row: a power of two, at least 64 and 8 times the error of the float mirror. A case within a factor 100 of the range limit of the type is left out (and counted). |

Run from the repository root (a few seconds):

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

`--density K` (a positive integer, default 1) adds intermediate query, integral and input-stencil samples while preserving the original rows and tolerance rules; dense file headers state the density.
For K > 1, `--out DIR` is required and must be separate from `tests/fixtures/`, for example `nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD --density 10 --out /tmp/interp-dense`.

A change of `methods.py` or `gen_fixtures.py` changes its sha256 in `MANIFEST`, so the gate fails until the
generator is run again. Rows do not run it and do not edit this directory.
