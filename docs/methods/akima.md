# Methods of src/akima.rs

## akima_slopes

Computes the slopes `d_i` of the Akima (1970) piecewise cubic. With the secants `m_i = (y_(i+1) - y_i)/(x_(i+1) - x_i)`, the code extends the list by `m_(-1) = 2 m_0 - m_1`, `m_(-2) = 2 m_(-1) - m_0`, `m_(n-1) = 2 m_(n-2) - m_(n-3)`, `m_n = 2 m_(n-1) - m_(n-2)`. Then `w1 = |m_(i+1) - m_i|`, `w2 = |m_(i-1) - m_(i-2)|` and `d_i = m_(i-1) + w2/(w1 + w2) (m_i - m_(i-1))`. When `w1 + w2` is exactly 0, `d_i = (m_(i-1) + m_i)/2`. With `n = 2` the result is the slope of the line. It returns an error for a bad grid, bad values or a bad length of `d`. Source: Akima (1970); nobody read it for this register.

## makima_slopes

As `akima_slopes`, with the weights `w1 = |m_(i+1) - m_i| + |m_(i+1) + m_i|/2` and `w2 = |m_(i-1) - m_(i-2)| + |m_(i-1) + m_(i-2)|/2`. The extra term keeps the slope flat on a flat run. The spec cites Moler (2019), a blog text, not read.
