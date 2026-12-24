package interp

// This file ports the B-spline functions of the Rust module bspline. Products that feed
// a sum are written T(a*b) + c so that no fused multiply-add changes the bits.

const bsplineMaxDegree = 7

// BsplineEndKind selects the end condition of BsplineInterpolateEnd.
type BsplineEndKind int

const (
	// BsplineEndNotAKnot uses the not-a-knot knots; every degree 0 to 7 works.
	BsplineEndNotAKnot BsplineEndKind = iota
	// BsplineEndNatural sets derivatives of order (k+1)/2 and up to be 0 at both ends; odd degree only.
	BsplineEndNatural
	// BsplineEndClamped gives the derivatives of orders 1 to (k-1)/2 at both ends; odd degree only.
	BsplineEndClamped
)

// BsplineEnd is the end condition of BsplineInterpolateEnd. Left and Right are used by
// the clamped kind: each has (k-1)/2 finite values, the derivatives of order 1, 2, ...
type BsplineEnd[T Float] struct {
	Kind        BsplineEndKind
	Left, Right []T
}

func bsplineBad(name, reason string) error { return &InvalidInputError{name, reason} }

func allFinite[T Float](name string, v []T) error {
	for _, q := range v {
		if !isFinite(q) {
			return &OutOfRangeError{name}
		}
	}
	return nil
}

// BsplineWorkLen returns the work length that the fit functions need for nCoef
// coefficients and degree k: nCoef*(3k+2).
func BsplineWorkLen(nCoef, k int) int { return nCoef * (3*k + 2) }

func checkKnots[T Float](t []T, k int) (int, error) {
	if k < 0 || k > bsplineMaxDegree {
		return 0, bsplineBad("k", "degree must be 0 to 7")
	}
	if len(t) < 2*k+2 {
		return 0, &TooFewPointsError{"t", len(t), 2*k + 2}
	}
	for i := 0; i+1 < len(t); i++ {
		if !isFinite(t[i]) || !isFinite(t[i+1]) {
			return 0, &NotFiniteError{"t", i}
		}
		if t[i+1] < t[i] {
			return 0, &NotIncreasingError{"t", i + 1}
		}
	}
	n := len(t) - k - 1
	if t[k] >= t[n] {
		return 0, bsplineBad("t", "the domain t_k to t_n is empty")
	}
	return n, nil
}

func checkCoef[T Float](c []T, n int) error {
	if len(c) != n {
		return &LengthMismatchError{"c", n, len(c)}
	}
	for i, v := range c {
		if !isFinite(v) {
			return &NotFiniteError{"c", i}
		}
	}
	return nil
}

func bsplineSpan[T Float](t []T, k, n int, x T) int {
	lo, hi := k, n
	for hi-lo > 1 {
		mid := lo + (hi-lo)/2
		if t[mid] <= x {
			lo = mid
		} else {
			hi = mid
		}
	}
	if x < t[k] {
		for lo+1 < n && t[lo] == t[lo+1] {
			lo++
		}
	} else if x >= t[n] {
		lo = n - 1
		for lo > k && t[lo] == t[lo+1] {
			lo--
		}
	}
	return lo
}

func bsplineLocate[T Float](t []T, k int, x T, ext Extrapolate) (int, int, error) {
	n, err := checkKnots(t, k)
	if err != nil {
		return 0, 0, err
	}
	if !isFinite(x) {
		return 0, 0, bsplineBad("x", "must be finite")
	}
	if ext == ExtrapolateError && (x < t[k] || x > t[n]) {
		return 0, 0, &OutsideGridError{}
	}
	return n, bsplineSpan(t, k, n, x), nil
}

const bsplineLocal = bsplineMaxDegree + 2

type loc[T Float] [bsplineLocal]T

func basisLocal[T Float](t []T, p, i int, x T) loc[T] {
	var out, left, right loc[T]
	out[0] = 1
	for j := 1; j <= p; j++ {
		left[j] = x - t[i+1-j]
		right[j] = t[i+j] - x
		var saved T
		for r := 0; r < j; r++ {
			temp := out[r] / (right[r+1] + left[j-r]) //nolint:gosec // indices are at most p, below bsplineLocal
			out[r] = saved + T(right[r+1]*temp)       //nolint:gosec // indices are at most p, below bsplineLocal
			saved = T(left[j-r] * temp)
		}
		out[j] = saved
	}
	return out
}

func derivLocal[T Float](t []T, k, i int, x T, r int, c loc[T]) T {
	if r > k {
		return 0
	}
	cur := c
	for s := 1; s <= r; s++ {
		p := k - s + 1
		factor := T(p)
		for q := k; q >= s; q-- {
			j := i - k + q
			den := t[j+p] - t[j]
			cur[q] = T(factor*(cur[q]-cur[q-1])) / den
		}
	}
	basis := basisLocal(t, k-r, i, x)
	var sum T
	for m := 0; m <= k-r; m++ {
		sum = T(basis[m]*cur[r+m]) + sum
	}
	return sum
}

func localCoef[T Float](c []T, k, i int) loc[T] {
	var l loc[T]
	for q := 0; q <= k; q++ {
		l[q] = c[i-k+q]
	}
	return l
}

// BsplineBasis writes the k+1 non-zero basis functions at x into out and returns the
// span index i (the functions are B_(i-k) to B_i). t holds the knots (at least 2k+2,
// non-decreasing), k is the degree 0 to 7, x must lie in [t_k, t_n].
// Errors: TooFewPointsError, NotFiniteError, NotIncreasingError, InvalidInputError (k, t, x),
// OutsideGridError, BufferTooShortError named out.
func BsplineBasis[T Float](t []T, k int, x T, out []T) (int, error) {
	_, i, err := bsplineLocate(t, k, x, ExtrapolateError)
	if err != nil {
		return 0, err
	}
	if len(out) < k+1 {
		return 0, &BufferTooShortError{"out", k + 1, len(out)}
	}
	b := basisLocal(t, k, i, x)
	copy(out[:k+1], b[:k+1])
	return i, nil
}

// BsplineBasisDerivs writes the derivatives of order 0 to order of the k+1 non-zero
// basis functions into out, row by row ((order+1)*(k+1) values), and returns the span index.
// Errors: as BsplineBasis; InvalidInputError named order when order>k.
func BsplineBasisDerivs[T Float](t []T, k int, x T, order int, out []T) (int, error) {
	_, i, err := bsplineLocate(t, k, x, ExtrapolateError)
	if err != nil {
		return 0, err
	}
	if order < 0 || order > k {
		return 0, bsplineBad("order", "must be at most the degree")
	}
	needed := (order + 1) * (k + 1)
	if len(out) < needed {
		return 0, &BufferTooShortError{"out", needed, len(out)}
	}
	for r := 0; r <= order; r++ {
		for m := 0; m <= k; m++ {
			var unit loc[T]
			unit[m] = 1
			out[r*(k+1)+m] = derivLocal(t, k, i, x, r, unit)
		}
	}
	return i, nil
}

// BsplineValue returns the spline with knots t, coefficients c (n=len(t)-k-1 values)
// and degree k at x in [t_k, t_n]. Errors: as BsplineDerivative.
func BsplineValue[T Float](t, c []T, k int, x T) (T, error) {
	return BsplineDerivative(t, c, k, x, 0, ExtrapolateError)
}

// BsplineDerivative returns the derivative of the given order of the spline at x, in
// y per x^order. Under ExtrapolateEndPiece x may lie outside [t_k, t_n].
// Errors: knot errors of BsplineBasis, LengthMismatchError or NotFiniteError (c),
// OutsideGridError, OutOfRangeError named value.
func BsplineDerivative[T Float](t, c []T, k int, x T, order int, ext Extrapolate) (T, error) {
	n, i, err := bsplineLocate(t, k, x, ext)
	if err != nil {
		return 0, err
	}
	if err := checkCoef(c, n); err != nil {
		return 0, err
	}
	v := derivLocal(t, k, i, x, order, localCoef(c, k, i))
	if !isFinite(v) {
		return 0, &OutOfRangeError{"value"}
	}
	return v, nil
}

func bsplineAnti[T Float](t, c []T, k, n int, x T) T {
	i := bsplineSpan(t, k, n, x)
	p := k + 1
	basis := basisLocal(t, p, i, x)
	denom := T(p)
	var total, suffix T
	for j := n - 1; j >= 0; j-- {
		if j <= i && j+p >= i {
			suffix += basis[j+p-i]
		}
		w := (t[j+k+1] - t[j]) / denom
		f := suffix
		if j+p < i {
			f = 1
		}
		total = T(T(c[j]*w)*f) + total
	}
	return total
}

// BsplineIntegral returns the integral of the spline from a to b (y times x), both in [t_k, t_n].
// Errors: knot and coefficient errors, InvalidInputError (a, b), OutsideGridError, OutOfRangeError named value.
func BsplineIntegral[T Float](t, c []T, k int, a, b T) (T, error) {
	n, err := checkKnots(t, k)
	if err != nil {
		return 0, err
	}
	if err := checkCoef(c, n); err != nil {
		return 0, err
	}
	for _, nv := range []struct {
		name string
		v    T
	}{{"a", a}, {"b", b}} {
		if !isFinite(nv.v) {
			return 0, bsplineBad(nv.name, "must be finite")
		}
		if nv.v < t[k] || nv.v > t[n] {
			return 0, &OutsideGridError{}
		}
	}
	r := bsplineAnti(t, c, k, n, b) - bsplineAnti(t, c, k, n, a)
	if !isFinite(r) {
		return 0, &OutOfRangeError{"value"}
	}
	return r, nil
}

// BsplineInsertKnot inserts the knot x (Boehm). tOut has len(t)+1 values and cOut has
// len(c)+1 values. The spline does not change. Errors: as BsplineBasis, LengthMismatchError
// (tOut, cOut), InvalidInputError named x when x already occurs k+1 times.
func BsplineInsertKnot[T Float](t, c []T, k int, x T, tOut, cOut []T) error {
	n, i, err := bsplineLocate(t, k, x, ExtrapolateError)
	if err != nil {
		return err
	}
	if err := checkCoef(c, n); err != nil {
		return err
	}
	if len(tOut) != len(t)+1 {
		return &LengthMismatchError{"t_out", len(t) + 1, len(tOut)}
	}
	if len(cOut) != n+1 {
		return &LengthMismatchError{"c_out", n + 1, len(cOut)}
	}
	count := 0
	for _, v := range t {
		if v == x {
			count++
		}
	}
	if count > k {
		return bsplineBad("x", "the knot already occurs k + 1 times")
	}
	for m := range tOut {
		switch {
		case m <= i:
			tOut[m] = t[m]
		case m == i+1:
			tOut[m] = x
		default:
			tOut[m] = t[m-1]
		}
	}
	for j := 0; j <= n; j++ {
		switch {
		case j+k <= i:
			cOut[j] = c[j]
		case j > i:
			cOut[j] = c[j-1]
		default:
			a := (x - t[j]) / (t[j+k] - t[j])
			cOut[j] = T(a*c[j]) + T((1-a)*c[j-1])
		}
	}
	return nil
}

func schoenbergWhitney[T Float](t, x []T, k, n int) error {
	m := 0
	for j := 0; j < n; j++ {
		lo, hi := t[j], t[j+k+1]
		found := false
		for m < len(x) {
			v := x[m]
			m++
			above := v > lo || (v == lo && (j == 0 || lo == t[j+k]))
			if above && (v < hi || (j+1 == n && v == hi)) {
				found = true
				break
			}
			if v >= hi {
				break
			}
		}
		if !found {
			return bsplineBad("x", "the Schoenberg-Whitney conditions fail")
		}
	}
	return nil
}

func bandPos(r, col, k int) (int, error) {
	if col+k < r {
		return 0, bsplineBad("work", "entry outside the band")
	}
	return r*(3*k+1) + (col + k - r), nil
}

func abs0[T Float](v T) T {
	if v < 0 {
		return -v
	}
	return v
}

func solveBanded[T Float](work []T, n, k int) error {
	w := 3*k + 1
	a, rhs := work[:n*w], work[n*w:]
	at := func(r, col int) *T { p, _ := bandPos(r, col, k); return &a[p] }
	for c := 0; c < n; c++ {
		last := min(c+k, n-1)
		end := min(c+2*k, n-1)
		p := c
		best := abs0(*at(c, c))
		for r := c + 1; r <= last; r++ {
			if v := abs0(*at(r, c)); v > best {
				best, p = v, r
			}
		}
		if isNaN(best) || best <= 0 {
			return bsplineBad("x", "the system is singular")
		}
		if p != c {
			for col := c; col <= end; col++ {
				i, j := at(c, col), at(p, col)
				*i, *j = *j, *i
			}
			rhs[c], rhs[p] = rhs[p], rhs[c]
		}
		pivot := *at(c, c)
		for r := c + 1; r <= last; r++ {
			f := *at(r, c) / pivot
			if f != 0 {
				for col := c; col <= end; col++ {
					*at(r, col) = *at(r, col) - T(f**at(c, col))
				}
				rhs[r] -= T(f * rhs[c])
			}
		}
	}
	for c := n - 1; c >= 0; c-- {
		s := rhs[c]
		for col := c + 1; col <= min(c+2*k, n-1); col++ {
			s -= T(*at(c, col) * rhs[col])
		}
		rhs[c] = s / *at(c, c)
	}
	return nil
}

func checkWork[T Float](work []T, n, k int) error {
	if need := BsplineWorkLen(n, k); len(work) < need {
		return &BufferTooShortError{"work", need, len(work)}
	}
	return nil
}

func fillEndRows[T Float](work, t []T, k, n, h int, clamped bool, left, right []T) error {
	rhs0 := n * (3*k + 1)
	first, last := t[k], t[n]
	for side := 0; side < 2; side++ {
		xe, i := first, k
		if side == 1 {
			xe, i = last, n-1
		}
		for q := 0; q < h; q++ {
			row := q
			if side == 1 {
				row = n - h + q
			}
			order, value := (k+2)/2+q, T(0)
			if clamped {
				order = q + 1
				if side == 0 {
					value = left[q]
				} else {
					value = right[q]
				}
			}
			for m := 0; m <= k; m++ {
				var unit loc[T]
				unit[m] = 1
				p, err := bandPos(row, i-k+m, k)
				if err != nil {
					return err
				}
				work[p] = derivLocal(t, k, i, xe, order, unit)
			}
			work[rhs0+row] = value
		}
	}
	return nil
}

func interpolateCore[T Float](t, x, y []T, k int, clamped bool, left, right []T, c, work []T) error {
	n, err := checkKnots(t, k)
	if err != nil {
		return err
	}
	if len(c) != n {
		return &LengthMismatchError{"c", n, len(c)}
	}
	if err := checkWork(work, n, k); err != nil {
		return err
	}
	work = work[:BsplineWorkLen(n, k)]
	clear(work)
	h := (n - len(x)) / 2
	rhs0 := n * (3*k + 1)
	if err := fillEndRows(work, t, k, n, h, clamped, left, right); err != nil {
		return err
	}
	for j := range x {
		i := bsplineSpan(t, k, n, x[j])
		b := basisLocal(t, k, i, x[j])
		for m := 0; m <= k; m++ {
			p, err := bandPos(h+j, i-k+m, k)
			if err != nil {
				return err
			}
			work[p] = b[m]
		}
		work[rhs0+h+j] = y[j]
	}
	if err := solveBanded(work, n, k); err != nil {
		return err
	}
	copy(c, work[rhs0:rhs0+n])
	return allFinite("c", c)
}

// BsplineInterpolateKnots writes into c the coefficients of the spline on knots t that
// passes through the points (x, y). x has n=len(t)-k-1 points, strictly increasing, inside
// [t_k, t_n], and meets the Schoenberg-Whitney conditions. work needs BsplineWorkLen(n,k) values.
// Errors: knot errors, NotIncreasingError, LengthMismatchError, OutsideGridError,
// InvalidInputError named x, BufferTooShortError named work, OutOfRangeError named c.
func BsplineInterpolateKnots[T Float](t, x, y []T, k int, c, work []T) error {
	n, err := checkKnots(t, k)
	if err != nil {
		return err
	}
	if err := CheckGrid("x", x, 1); err != nil {
		return err
	}
	if err := CheckValues("x", x, n); err != nil {
		return err
	}
	if err := CheckValues("y", y, n); err != nil {
		return err
	}
	if x[0] < t[k] || x[n-1] > t[n] {
		return &OutsideGridError{}
	}
	if err := schoenbergWhitney(t, x, k, n); err != nil {
		return err
	}
	return interpolateCore(t, x, y, k, false, nil, nil, c, work)
}

// BsplineInterpolate builds the not-a-knot knots into t (len(x)+k+1 values) and the
// coefficients into c (len(x) values) of the spline of degree k through (x, y).
// Errors: as BsplineInterpolateEnd.
func BsplineInterpolate[T Float](x, y []T, k int, t, c, work []T) error {
	return BsplineInterpolateEnd(x, y, k, BsplineEnd[T]{}, t, c, work)
}

func checkClampedEnds[T Float](end BsplineEnd[T], h int) error {
	for _, nv := range []struct {
		name string
		v    []T
	}{{"left", end.Left}, {"right", end.Right}} {
		if len(nv.v) != h {
			return &LengthMismatchError{nv.name, h, len(nv.v)}
		}
		if err := allFinite(nv.name, nv.v); err != nil {
			return err
		}
	}
	return nil
}

func fillEndKnots[T Float](t, x []T, k, nCoef int, plain bool) {
	n := len(x)
	first, last := x[0], x[n-1]
	for m := range t {
		switch {
		case m <= k:
			t[m] = first
		case m >= nCoef:
			t[m] = last
		case plain && k%2 == 1:
			t[m] = x[(k+2)/2+m-k-1]
		case plain:
			j := k/2 + m - k - 1
			t[m] = T(x[j]+x[j+1]) * 0.5
		default:
			t[m] = x[m-k]
		}
	}
}

// BsplineInterpolateEnd is BsplineInterpolate with an end condition. Natural and clamped
// ends need odd k and give len(x)+k-1 coefficients and len(x)+2k knots.
// Errors: TooFewPointsError, NotFiniteError, NotIncreasingError, LengthMismatchError
// (y, t, c, left, right), InvalidInputError (k, end), BufferTooShortError named work, OutOfRangeError.
func BsplineInterpolateEnd[T Float](x, y []T, k int, end BsplineEnd[T], t, c, work []T) error {
	if k < 0 || k > bsplineMaxDegree {
		return bsplineBad("k", "degree must be 0 to 7")
	}
	n := len(x)
	plain := end.Kind == BsplineEndNotAKnot
	if !plain && k%2 == 0 {
		return bsplineBad("end", "natural and clamped ends need an odd degree")
	}
	minPts := 2
	if plain {
		minPts = k + 1
	}
	if err := CheckGrid("x", x, minPts); err != nil {
		return err
	}
	if err := CheckValues("y", y, n); err != nil {
		return err
	}
	h := 0
	if !plain {
		h = (k - 1) / 2
	}
	nCoef := n + 2*h
	nKnots := nCoef + k + 1
	if len(t) != nKnots {
		return &LengthMismatchError{"t", nKnots, len(t)}
	}
	if len(c) != nCoef {
		return &LengthMismatchError{"c", nCoef, len(c)}
	}
	clamped := end.Kind == BsplineEndClamped
	if clamped {
		if err := checkClampedEnds(end, h); err != nil {
			return err
		}
	}
	fillEndKnots(t, x, k, nCoef, plain)
	return interpolateCore(t, x, y, k, clamped, end.Left, end.Right, c, work)
}

// BsplineLeastSquares writes into c the coefficients of the spline on knots t that
// minimises the sum of squared errors at (x, y). x is non-decreasing with at least
// n=len(t)-k-1 points inside [t_k, t_n] and meets the Schoenberg-Whitney conditions.
// work needs BsplineWorkLen(n,k) values. Errors: as BsplineInterpolateKnots, TooFewPointsError named x.
func BsplineLeastSquares[T Float](t, x, y []T, k int, c, work []T) error {
	n, err := checkKnots(t, k)
	if err != nil {
		return err
	}
	if len(x) < n {
		return &TooFewPointsError{"x", len(x), n}
	}
	if err := CheckValues("x", x, len(x)); err != nil {
		return err
	}
	if err := CheckValues("y", y, len(x)); err != nil {
		return err
	}
	for i := 1; i < len(x); i++ {
		if x[i] < x[i-1] {
			return &NotIncreasingError{"x", i}
		}
	}
	if x[0] < t[k] || x[len(x)-1] > t[n] {
		return &OutsideGridError{}
	}
	if len(c) != n {
		return &LengthMismatchError{"c", n, len(c)}
	}
	if err := checkWork(work, n, k); err != nil {
		return err
	}
	if err := schoenbergWhitney(t, x, k, n); err != nil {
		return err
	}
	work = work[:BsplineWorkLen(n, k)]
	clear(work)
	rhs0 := n * (3*k + 1)
	for m, xm := range x {
		i := bsplineSpan(t, k, n, xm)
		b := basisLocal(t, k, i, xm)
		for p := 0; p <= k; p++ {
			for q := 0; q <= k; q++ {
				idx, err := bandPos(i-k+p, i-k+q, k)
				if err != nil {
					return err
				}
				work[idx] += T(b[p] * b[q])
			}
			work[rhs0+i-k+p] += T(b[p] * y[m])
		}
	}
	if err := solveBanded(work, n, k); err != nil {
		return err
	}
	copy(c, work[rhs0:rhs0+n])
	return allFinite("c", c)
}
