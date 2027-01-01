# Methods of src/scattered.rs

The model is `s(p) = sum_i c_i phi(|p - x_i|) + q(p)` for `n` points `x_i` in `dim` = 1, 2 or 3 dimensions. `r` is a distance in the unit of the coordinates. The kernels `phi` are: `ThinPlate` `r^2 ln r` (0 at `r = 0`), `Cubic` `r^3`, `Gaussian` `exp(-(e r)^2)`, `Multiquadric` `sqrt(1 + (e r)^2)`, with the shape `e` in 1 per unit of the coordinates. The code calculates `phi` from the squared distance `r2`: `r2 ln(r2)/2`, `r2 sqrt(r2)`, `exp(-e^2 r2)`, `sqrt(1 + e^2 r2)`.

## rbf_tail_len

The number of tail terms `m` of the polynomial `q`: `dim + 1` for `ThinPlate` and `Cubic` (the terms `1` and one for each coordinate), 1 for `Multiquadric` (the term `1`), 0 for `Gaussian`. A definition of the model; it does not check `dim`.

## rbf_coef_len

`n + rbf_tail_len(kernel, dim)`, with a saturating addition: the `n` weights `c_i` and then the `m` tail coefficients. A definition.

## rbf_work_len

`N * N` with `N = rbf_coef_len(kernel, dim, n)`, with a saturating multiplication: the room for the dense system matrix of `rbf_fit`. A definition.

## rbf_fit

Fills `coef` with the weights `c` and the tail coefficients `b`. The conditions are: `s(x_j) + lambda c_j = y_j` for each point (`lambda` is `smoothing`, 0 for an interpolant) and `sum_i c_i p_k(x_i) = 0` for each tail term `p_k` (the side conditions). With `A_ij = phi(|x_i - x_j|)` and `P_ik = p_k(x_i)` these are `[A + lambda I, P; P^T, 0] [c; b] = [y; 0]`.

Steps of the code. It checks `dim`, the lengths and the values of `pts` and `y`, the shape (finite and above 0 for `Gaussian` and `Multiquadric`), `smoothing` (finite, 0 or more), the length of `coef` (`N`), the length of `work` (at least `N^2`) and the points for duplicates (`DuplicatePoints` with both indices). It builds the `N x N` matrix in `work`, copies `y` and then zeros into `coef`, and solves in place by Gaussian elimination with row pivoting (largest absolute value in the column) and back substitution. It returns the ratio of the largest to the smallest absolute pivot. A zero pivot, or a ratio `r` with `r * eps >= 0.01`, gives `IllConditioned` with the whole part of `log10` of the ratio; then `coef` is not valid. At the end all coefficients must be finite.

Derivation: Write the unknowns `c` (n weights) and `b` (m tail coefficients). The conditions are `A c + lambda c + P b = y` and `P^T c = 0`, with `A_ij = phi(|x_i - x_j|)` (symmetric) and `P_ik = p_k(x_i)`. In block form `K [c; b] = [y; 0]` with `K = [A + lambda I, P; P^T, 0]`, which is symmetric. Solvability: `K` is square, so one solution exists for every right side exactly when the null space of `K` is `{0}`. Let `[c; b]` be in the null space. Then `(A + lambda I) c + P b = 0` and `P^T c = 0`. Multiply the first row by `c^T`: `c^T (A + lambda I) c + (P^T c)^T b = c^T (A + lambda I) c = 0`, because `P^T c = 0`. Conditions: (i) the kernel is conditionally positive definite for the tail polynomials: `c^T A c >= 0` for all `c` with `P^T c = 0`, and `> 0` when also `c != 0` (this is the property of the kernels `ThinPlate`, `Cubic` and `Multiquadric` with their tails, and of `Gaussian` with no tail; it is a theorem of the theory of radial basis functions that this register does not prove or cite); (ii) `lambda >= 0`. Then `c^T (A + lambda I) c = 0` with `P^T c = 0` forces `c = 0`. With `c = 0` the first row gives `P b = 0`. (iii) The points fix the tail polynomials: if `P b = 0`, that is the polynomial `q = sum b_k p_k` is 0 at all `n` points, then `b = 0`. This holds when the points are unisolvent for the tail space (for `dim = 2` and the tail `1, x, y`: not all on one line; for `dim = 1`: at least 2 different points; for the constant tail: at least 1 point). So the null space is `{0}`, `K` is invertible and the solution is unique; the conditions are the ones of the code: points that are not all on a line (a plane, a space), distinct points, and the tail of `rbf_tail_len`. When (iii) fails the matrix is singular; the code finds this as a zero pivot or a large ratio of pivots and returns `IllConditioned`; duplicate points give a repeated row of `K` and are rejected first as `DuplicatePoints`. The elimination with row pivoting is a method of solving the symmetric system; it does not change the solution.

## rbf_value

Evaluates `s(p) = sum_i c_i phi(|p - x_i|) + sum_k b_k p_k(p)` with the weights and the tail from `coef` (the first `n = coef.len() - m` entries, then the tail). It uses `mul_add` for the sums. It checks `dim`, the shape, that `coef` has more than `m` entries, the lengths of `pts` and `p` and that `p` is finite. The result must be finite. The cost is `O(n)` and needs no work memory. Derived from the definition of the model; there is nothing to solve.

## idw_value

Inverse-distance weighting (the method of Shepard): `s(p) = sum_i w_i y_i / sum_i w_i` with `w_i = |p - x_i|^(-power)`. The code uses the equal weights `(d_min / d_i)^power`, with `d_min` the smallest distance: the common factor `d_min^(-power)` cancels in the quotient, and the weights lie in (0, 1], so they cannot overflow. If `d_min` is 0 (`p` is a point), the result is that `y_i` exactly. Steps: check points and values, `power >= 1` (`InvalidInput` for 0), `p` of length `dim` and finite; find the smallest distance and its point (a non-finite distance gives `OutOfRange`); form the weights with `power` multiplications; return the quotient, which must be finite. The method is the definition of the weighted mean; the equal-weights form is derived above.
