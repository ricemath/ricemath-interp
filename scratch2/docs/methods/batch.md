# Methods of src/batch.rs

## cubic_values_sorted

Same results (same bits) as `PiecewiseCubic::value` at each point. For points given in increasing order, the piece index moves forward only: it goes up while `t >= x_(i+1)` and `i < n - 2`. One pass is `O(n + m)` instead of a search for each point. See the entry of `PiecewiseCubic::value`.

## linear_values_sorted

Same results as `Linear::value` at each point, with the same forward walk of the piece index as `cubic_values_sorted`. `Linear::value` belongs to a later part of the register, so this function is incomplete until that part.
