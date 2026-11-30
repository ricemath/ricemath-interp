# Changelog

## Unreleased

- Repository seeded from the ricemath-sections seed (gate, rules, licences).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error`, the grid checks `check_grid` and
  `check_values`, the interval search `find_interval` with its rule at a knot, and `Extrapolate`.
- `PiecewiseCubic` (value, first and second derivative, integral of a cubic in Hermite form) and `Linear`,
  with the replay of every fixture row (f64 and f32) and the property tests.
- The type `EndCondition` of the cubic spline.
- Stub modules and specs for the other 10 items; fixtures for all of them with an exact rational oracle, a
  second mpmath route and a coarse scipy check; fixture and spec checks in the gate.
