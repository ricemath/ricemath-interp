package interp

// AkimaSlopes writes d_i=m_(i-1)+(w2/(w1+w2))*(m_i-m_(i-1)), in y/x units.
// Secants m are extended twice at each end; w1=abs(m_(i+1)-m_i),
// w2=abs(m_(i-1)-m_(i-2)). Zero total weight gives their mean; two knots give a line.
// No allocation. y and d must have len(x). Errors, checked in order: x has
// TooFewPointsError, NotFiniteError or NotIncreasingError; y has
// LengthMismatchError or NotFiniteError; d has LengthMismatchError, then
// OutOfRangeError if any computed slope is nonfinite.
func AkimaSlopes[T Float](x, y, d []T) error { return akimaSlopes(x, y, d, false) }

// MakimaSlopes writes modified Akima slopes in y/x units, with the formula,
// lengths and errors of AkimaSlopes. Each weight additionally includes half
// the absolute sum of its two secants, preserving flat runs. No allocation.
func MakimaSlopes[T Float](x, y, d []T) error { return akimaSlopes(x, y, d, true) }

func akimaSlopes[T Float](x, y, d []T, modified bool) error {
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
	secant := func(j int) T { return (y[j+1] - y[j]) / (x[j+1] - x[j]) }
	if n == 2 {
		d[0] = secant(0)
		d[1] = d[0]
	} else {
		m0, m1 := secant(0), secant(1)
		mm1 := T(2*m0) - m1
		mm2 := T(2*mm1) - m0
		w := [4]T{mm2, mm1, m0, m1}
		for i := 0; i < n-1; i++ {
			d[i] = akimaWeighted(w, modified)
			k := i + 2
			next := T(2*w[3]) - w[2]
			if k+1 < n {
				next = secant(k)
			}
			w = [4]T{w[1], w[2], w[3], next}
		}
		d[n-1] = akimaWeighted(w, modified)
	}
	for _, q := range d {
		if !isFinite(q) {
			return &OutOfRangeError{"d"}
		}
	}
	return nil
}

func akimaWeighted[T Float](w [4]T, modified bool) T {
	w1, w2 := abs(w[3]-w[2]), abs(w[1]-w[0])
	if modified {
		w1 += abs(w[3]+w[2]) / 2
		w2 += abs(w[1]+w[0]) / 2
	}
	sum := w1 + w2
	if sum == 0 {
		return (w[1] + w[2]) / 2
	}
	return w[1] + T((w2/sum)*(w[2]-w[1]))
}
