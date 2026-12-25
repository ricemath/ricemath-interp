# Methods of src/pchip.rs

## pchip_slopes

Computes monotone slopes. With `h_k = x_(k+1) - x_k` and `m_k = (y_(k+1) - y_k)/h_k`: an interior slope is 0 when `sign(m_(k-1)) sign(m_k) <= 0`, else the weighted harmonic mean `(w1 + w2)/(w1/m_(k-1) + w2/m_k)` with `w1 = 2 h_k + h_(k-1)` and `w2 = h_k + 2 h_(k-1)`. An end slope: `e = ((2 h_0 + h_1) m_0 - h_0 m_1)/(h_0 + h_1)`; the slope is 0 when `sign(e) != sign(m_0)`; it is `3 m_0` when `sign(m_0) != sign(m_1)` and `|e| > 3 |m_0|`; else `e`. The right end uses `h_(n-2), h_(n-3), m_(n-2), m_(n-3)` the same way. With `n = 2` the result is the line. Sources named in the spec: Fritsch and Carlson (1980), Fritsch and Butland (1984); neither was read for this register.
