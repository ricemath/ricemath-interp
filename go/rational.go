package interp

// FloaterHormannWeights writes the Floater-Hormann weights of the knots x, degree d, to w.
// x needs at least 2 finite, increasing knots (any unit); d is in [0, len(x)-1]; w needs
// len(x) entries. Each factor is scaled by the mean step, so the weights are in units of
// 1/x^d scaled by that step and only their ratios matter.
// Errors: TooFewPointsError, NotFiniteError, NotIncreasingError for x; InvalidInputError
// named d when d is out of range; BufferTooShortError named w.
func FloaterHormannWeights[T Float](x []T, d int, w []T) error {
	if err := CheckGrid("x", x, 2); err != nil {
		return err
	}
	n := len(x) - 1
	if d < 0 || d > n {
		return &InvalidInputError{"d", "the degree must be in [0, len(x)-1]"}
	}
	if len(w) < len(x) {
		return &BufferTooShortError{"w", len(x), len(w)}
	}
	h := (x[n] - x[0]) / T(n)
	for k := 0; k <= n; k++ {
		lo := k - d
		if lo < 0 {
			lo = 0
		}
		hi := k
		if n-d < hi {
			hi = n - d
		}
		var sum T
		for i := lo; i <= hi; i++ {
			p := T(1)
			for j := i; j <= i+d; j++ {
				if j != k {
					p = p * (h / (x[k] - x[j]))
				}
			}
			if i%2 == 0 {
				sum += p
			} else {
				sum -= p
			}
		}
		w[k] = sum
	}
	return nil
}

func checkRationalEval[T Float](x, y, w []T, t T, extrapolate Extrapolate) error {
	if err := CheckGrid("x", x, 2); err != nil {
		return err
	}
	if err := CheckValues("y", y, len(x)); err != nil {
		return err
	}
	if err := CheckValues("w", w, len(x)); err != nil {
		return err
	}
	if !isFinite(t) {
		return &NotFiniteError{"t", 0}
	}
	if extrapolate == ExtrapolateError && (t < x[0] || t > x[len(x)-1]) {
		return &OutsideGridError{}
	}
	return nil
}

// BarycentricRationalEval returns r(t)=(sum w_k y_k/(t-x_k))/(sum w_k/(t-x_k)), in y units.
// At a knot the result is y_k exactly. t and x share a unit; w comes from
// FloaterHormannWeights for the same x. Outside [x_0,x_n], ExtrapolateError fails and
// ExtrapolateEndPiece continues the rational formula.
// Errors: those of x, y, w (TooFewPoints, NotFinite, NotIncreasing, LengthMismatch),
// NotFiniteError named t, OutsideGridError, InvalidInputError named w when the weights sum to zero.
func BarycentricRationalEval[T Float](x, y, w []T, t T, extrapolate Extrapolate) (T, error) {
	if err := checkRationalEval(x, y, w, t, extrapolate); err != nil {
		return 0, err
	}
	var num, den T
	for k := range x {
		dt := t - x[k]
		if dt == 0 {
			return y[k], nil
		}
		a := w[k] / dt
		num += a * y[k]
		den += a
	}
	if den == 0 {
		return 0, &InvalidInputError{"w", "the weights sum to zero at t"}
	}
	return num / den, nil
}

// BarycentricRationalDerivative returns r'(t), in y per x units, for the interpolant of
// BarycentricRationalEval. At a knot it uses the closed form for that knot.
// Errors: those of BarycentricRationalEval; InvalidInputError named w when the weight at a knot is zero.
func BarycentricRationalDerivative[T Float](x, y, w []T, t T, extrapolate Extrapolate) (T, error) {
	if err := checkRationalEval(x, y, w, t, extrapolate); err != nil {
		return 0, err
	}
	n := len(x) - 1
	for i := 0; i <= n; i++ {
		if t == x[i] {
			if w[i] == 0 {
				return 0, &InvalidInputError{"w", "the weight at the knot is zero"}
			}
			var s T
			for k := 0; k <= n; k++ {
				if k != i {
					s += w[k] * (y[i] - y[k]) / (x[i] - x[k])
				}
			}
			return -s / w[i], nil
		}
	}
	r, err := BarycentricRationalEval(x, y, w, t, ExtrapolateEndPiece)
	if err != nil {
		return 0, err
	}
	var num, den T
	for k := 0; k <= n; k++ {
		dt := t - x[k]
		num += w[k] * (r - y[k]) / (dt * dt)
		den += w[k] / dt
	}
	return num / den, nil
}

// FloaterHormann computes the weights into w (len(x) entries) and returns r(t), in y units.
// Errors: those of FloaterHormannWeights, then those of BarycentricRationalEval.
func FloaterHormann[T Float](x, y []T, d int, w []T, t T, extrapolate Extrapolate) (T, error) {
	if err := FloaterHormannWeights(x, d, w); err != nil {
		return 0, err
	}
	return BarycentricRationalEval(x, y, w[:len(x)], t, extrapolate)
}
