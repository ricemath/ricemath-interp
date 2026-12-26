# Methods of src/aaa.rs

## aaa_work_len

Gives the number of `T` values that `aaa_fit` needs as work space for `n` samples and the degree limit `D = max_degree`: `n + n D + 2 D^2 + D`, with saturating arithmetic (no overflow; the result stops at `usize::MAX`). A definition of the size of the storage of this module.

## aaa_fit

Fits the barycentric form `r(x) = sum_j w_j f_j/(x - z_j) / sum_j w_j/(x - z_j)` to real samples `(x_i, f_i)` and returns the number of support points. The code adds one support point at a time (greedy rule of the AAA method) and, for each count, takes the weights `w` as the right singular vector of the smallest singular value of the Loewner matrix `A_ij = (f_i - f_j)/(z_i - z_j)` over the points that are not support points. The singular vector comes from a Householder QR step and a one-sided Jacobi iteration. It stops at the degree limit or when the error is small enough. The spec cites Nakatsukasa, Sete and Trefethen, arXiv 1612.00337; nobody read that work for this register (no locator), so the function stays in the gap list.

## aaa_eval

Evaluates `r(x) = sum_j w_j f_j/(x - z_j) / sum_j w_j/(x - z_j)` from the output of `aaa_fit`. At a support point `z_j` the value is `f_j`, to avoid a division by zero. Errors: the slice layout is wrong or the denominator is zero. Source as for `aaa_fit`: not read.
