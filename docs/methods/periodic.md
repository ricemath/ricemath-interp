# Methods of src/periodic.rs

## periodic_spline_slopes

Computes the slopes of the periodic C2 cubic spline with period `x_(n-1) - x_0`. The unknowns are `d_0 .. d_(n-2)` with `d_(n-1) = d_0`; let `m = n - 1`. Row `i` of the cyclic tridiagonal system has `a_i = h_i`, `b_i = 2 (h_left + h_i)`, `c_i = h_left` and the right side `r_i = 3 (h_i s_left + h_left s_i)`, where `s` is a secant and the left piece of row 0 is piece `n-2`. For `m = 2` the code uses Cramer's rule on `[[b_0, c_0 + a_0], [a_1 + c_1, b_1]]`. For `m >= 3` it uses the Sherman-Morrison formula with `gamma = -b_0`, a tridiagonal solve and `d = y - z (v.y)/(1 + v.z)`. The spec cites textbook sources (de Boor; Moler) that were not read.
