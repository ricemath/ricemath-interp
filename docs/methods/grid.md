# Methods of src/grid.rs

## check_grid

Calculates nothing; it checks a list of knots `x` (any unit) against `min_points`. It counts first: fewer than `min_points` knots gives `TooFewPoints`. It then walks the knots from index 0 once. A knot that is not finite gives `NotFinite`. A knot that is not greater than the one before gives `NotIncreasing`. The first failure ends the walk. The rule is the input rule of PLAN.md; it is a definition, with no outside source.

## check_values

Checks that a slice of values `v` has the length `len` of its grid and that every value is finite. The length is checked first (`LengthMismatch`), then the first value that is not finite gives `NotFinite`. A definition of the input rule of PLAN.md.

## find_interval

Finds the piece `i` of a point `t` on the knots `x_0 < ... < x_(n-1)` by binary search. The result `i` satisfies `x_i <= t < x_(i+1)`; so an interior knot belongs to the piece on its right. For `t >= x_(n-1)` the result is `n-2`; for `t < x_0` it is 0. A grid with fewer than 2 points, or a NaN `t`, gives 0. The search halves the index range until one piece is left, so it takes about `log2(n)` steps. It cannot fail. This is a definition of the stated rule.
