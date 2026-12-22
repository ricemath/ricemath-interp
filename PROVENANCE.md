# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| Python `fractions` (standard library) | Python 3.14.4 | PSF | documentation | route O: exact rational arithmetic of the defining equations, in `tools/oracle/methods.py` and `tools/oracle/gen_fixtures.py` |
| mpmath | 1.3.0 | BSD-3-Clause | documentation | route S: the moment form of the spline systems (`mpmath.lu_solve`), the Hermite basis, the 3-point Gauss-Legendre rule at 60 digits, nested 1-D splines |
| numpy | 2.3.5 | BSD-3-Clause | documentation | float64 and float32 evaluation of the float mirror in `tools/oracle/methods.py` (the tolerance factor k of each fixture row) |
| scipy | 1.16.3 | BSD-3-Clause | documentation only | route X: `CubicSpline`, `CubicHermiteSpline`, `PchipInterpolator`, `Akima1DInterpolator` (with and without `method='makima'`), `RegularGridInterpolator` (linear), `RectBivariateSpline` (kx = ky = 3, s = 0), `numpy.interp`, called by the generator as a coarse check (1e-9). Its source code was not read |
| Textbook numerical analysis of piecewise polynomial interpolation (for example de Boor, A Practical Guide to Splines; Moler, Numerical Computing with MATLAB) | as published | not code | text | the cubic Hermite form, the cubic spline conditions and end conditions, the Thomas algorithm, the Sherman-Morrison formula, bilinear interpolation, tensor product splines; not read for the seed (`read: none`, no locator) |
| Fritsch and Carlson (1980), Fritsch and Butland (1984) | as published | not code | text | PCHIP; not read for the seed (`read: none`) |
| Akima (1970); Moler (2019, makima) | as published | not code | text | Akima and makima slopes; not read for the seed (`read: none`) |

The seed methods were written from general knowledge of the mathematics and proved by route O (exact rational
arithmetic of the defining equations) and route S (a second calculation at 60 digits); route X (scipy) agreed
on every fixture case it was run on.

Code not read: the source of scipy's interpolators (`scipy.interpolate`, its PCHIP, Akima and spline code),
FITPACK (Dierckx), de Boor's PPPACK, and every other interpolation library. FITPACK and de Boor are cited
`read: none`. The Rust code is written new from the formula of each spec.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code, the source of Boost. Their existence may be named; their text and code may not be read or
copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes, of Boost, or of scipy's or FITPACK's interpolation code while writing this repository.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
