package interp

// PchipSlopes writes monotone Hermite slopes d in y/x units without allocation.
// All slices need len(x)>=2. For widths h and secants m, an interior slope
// is zero if either secant is zero or their signs differ; otherwise it is
// (w1+w2)/(w1/mLeft+w2/mRight), w1=2*hRight+hLeft, w2=hRight+2*hLeft.
// End slopes use ((2*h0+h1)*m0-h0*m1)/(h0+h1), limited to zero when its
// sign differs from m0, or to 3*m0 when secant signs differ and its magnitude
// exceeds 3*abs(m0). The right end reverses intervals; two points give the secant.
// Errors in order: TooFewPointsError, NotFiniteError or NotIncreasingError for x;
// LengthMismatchError or NotFiniteError for y; LengthMismatchError for d;
// OutOfRangeError named d if any computed slope is nonfinite.
func PchipSlopes[T Float](x, y, d []T) error {
	if err := CheckGrid("x", x, 2); err != nil {
		return err
	}
	n := len(x)
	if err := CheckValues("y", y, n); err != nil {
		return err
	}
	if len(d) != n {
		return &LengthMismatchError{"d", n, len(d)}
	}
	hLeft := x[1] - x[0]
	mLeft := (y[1] - y[0]) / hLeft
	if n == 2 {
		d[0], d[1] = mLeft, mLeft
	} else {
		hNext := x[2] - x[1]
		mNext := (y[2] - y[1]) / hNext
		d[0] = pchipEnd(hLeft, hNext, mLeft, mNext)
		for k := 1; k < n-1; k++ {
			hRight := x[k+1] - x[k]
			mRight := (y[k+1] - y[k]) / hRight
			d[k] = 0
			if pchipSign(mLeft)*pchipSign(mRight) > 0 {
				w1, w2 := T(2*hRight)+hLeft, hRight+T(2*hLeft)
				d[k] = (w1 + w2) / (w1/mLeft + w2/mRight)
			}
			hLeft, mLeft = hRight, mRight
		}
		hPrevious := x[n-2] - x[n-3]
		mPrevious := (y[n-2] - y[n-3]) / hPrevious
		d[n-1] = pchipEnd(hLeft, hPrevious, mLeft, mPrevious)
	}
	for _, q := range d {
		if !isFinite(q) {
			return &OutOfRangeError{"d"}
		}
	}
	return nil
}

func pchipSign[T Float](v T) int {
	if v > 0 {
		return 1
	}
	if v < 0 {
		return -1
	}
	return 0
}

func pchipEnd[T Float](h0, h1, m0, m1 T) T {
	e := (T((T(2*h0)+h1)*m0) - T(h0*m1)) / (h0 + h1)
	if pchipSign(e) != pchipSign(m0) {
		return 0
	}
	if pchipSign(m0) != pchipSign(m1) && abs(e) > T(3*abs(m0)) {
		return 3 * m0
	}
	return e
}
