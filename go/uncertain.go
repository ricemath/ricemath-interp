package interp

// Values with standard uncertainty. A result is the value S(xq) and its
// standard uncertainty u(S), from first-order propagation S = sum_i L_i y_i
// with the influence weights L_i (dimensionless). Units: y and u_y in Y, x, xq
// and u_xq in X, a covariance in Y^2. A cov slice is n*n values, row-major.

func uInvalid(name, reason string) error { return &InvalidInputError{name, reason} }

func uCheckU[T Float](name string, u []T, n int) error {
	if err := CheckValues(name, u, n); err != nil {
		return err
	}
	for _, v := range u {
		if v < 0 {
			return uInvalid(name, "an uncertainty must not be negative")
		}
	}
	return nil
}

func uCheckScalar[T Float](name string, v T, nonNegative bool) error {
	if !isFinite(v) || (nonNegative && v < 0) {
		return uInvalid(name, "must be finite (and not negative for an uncertainty)")
	}
	return nil
}

func uNeedWork[T Float](work []T, needed int) error {
	if len(work) < needed {
		return &BufferTooShortError{"work", needed, len(work)}
	}
	return nil
}

func uFinish[T Float](v T) T {
	if v > 0 {
		return sqrt(v)
	}
	return 0
}

func uCell[T Float](x []T, q T) (i int, frac T, err error) {
	if err := uCheckScalar("xq", q, false); err != nil {
		return 0, 0, err
	}
	n := len(x)
	if q < x[0] || q > x[n-1] {
		return 0, 0, &OutsideGridError{}
	}
	i = FindInterval(x, q)
	return i, (q - x[i]) / (x[i+1] - x[i]), nil
}

// InfluenceWeightsLinear writes into out the weights L_i of the linear
// interpolant at xq (two nonzero values). len(out) == len(x); xq in the grid.
// Errors: TooFewPointsError, NotFiniteError, NotIncreasingError,
// LengthMismatchError, InvalidInputError, OutsideGridError.
func InfluenceWeightsLinear[T Float](x []T, xq T, out []T) error {
	if err := CheckGrid("x", x, 2); err != nil {
		return err
	}
	if len(out) != len(x) {
		return &LengthMismatchError{"out", len(x), len(out)}
	}
	i, t, err := uCell(x, xq)
	if err != nil {
		return err
	}
	for k := range out {
		out[k] = 0
	}
	out[i], out[i+1] = 1-t, t
	return nil
}

// InfluenceWeightsCubic writes into out the weights of the cubic spline with
// end at xq, one tridiagonal solve for each unit vector. len(work) >= 3*len(x).
// Errors as InfluenceWeightsLinear, plus BufferTooShortError.
func InfluenceWeightsCubic[T Float](x []T, end EndCondition[T], xq T, out, work []T) error {
	if err := CheckGrid("x", x, 2); err != nil {
		return err
	}
	n := len(x)
	if len(out) != n {
		return &LengthMismatchError{"out", n, len(out)}
	}
	if err := uNeedWork(work, 3*n); err != nil {
		return err
	}
	if err := uCheckScalar("xq", xq, false); err != nil {
		return err
	}
	e, d, scr := work[:n], work[n:2*n], work[2*n:3*n]
	eval := func() (T, error) {
		if err := CubicSplineSlopes(x, e, end, scr, d); err != nil {
			return 0, err
		}
		c, err := NewPiecewiseCubic(x, e, d, ExtrapolateError)
		if err != nil {
			return 0, err
		}
		return c.Value(xq)
	}
	for i := range e {
		e[i] = 0
	}
	offset, err := eval()
	if err != nil {
		return err
	}
	for j := 0; j < n; j++ {
		for i := range e {
			e[i] = 0
		}
		e[j] = 1
		v, err := eval()
		if err != nil {
			return err
		}
		out[j] = v - offset
	}
	return nil
}

func uVarCov[T Float](w, cov []T, n int) (T, error) {
	if len(cov) != n*n {
		return 0, &LengthMismatchError{"cov", n * n, len(cov)}
	}
	if err := CheckValues("cov", cov, n*n); err != nil {
		return 0, err
	}
	var total T
	for i := 0; i < n; i++ {
		row := cov[i*n : (i+1)*n]
		var inner T
		for j, c := range row {
			inner += c * w[j]
		}
		if row[i] < 0 {
			return 0, uInvalid("cov", "a variance on the diagonal must not be negative")
		}
		total += w[i] * inner
	}
	return total, nil
}

func uVarIndependent[T Float](w, u []T) T {
	var acc T
	for i, wi := range w {
		acc += (wi * u[i]) * (wi * u[i])
	}
	return acc
}

// LinearU returns the linear interpolant at xq and its standard uncertainty
// for independent y errors u_y. Errors as InfluenceWeightsLinear, plus
// InvalidInputError for a negative u_y.
func LinearU[T Float](x, y, uY []T, xq T) (value, uncertainty T, err error) {
	return LinearUXq(x, y, uY, xq, 0)
}

// LinearUCov is LinearU for a covariance matrix cov of y (n*n, row-major).
func LinearUCov[T Float](x, y, cov []T, xq T) (value, uncertainty T, err error) {
	if err = CheckGrid("x", x, 2); err != nil {
		return
	}
	n := len(x)
	if err = CheckValues("y", y, n); err != nil {
		return
	}
	line, err := NewLinear(x, y, ExtrapolateError)
	if err != nil {
		return
	}
	if value, err = line.Value(xq); err != nil {
		return
	}
	i := FindInterval(x, xq)
	t := (xq - x[i]) / (x[i+1] - x[i])
	a, b := 1-t, t
	if len(cov) != n*n {
		return 0, 0, &LengthMismatchError{"cov", n * n, len(cov)}
	}
	if cerr := CheckValues("cov", cov, n*n); cerr != nil {
		return 0, 0, cerr
	}
	c := func(r, s int) T { return cov[r*n+s] }
	if c(i, i) < 0 || c(i+1, i+1) < 0 {
		return 0, 0, uInvalid("cov", "a variance on the diagonal must not be negative")
	}
	v := a*a*c(i, i) + b*b*c(i+1, i+1) + a*b*(c(i, i+1)+c(i+1, i))
	return value, uFinish(v), nil
}

// LinearUXq is LinearU with an uncertain xq (standard uncertainty uXq in X,
// not negative): the term (slope*uXq)^2 is added to the variance.
func LinearUXq[T Float](x, y, uY []T, xq, uXq T) (value, uncertainty T, err error) {
	if err = CheckGrid("x", x, 2); err != nil {
		return
	}
	n := len(x)
	if err = CheckValues("y", y, n); err != nil {
		return
	}
	if err = uCheckU("u_y", uY, n); err != nil {
		return
	}
	if err = uCheckScalar("u_xq", uXq, true); err != nil {
		return
	}
	line, err := NewLinear(x, y, ExtrapolateError)
	if err != nil {
		return
	}
	if value, err = line.Value(xq); err != nil {
		return
	}
	slope, err := line.Derivative(xq)
	if err != nil {
		return
	}
	i := FindInterval(x, xq)
	t := (xq - x[i]) / (x[i+1] - x[i])
	a, b := (1-t)*uY[i], t*uY[i+1]
	v := a*a + b*b + (slope*uXq)*(slope*uXq)
	return value, uFinish(v), nil
}

// CovarianceBetweenLinear returns the covariance (Y^2) of the linear
// interpolant at xq1 and xq2 for independent y errors u_y.
func CovarianceBetweenLinear[T Float](x, uY []T, xq1, xq2 T) (T, error) {
	if err := CheckGrid("x", x, 2); err != nil {
		return 0, err
	}
	n := len(x)
	if err := uCheckU("u_y", uY, n); err != nil {
		return 0, err
	}
	i1, t1, err := uCell(x, xq1)
	if err != nil {
		return 0, err
	}
	i2, t2, err := uCell(x, xq2)
	if err != nil {
		return 0, err
	}
	l := func(k, i int, t T) T {
		switch k {
		case i:
			return 1 - t
		case i + 1:
			return t
		}
		return 0
	}
	lo, hi := min(i1, i2), min(max(i1, i2)+1, n-1)
	var total T
	for k := lo; k <= hi; k++ {
		total += l(k, i1, t1) * l(k, i2, t2) * (uY[k] * uY[k])
	}
	return total, nil
}

func uCubicValue[T Float](x, y []T, end EndCondition[T], xq T, scratch []T) (value, slope T, err error) {
	n := len(x)
	d, scr := scratch[:n], scratch[n:2*n]
	if err := CubicSplineSlopes(x, y, end, scr, d); err != nil {
		return 0, 0, err
	}
	c, err := NewPiecewiseCubic(x, y, d, ExtrapolateError)
	if err != nil {
		return 0, 0, err
	}
	value, err = c.Value(xq)
	if err != nil {
		return 0, 0, err
	}
	slope, err = c.Derivative(xq)
	return value, slope, err
}

// CubicU returns the cubic spline value at xq and its standard uncertainty for
// independent y errors. len(work) >= 4*len(x).
func CubicU[T Float](x, y, uY []T, end EndCondition[T], xq T, work []T) (value, uncertainty T, err error) {
	return CubicUXq(x, y, uY, end, xq, 0, work)
}

// CubicUCov is CubicU for a covariance matrix cov of y (n*n, row-major).
func CubicUCov[T Float](x, y, cov []T, end EndCondition[T], xq T, work []T) (value, uncertainty T, err error) {
	if err = CheckGrid("x", x, 2); err != nil {
		return
	}
	n := len(x)
	if err = CheckValues("y", y, n); err != nil {
		return
	}
	if err = uNeedWork(work, 4*n); err != nil {
		return
	}
	w, rest := work[:n], work[n:]
	if err = InfluenceWeightsCubic(x, end, xq, w, rest); err != nil {
		return
	}
	if value, _, err = uCubicValue(x, y, end, xq, rest); err != nil {
		return
	}
	v, err := uVarCov(w, cov, n)
	if err != nil {
		return 0, 0, err
	}
	return value, uFinish(v), nil
}

// CubicUXq is CubicU with an uncertain xq (uXq in X, not negative).
func CubicUXq[T Float](x, y, uY []T, end EndCondition[T], xq, uXq T, work []T) (value, uncertainty T, err error) {
	if err = CheckGrid("x", x, 2); err != nil {
		return
	}
	n := len(x)
	if err = CheckValues("y", y, n); err != nil {
		return
	}
	if err = uCheckU("u_y", uY, n); err != nil {
		return
	}
	if err = uCheckScalar("u_xq", uXq, true); err != nil {
		return
	}
	if err = uNeedWork(work, 4*n); err != nil {
		return
	}
	w, rest := work[:n], work[n:]
	if err = InfluenceWeightsCubic(x, end, xq, w, rest); err != nil {
		return
	}
	var slope T
	if value, slope, err = uCubicValue(x, y, end, xq, rest); err != nil {
		return
	}
	v := uVarIndependent(w, uY) + (slope*uXq)*(slope*uXq)
	return value, uFinish(v), nil
}

// CovarianceBetweenCubic returns the covariance (Y^2) of the cubic spline at
// xq1 and xq2 for independent y errors. len(work) >= 5*len(x).
func CovarianceBetweenCubic[T Float](x, uY []T, end EndCondition[T], xq1, xq2 T, work []T) (T, error) {
	if err := CheckGrid("x", x, 2); err != nil {
		return 0, err
	}
	n := len(x)
	if err := uCheckU("u_y", uY, n); err != nil {
		return 0, err
	}
	if err := uNeedWork(work, 5*n); err != nil {
		return 0, err
	}
	w1, w2, rest := work[:n], work[n:2*n], work[2*n:]
	if err := InfluenceWeightsCubic(x, end, xq1, w1, rest); err != nil {
		return 0, err
	}
	if err := InfluenceWeightsCubic(x, end, xq2, w2, rest); err != nil {
		return 0, err
	}
	var total T
	for i := range w1 {
		total += w1[i] * w2[i] * (uY[i] * uY[i])
	}
	return total, nil
}

func uRuleValue[T Float](akima bool, x, y, d []T, xq T) (T, error) {
	var err error
	if akima {
		err = AkimaSlopes(x, y, d)
	} else {
		err = PchipSlopes(x, y, d)
	}
	if err != nil {
		return 0, err
	}
	c, err := NewPiecewiseCubic(x, y, d, ExtrapolateError)
	if err != nil {
		return 0, err
	}
	return c.Value(xq)
}

// uRuleSweep sums the squared central-difference effects of each y error near xq and
// reports a slope-rule switch inside the uncertainty.
func uRuleSweep[T Float](akima bool, x, y, uY []T, xq, s0 T, work []T) (acc T, ruleSwitch bool, err error) {
	n := len(x)
	yp, d := work[:n], work[n:2*n]
	i := FindInterval(x, xq)
	reach := 2
	if akima {
		reach = 3
	}
	lo, hi := max(i-(reach-1), 0), min(i+reach, n-1)
	tenth, noise := T(0.1), T(1e3)*epsilon[T]()
	for j := lo; j <= hi; j++ {
		yj, uj := y[j], uY[j]
		if uj == 0 {
			continue
		}
		copy(yp, y)
		yp[j] = yj + uj
		sp, e := uRuleValue(akima, x, yp, d, xq)
		if e != nil {
			return 0, false, e
		}
		yp[j] = yj - uj
		sm, e := uRuleValue(akima, x, yp, d, xq)
		if e != nil {
			return 0, false, e
		}
		fwd, bwd := (sp-s0)/uj, (s0-sm)/uj
		cen := (sp - sm) / (2 * uj)
		acc += (cen * uj) * (cen * uj)
		diff, big := abs(fwd-bwd), max(abs(fwd), abs(bwd))
		floor := noise * (abs(s0) + abs(sp) + abs(sm)) / uj
		if diff > tenth*big && diff > floor {
			ruleSwitch = true
		}
	}
	return acc, ruleSwitch, nil
}

func uRule[T Float](akima bool, x, y, uY []T, xq, uXq T, work []T) (value, uncertainty T, ruleSwitch bool, err error) {
	if err = CheckGrid("x", x, 2); err != nil {
		return
	}
	n := len(x)
	if err = CheckValues("y", y, n); err != nil {
		return
	}
	if err = uCheckU("u_y", uY, n); err != nil {
		return
	}
	if err = uCheckScalar("u_xq", uXq, true); err != nil {
		return
	}
	if err = uCheckScalar("xq", xq, false); err != nil {
		return
	}
	if err = uNeedWork(work, 3*n); err != nil {
		return
	}
	d0 := work[2*n : 3*n]
	if akima {
		err = AkimaSlopes(x, y, d0)
	} else {
		err = PchipSlopes(x, y, d0)
	}
	if err != nil {
		return
	}
	base, err := NewPiecewiseCubic(x, y, d0, ExtrapolateError)
	if err != nil {
		return
	}
	s0, err := base.Value(xq)
	if err != nil {
		return
	}
	slope, err := base.Derivative(xq)
	if err != nil {
		return
	}
	acc, ruleSwitch, err := uRuleSweep(akima, x, y, uY, xq, s0, work)
	if err != nil {
		return 0, 0, false, err
	}
	v := acc + (slope*uXq)*(slope*uXq)
	return s0, uFinish(v), ruleSwitch, nil
}

// PchipU returns the PCHIP value at xq, its standard uncertainty for
// independent y errors, and ruleSwitch, true when the slope rule changes branch
// inside the uncertainty so that first-order propagation is weak.
// len(work) >= 3*len(x).
func PchipU[T Float](x, y, uY []T, xq T, work []T) (value, uncertainty T, ruleSwitch bool, err error) {
	return uRule(false, x, y, uY, xq, 0, work)
}

// PchipUXq is PchipU with an uncertain xq (uXq in X, not negative).
func PchipUXq[T Float](x, y, uY []T, xq, uXq T, work []T) (value, uncertainty T, ruleSwitch bool, err error) {
	return uRule(false, x, y, uY, xq, uXq, work)
}

// AkimaU is PchipU for the Akima slope rule.
func AkimaU[T Float](x, y, uY []T, xq T, work []T) (value, uncertainty T, ruleSwitch bool, err error) {
	return uRule(true, x, y, uY, xq, 0, work)
}

// AkimaUXq is AkimaU with an uncertain xq (uXq in X, not negative).
func AkimaUXq[T Float](x, y, uY []T, xq, uXq T, work []T) (value, uncertainty T, ruleSwitch bool, err error) {
	return uRule(true, x, y, uY, xq, uXq, work)
}
