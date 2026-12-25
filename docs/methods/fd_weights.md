# Methods of src/fd_weights.rs

Starting equation: the interpolating polynomial of the samples `y_j` at the nodes `x_j` is `p(x) = sum_j y_j L_j(x)`, with the Lagrange basis `L_j(x) = prod over i != j of (x - x_i)/(x_j - x_i)`. The `m`-th derivative of `p` at `x0` is `sum_j y_j L_j^(m)(x0)`. Write `L_j` in powers of `x - x0`; then `L_j^(m)(x0) = m!` times the coefficient of `(x - x0)^m`. These are the weights `c_j`.

## fd_weights

Derivation. The code builds the coefficients of each `L_j` in powers of `x - x0` by multiplying the factors `((x - x0) - (x_i - x0))/(x_j - x_i)` for `i != j`, and returns `c_j = m! coef_m`. By the equations above, `sum_j c_j y_j` is the `m`-th derivative of the interpolating polynomial at `x0`. Fornberg (1988) gives another method for the same weights; it was not used and not read.

## fd_weights_all_orders

Derivation. Row `m` of the table is `c_j = m! coef_m(L_j)`, for each order `m` up to the limit, from the same coefficients as `fd_weights`.

## fd_stencil_uniform

The nodes are `-k..k` (central, `derivative_order + accuracy_order - 1` points rounded up to odd) or `derivative_order + accuracy_order` points on one side. The weights are those of `fd_weights` at `x0 = 0`, for the uniform spacing 1. A definition of the node choice on top of `fd_weights`.

## derivative_sampled

Derivation. For each `i`, take the window `x_s .. x_(s+points-1)` with `s = i - (points - 1)/2`, moved to stay inside the data, and return `out_i = sum_j c_j y_(s+j)` with `c` from `fd_weights` at `x_i`. This is the derivative of the interpolating polynomial of the window (see the starting equation).

## derivative_sampled_u

Derivation. `out_i` is a linear sum of independent samples, so the variances add with squared weights: `u_i^2 = sum_j c_j^2 u_j^2`.

## derivative_at

Derivation. As `derivative_sampled` at one point `xq`: the window starts at `k - (points - 1)/2` for the interval `[x_k, x_(k+1)]` that holds `xq`, moved to stay inside the data; the result is `sum_j c_j y_(s+j)` with `c` from `fd_weights` at `xq`.

## derivative_at_u

Derivation. As `derivative_sampled_u`: `u^2 = sum_j c_j^2 u_j^2` for the weights of `derivative_at`.

## noise_gain

Calculates `sqrt(sum_j c_j^2)`: the factor by which independent samples of equal uncertainty `u` give the result uncertainty `u sqrt(sum c_j^2)`. A definition.
