# Methods of src/aaa.rs

## aaa_work_len

Gives the number of `T` values that `aaa_fit` needs as work space for `n` samples and the degree limit `D = max_degree`: `n + n D + 2 D^2 + D`, with saturating arithmetic (no overflow; the result stops at `usize::MAX`). A definition of the size of the storage of this module.

## aaa_fit

Fits the barycentric form `r(x) = sum_j w_j f_j/(x - z_j) / sum_j w_j/(x - z_j)` to real samples `(x_i, f_i)` and returns the number of support points. The code adds one support point at a time (greedy rule of the AAA method) and, for each count, takes the weights `w` as the right singular vector of the smallest singular value of the Loewner matrix `A_ij = (f_i - f_j)/(x_i - z_j)` over the sample points `i` that are not support points. The singular vector comes from a Householder QR step and a one-sided Jacobi iteration. It stops at the degree limit or when the error is small enough.

Definition: The rule of the code is a definition. (1) Interpolation: the barycentric form takes the value `f_j` at the support point `z_j`, by the limit argument of `barycentric_rational_eval` (multiply by `x - z_j` and let `x -> z_j`; this needs `w_j != 0`). (2) Weights: for fixed support points, the linearised error at a sample `x_i` is `N(x_i) - f_i D(x_i) = sum_j w_j (f_j - f_i)/(x_i - z_j)`, and its negative is `(A w)_i = sum_j w_j (f_i - f_j)/(x_i - z_j)` with the matrix `A` of the code. The code minimises `|A w|_2` over `|w|_2 = 1`. With the singular value decomposition `A = U S V^T` and `w = V c`, `|A w|^2 = sum s_k^2 c_k^2 >= s_min^2 |c|^2`, equal when `c` is the unit vector of the smallest singular value; so the minimiser is the right singular vector `v_min`, the minimiser of the Rayleigh quotient `w^T A^T A w / w^T w`. (3) Support points: the next support point is the sample with the largest error `|f_i - r(x_i)|`. (4) Stop rule: the iteration stops when the largest error is not above the `tolerance * max|f|` (the largest error at the samples that are not support points is at or below it), or when the number of support points reaches the degree limit. These choices (greedy point, stop rule) are definitions of the algorithm; the spec cites Nakatsukasa, Sete and Trefethen (arXiv 1612.00337), which nobody read, and the register does not rely on it. Edge cases: a work slice that is too short, a degree limit of 0 and samples that are not finite are errors, as in the section above and in the spec.

## aaa_eval

Evaluates `r(x) = sum_j w_j f_j/(x - z_j) / sum_j w_j/(x - z_j)` from the output of `aaa_fit`. At a support point `z_j` the value is `f_j`, to avoid a division by zero. Errors: the slice layout is wrong or the denominator is zero.

Definition: The value is the barycentric quotient above. At `x = z_j` the code returns `f_j`: this is the limit of the quotient (multiply numerator and denominator by `x - z_j`; the other terms stay finite, so the quotient tends to `w_j f_j/w_j`). Away from the support points both sums are finite and the quotient is taken as it is; if the denominator is exactly 0 the result is an error (`OutOfRange`), as is a non-finite result.
