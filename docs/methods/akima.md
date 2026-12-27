# Methods of src/akima.rs

## akima_slopes

Computes the slopes `d_i` of the Akima (1970) piecewise cubic. With the secants `m_i = (y_(i+1) - y_i)/(x_(i+1) - x_i)`, the code extends the list by `m_(-1) = 2 m_0 - m_1`, `m_(-2) = 2 m_(-1) - m_0`, `m_(n-1) = 2 m_(n-2) - m_(n-3)`, `m_n = 2 m_(n-1) - m_(n-2)`. Then `w1 = |m_(i+1) - m_i|`, `w2 = |m_(i-1) - m_(i-2)|` and `d_i = m_(i-1) + w2/(w1 + w2) (m_i - m_(i-1))`. When `w1 + w2` is exactly 0, `d_i = (m_(i-1) + m_i)/2`. With `n = 2` the result is the slope of the line. It returns an error for a bad grid, bad values or a bad length of `d`. Source: Akima (1970); nobody read it for this register.

## makima_slopes

As `akima_slopes`, with the weights `w1 = |m_(i+1) - m_i| + |m_(i+1) + m_i|/2` and `w2 = |m_(i-1) - m_(i-2)| + |m_(i-1) + m_(i-2)|/2`. The slope is `d_i = (w1 m_(i-1) + w2 m_i)/(w1 + w2)`, which is the form of `akima_slopes`; when `w1 + w2` is exactly 0 it is `(m_(i-1) + m_i)/2`.

Definition: The rule is a definition of this library (the modified Akima weights of Moler, 2019, a blog text that nobody read for this register). Complete rule from the code: extend the secants by two on each side (`m_(-1) = 2 m_0 - m_1`, `m_(-2) = 2 m_(-1) - m_0`, and `m_(n-1) = 2 m_(n-2) - m_(n-3)`, `m_n = 2 m_(n-1) - m_(n-2)` at the right end); for the window `m_(i-2), m_(i-1), m_i, m_(i+1)` form `w1` and `w2` as above; then `d_i = m_(i-1) + w2/(w1 + w2) (m_i - m_(i-1))`. Edge cases: with `n = 2` both slopes are the secant. Equal secants `m`: `w1 = w2 = |m|`, so `d_i = m`, and linear data are reproduced; for `m = 0` the sum `w1 + w2` is 0 and the code returns `(m_(i-1) + m_i)/2 = 0` instead of `0/0`. On a flat run (the four secants of the window are 0) the slope is 0 for the same reason. If `m_(i-1) = -m_(i-2)` and the other pair is also of that kind, `w1 + w2` is still the sum of the extra terms, so it is not 0 and the quotient is defined. A non-finite result is an error.
