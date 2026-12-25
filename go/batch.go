package interp

// walkSorted checks len(out), then each point of t (finite, nondecreasing), and
// calls f with the piece index and the point. The piece index only moves forward,
// and interior knots use the right piece. Outputs before a failing point are kept.
func walkSorted[T Float](x []T, ext Extrapolate, t, out []T, f func(i int, p T) T) error {
	if len(out) != len(t) {
		return &LengthMismatchError{"out", len(t), len(out)}
	}
	last := len(x) - 2
	i := 0
	for k, p := range t {
		if err := checkPoint("t", p); err != nil {
			return err
		}
		if k > 0 && p < t[k-1] {
			return &InvalidInputError{"t", "must not decrease"}
		}
		if ext == ExtrapolateError && (p < x[0] || p > x[len(x)-1]) {
			return &OutsideGridError{}
		}
		for i < last && p >= x[i+1] {
			i++
		}
		v := f(i, p)
		if !isFinite(v) {
			return &OutOfRangeError{"value"}
		}
		out[k] = v
	}
	return nil
}

// LinearValuesSorted writes the values of the line c at the points t into out, in y units.
// t is nondecreasing, in x units; out has the length of t. One forward walk over the
// pieces costs O(n+len(t)); each value has the bits of Linear.Value.
// Errors: LengthMismatchError named out; InvalidInputError named t for a nonfinite or
// decreasing point; OutsideGridError under ExtrapolateError; OutOfRangeError named value.
// Outputs before the first failing point are written.
func LinearValuesSorted[T Float](c Linear[T], t, out []T) error {
	return walkSorted(c.x, c.extrapolate, t, out, func(i int, p T) T {
		dy := c.y[i+1] - c.y[i]
		s := (p - c.x[i]) / (c.x[i+1] - c.x[i])
		return c.y[i] + T(s*dy)
	})
}

// CubicValuesSorted writes the values of the curve c at the points t into out, in y units.
// t is nondecreasing, in x units; out has the length of t. One forward walk over the
// pieces costs O(n+len(t)); each value has the bits of PiecewiseCubic.Value.
// Errors: LengthMismatchError named out; InvalidInputError named t for a nonfinite or
// decreasing point; OutsideGridError under ExtrapolateError; OutOfRangeError named value.
// Outputs before the first failing point are written.
func CubicValuesSorted[T Float](c PiecewiseCubic[T], t, out []T) error {
	return walkSorted(c.x, c.extrapolate, t, out, func(i int, p T) T {
		return hermiteLocal([2]T{c.x[i], c.x[i+1]}, [2]T{c.y[i], c.y[i+1]}, [2]T{c.d[i], c.d[i+1]}, p)[0]
	})
}
