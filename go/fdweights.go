package interp

// Finite-difference weights and derivatives of sampled data, with uncertainty.
// For distinct nodes and a derivative order m below the number of nodes, the
// weights c_j satisfy sum_j c_j p(x_j) = p^(m)(x0) for every polynomial p of
// degree below the number of nodes. With x in X and y in Y, a weight of order m
// is in 1/X^m and a derivative is in Y/X^m. At most 32 nodes.

const maxFDNodes = 32

// StencilKind selects the nodes of a uniform stencil.
type StencilKind int

// The three stencil kinds.
const (
	StencilCentral StencilKind = iota
	StencilForward
	StencilBackward
)

func fdInvalid(name, reason string) error { return &InvalidInputError{name, reason} }

func fdCheckNodes[T Float](x0 T, nodes []T) error {
	n := len(nodes)
	if n == 0 {
		return &TooFewPointsError{"nodes", 0, 1}
	}
	if n > maxFDNodes {
		return fdInvalid("nodes", "at most 32 nodes")
	}
	if !isFinite(x0) {
		return fdInvalid("x0", "must be finite")
	}
	for i, v := range nodes {
		if !isFinite(v) {
			return &NotFiniteError{"nodes", i}
		}
	}
	for second, v := range nodes {
		for first := 0; first < second; first++ {
			if nodes[first] == v {
				return &DuplicatePointsError{first, second}
			}
		}
	}
	return nil
}

func fdFactorial[T Float](m int) T {
	r := T(1)
	for k := 2; k <= m; k++ {
		r *= T(k)
	}
	return r
}

func fdLagrange[T Float](x0 T, nodes []T, j int, p []T) {
	for i := range p {
		p[i] = 0
	}
	p[0] = 1
	degree := 0
	for i, xi := range nodes {
		if i == j {
			continue
		}
		shift := xi - x0
		den := nodes[j] - xi
		for k := degree + 1; k >= 0; k-- {
			var lower T
			if k > 0 {
				lower = p[k-1]
			}
			p[k] = (lower - shift*p[k]) / den
		}
		degree++
	}
}

func fdCore[T Float](x0 T, nodes []T, m int, out, work []T) {
	scale := fdFactorial[T](m)
	for j := range nodes {
		p := work[:len(nodes)]
		fdLagrange(x0, nodes, j, p)
		out[j] = scale * p[m]
	}
}

func fdAllFinite[T Float](name string, v []T) error {
	for _, q := range v {
		if !isFinite(q) {
			return &OutOfRangeError{name}
		}
	}
	return nil
}

// FdWeights writes into out the weights of the derivative of order
// derivativeOrder at x0 for the nodes, in 1/X^m. nodes has 1 to 32 distinct
// finite values in any order; derivativeOrder < len(nodes); len(out) ==
// len(nodes); len(work) >= len(nodes).
// Errors: TooFewPointsError, InvalidInputError, NotFiniteError,
// DuplicatePointsError, LengthMismatchError (out), BufferTooShortError (work),
// OutOfRangeError.
func FdWeights[T Float](x0 T, nodes []T, derivativeOrder int, out, work []T) error {
	if err := fdCheckNodes(x0, nodes); err != nil {
		return err
	}
	n := len(nodes)
	if derivativeOrder < 0 || derivativeOrder >= n {
		return fdInvalid("derivative_order", "must be below the number of nodes")
	}
	if len(out) != n {
		return &LengthMismatchError{"out", n, len(out)}
	}
	if len(work) < n {
		return &BufferTooShortError{"work", n, len(work)}
	}
	fdCore(x0, nodes, derivativeOrder, out, work)
	return fdAllFinite("out", out)
}

// FdWeightsAllOrders writes the table of weights for the orders 0 to maxOrder:
// row m (of n values) holds the weights of order m. len(out) must be
// (maxOrder+1)*len(nodes). Errors as FdWeights.
func FdWeightsAllOrders[T Float](x0 T, nodes []T, maxOrder int, out []T) error {
	if err := fdCheckNodes(x0, nodes); err != nil {
		return err
	}
	n := len(nodes)
	if maxOrder < 0 || maxOrder >= n {
		return fdInvalid("max_order", "must be below the number of nodes")
	}
	if len(out) != (maxOrder+1)*n {
		return &LengthMismatchError{"out", (maxOrder + 1) * n, len(out)}
	}
	var buffer [maxFDNodes]T
	for j := 0; j < n; j++ {
		p := buffer[:n]
		fdLagrange(x0, nodes, j, p)
		for m := 0; m <= maxOrder; m++ {
			out[m*n+j] = fdFactorial[T](m) * p[m]
		}
	}
	return fdAllFinite("out", out)
}

// FdStencilUniform writes the weights of a stencil for spacing 1 into out and
// returns the number of points (divide by h^m for spacing h). Central:
// derivativeOrder+accuracyOrder-1 points rounded up to odd, nodes -k..k.
// Forward: derivativeOrder+accuracyOrder points, nodes 0..n-1. Backward: nodes
// -(n-1)..0. Errors: InvalidInputError, BufferTooShortError, OutOfRangeError.
func FdStencilUniform[T Float](derivativeOrder, accuracyOrder int, kind StencilKind, out []T) (int, error) {
	if derivativeOrder < 1 {
		return 0, fdInvalid("derivative_order", "must be at least 1")
	}
	if accuracyOrder < 1 {
		return 0, fdInvalid("accuracy_order", "must be at least 1")
	}
	if derivativeOrder+accuracyOrder > maxFDNodes+1 {
		return 0, fdInvalid("accuracy_order", "the stencil has more than 32 points")
	}
	var count, first int
	switch kind {
	case StencilCentral:
		c := derivativeOrder + accuracyOrder - 1
		count = c + (1 - c%2)
		first = -((count - 1) / 2)
	case StencilForward:
		count = derivativeOrder + accuracyOrder
	case StencilBackward:
		count = derivativeOrder + accuracyOrder
		first = -(count - 1)
	default:
		return 0, fdInvalid("kind", "unknown stencil kind")
	}
	if count > maxFDNodes {
		return 0, fdInvalid("accuracy_order", "the stencil has more than 32 points")
	}
	if len(out) < count {
		return 0, &BufferTooShortError{"out", count, len(out)}
	}
	var nodes, work [maxFDNodes]T
	for k := 0; k < count; k++ {
		nodes[k] = T(first + k)
	}
	fdCore(T(0), nodes[:count], derivativeOrder, out[:count], work[:])
	if err := fdAllFinite("out", out[:count]); err != nil {
		return 0, err
	}
	return count, nil
}

func fdCheckSampled[T Float](x, y []T, derivativeOrder, points int) error {
	if err := CheckGrid("x", x, 2); err != nil {
		return err
	}
	if err := CheckValues("y", y, len(x)); err != nil {
		return err
	}
	if points > maxFDNodes {
		return fdInvalid("points", "at most 32 points")
	}
	if points > len(x) {
		return fdInvalid("points", "more than the number of samples")
	}
	if derivativeOrder < 0 || derivativeOrder >= points {
		return fdInvalid("derivative_order", "must be below points")
	}
	return nil
}

func fdCheckUncertainty[T Float](uy []T, n int) error {
	if len(uy) != n {
		return &LengthMismatchError{"u_y", n, len(uy)}
	}
	for _, u := range uy {
		if !isFinite(u) || u < 0 {
			return fdInvalid("u_y", "must be finite and not negative")
		}
	}
	return nil
}

func fdWindow[T Float](x, y, u []T, start int, x0 T, m, points int) (value, sd T) {
	var w, work [maxFDNodes]T
	fdCore(x0, x[start:start+points], m, w[:points], work[:])
	var variance T
	for j := 0; j < points; j++ {
		value += w[j] * y[start+j]
	}
	if u != nil {
		for j := 0; j < points; j++ {
			t := w[j] * u[start+j]
			variance += t * t
		}
	}
	return value, sqrt(variance)
}

func fdCenteredStart(i, n, points int) int {
	s := i - (points-1)/2
	if s < 0 {
		s = 0
	}
	if s > n-points {
		s = n - points
	}
	return s
}

// DerivativeSampled writes into out the derivative of order derivativeOrder
// at each x[i] from the window of points samples around it (Y/X^m). The window
// starts at i-(points-1)/2, moved to stay inside the data. len(out) == len(x).
// Errors: TooFewPointsError, NotFiniteError, NotIncreasingError,
// LengthMismatchError, InvalidInputError, OutOfRangeError.
func DerivativeSampled[T Float](x, y []T, derivativeOrder, points int, out []T) error {
	if err := fdCheckSampled(x, y, derivativeOrder, points); err != nil {
		return err
	}
	n := len(x)
	if len(out) != n {
		return &LengthMismatchError{"out", n, len(out)}
	}
	for i := range out {
		out[i], _ = fdWindow(x, y, nil, fdCenteredStart(i, n, points), x[i], derivativeOrder, points)
	}
	return fdAllFinite("out", out)
}

// DerivativeSampledU is DerivativeSampled with uncertainty: outU[i] is
// sqrt(sum_j c_j^2 u_j^2) for independent samples. uY is finite and not negative.
func DerivativeSampledU[T Float](x, y, uY []T, derivativeOrder, points int, out, outU []T) error {
	if err := fdCheckSampled(x, y, derivativeOrder, points); err != nil {
		return err
	}
	n := len(x)
	if err := fdCheckUncertainty(uY, n); err != nil {
		return err
	}
	if len(out) != n {
		return &LengthMismatchError{"out", n, len(out)}
	}
	if len(outU) != n {
		return &LengthMismatchError{"out_u", n, len(outU)}
	}
	for i := range out {
		out[i], outU[i] = fdWindow(x, y, uY, fdCenteredStart(i, n, points), x[i], derivativeOrder, points)
	}
	if err := fdAllFinite("out", out); err != nil {
		return err
	}
	return fdAllFinite("out_u", outU)
}

func fdAtStart[T Float](x []T, xq T, points int) (int, error) {
	n := len(x)
	if !isFinite(xq) {
		return 0, fdInvalid("xq", "must be finite")
	}
	if xq < x[0] || xq > x[n-1] {
		return 0, &OutsideGridError{}
	}
	k := 0
	for k+1 < n && x[k+1] <= xq {
		k++
	}
	return fdCenteredStart(k, n, points), nil
}

// DerivativeAt returns the derivative of order derivativeOrder at xq, with xq
// in [x_0, x_last], from the window of the interval that holds xq (Y/X^m).
// Errors as DerivativeSampled, plus OutsideGridError.
func DerivativeAt[T Float](x, y []T, xq T, derivativeOrder, points int) (T, error) {
	if err := fdCheckSampled(x, y, derivativeOrder, points); err != nil {
		return 0, err
	}
	start, err := fdAtStart(x, xq, points)
	if err != nil {
		return 0, err
	}
	v, _ := fdWindow(x, y, nil, start, xq, derivativeOrder, points)
	if !isFinite(v) {
		return 0, &OutOfRangeError{"value"}
	}
	return v, nil
}

// DerivativeAtU is DerivativeAt with the standard uncertainty of the result.
func DerivativeAtU[T Float](x, y, uY []T, xq T, derivativeOrder, points int) (value, uncertainty T, err error) {
	if err = fdCheckSampled(x, y, derivativeOrder, points); err != nil {
		return
	}
	if err = fdCheckUncertainty(uY, len(x)); err != nil {
		return
	}
	var start int
	if start, err = fdAtStart(x, xq, points); err != nil {
		return
	}
	value, uncertainty = fdWindow(x, y, uY, start, xq, derivativeOrder, points)
	if !isFinite(value) {
		return 0, 0, &OutOfRangeError{"value"}
	}
	if !isFinite(uncertainty) {
		return 0, 0, &OutOfRangeError{"uncertainty"}
	}
	return
}

// NoiseGain returns sqrt(sum_j c_j^2) for the weights c.
func NoiseGain[T Float](weights []T) T {
	var s T
	for _, c := range weights {
		s += c * c
	}
	return sqrt(s)
}
