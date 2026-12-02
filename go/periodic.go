package interp

// PeriodicSplineSlopes writes the slopes d of the periodic C2 cubic spline, in y per x unit.
// With h_i=x[i+1]-x[i] and secants s_i, each cyclic row is
// h_i d[i-1] + 2(h_left+h_i) d[i] + h_left d[i+1] = 3(h_i s_left + h_left s_i).
// The last slope equals the first. Two unknowns use Cramer's rule; larger systems use
// Sherman-Morrison with gamma=-b_0 and a shared Thomas sweep for two right sides.
// x has length n>=3 (finite, increasing); y has length n and y[0]==y[n-1];
// d has length n; work needs at least 2*n elements and is overwritten.
// Checks in order: x, y, the endpoint values, d, work.
// Errors: TooFewPointsError, NotFiniteError, NotIncreasingError, LengthMismatchError
// (y or d), InvalidInputError named y (endpoints differ), BufferTooShortError named work,
// OutOfRangeError named d (a computed slope is not finite).
func PeriodicSplineSlopes[T Float](x []T, y []T, work []T, d []T) error {
	if err := CheckGrid("x", x, 3); err != nil {
		return err
	}
	n := len(x)
	if err := CheckValues("y", y, n); err != nil {
		return err
	}
	if y[0] != y[n-1] {
		return &InvalidInputError{"y", "endpoint values must be equal"}
	}
	if len(d) != n {
		return &LengthMismatchError{"d", n, len(d)}
	}
	if len(work) < 2*n {
		return &BufferTooShortError{"work", 2 * n, len(work)}
	}
	m := n - 1
	a0, b0, c0, r0 := periodicRow(x, y, 0)
	al, bl, cl, rl := periodicRow(x, y, m-1)
	if m == 2 {
		p, q := c0+a0, al+cl
		det := T(b0*bl) - T(p*q)
		d[0] = (T(r0*bl) - T(p*rl)) / det
		d[1] = (T(b0*rl) - T(q*r0)) / det
	} else {
		periodicSolve(x, y, work[:2*n], d, [4]T{a0, b0, c0, r0}, cl)
	}
	d[n-1] = d[0]
	for _, q := range d {
		if !isFinite(q) {
			return &OutOfRangeError{"d"}
		}
	}
	return nil
}

func periodicSolve[T Float](x, y, work, d []T, first [4]T, cl T) {
	n := len(x)
	m := n - 1
	a0, b0, c0, r0 := first[0], first[1], first[2], first[3]
	gamma := -b0
	cp, z := work[:n], work[n:]
	den := b0 - gamma
	cp[0], d[0], z[0] = c0/den, r0/den, gamma/den
	for i := 1; i < m; i++ {
		a, b, c, r := periodicRow(x, y, i)
		super, u := c, T(0)
		if i == m-1 {
			b -= T(a0*cl) / gamma
			super, u = 0, cl
		}
		den := b - T(a*cp[i-1])
		cp[i] = super / den
		d[i] = (r - T(a*d[i-1])) / den
		z[i] = (u - T(a*z[i-1])) / den
	}
	for i := m - 2; i >= 0; i-- {
		d[i] -= T(cp[i] * d[i+1])
		z[i] -= T(cp[i] * z[i+1])
	}
	fact := (d[0] + T(a0*d[m-1])/gamma) / (1 + z[0] + T(a0*z[m-1])/gamma)
	for i := 0; i < m; i++ {
		d[i] -= T(fact * z[i])
	}
}

// periodicRow returns the four coefficients of row i; the left piece wraps at the first knot.
func periodicRow[T Float](x, y []T, i int) (a, b, c, r T) {
	left := i - 1
	if i == 0 {
		left = len(x) - 2
	}
	h := x[i+1] - x[i]
	hl := x[left+1] - x[left]
	s := (y[i+1] - y[i]) / h
	sl := (y[left+1] - y[left]) / hl
	return h, T(2 * (hl + h)), hl, T(3 * (T(h*sl) + T(hl*s)))
}
