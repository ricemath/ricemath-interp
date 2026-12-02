package interp

// Extrapolate selects behavior outside [x_0,x_(n-1)] in coordinate units.
// Its zero value returns OutsideGridError; EndPiece continues the end polynomial.
type Extrapolate int

const (
	// ExtrapolateError rejects points outside the closed grid interval.
	ExtrapolateError Extrapolate = iota
	// ExtrapolateEndPiece continues the first or last polynomial piece.
	ExtrapolateEndPiece
)

// String returns the rule's name; it has no units and returns no error.
func (e Extrapolate) String() string {
	switch e {
	case ExtrapolateError:
		return "Error"
	case ExtrapolateEndPiece:
		return "EndPiece"
	default:
		return "Extrapolate(unknown)"
	}
}

// CheckGrid requires len(x)>=minPoints and finite x_i>x_(i-1), in one
// coordinate unit. It returns TooFewPointsError first, then NotFiniteError
// or NotIncreasingError at the first failing index, with the supplied name.
func CheckGrid[T Float](name string, x []T, minPoints int) error {
	if len(x) < minPoints {
		return &TooFewPointsError{name, len(x), minPoints}
	}
	for i, v := range x {
		if !isFinite(v) {
			return &NotFiniteError{name, i}
		}
		if i > 0 && v <= x[i-1] {
			return &NotIncreasingError{name, i}
		}
	}
	return nil
}

// CheckValues requires len(v)==length and finite values in any one unit.
// It returns LengthMismatchError first, then NotFiniteError at the first
// nonfinite index, with the supplied name.
func CheckValues[T Float](name string, v []T, length int) error {
	if len(v) != length {
		return &LengthMismatchError{name, length, len(v)}
	}
	for i, q := range v {
		if !isFinite(q) {
			return &NotFiniteError{name, i}
		}
	}
	return nil
}

// FindInterval returns i for x_i<=t<x_(i+1), with interior knots on their
// right piece and endpoints clamped to [0,n-2]. x and t share a unit.
// It returns no error; short grids and NaN t give 0. Validate x first.
func FindInterval[T Float](x []T, t T) int {
	n := len(x)
	if n < 2 || t < x[0] {
		return 0
	}
	if t >= x[n-1] {
		return n - 2
	}
	lo, hi := 0, n-1
	for hi-lo > 1 {
		mid := lo + (hi-lo)/2
		if x[mid] <= t {
			lo = mid
		} else {
			hi = mid
		}
	}
	return lo
}

func locate[T Float](name string, x []T, t T, ext Extrapolate) (int, error) {
	if err := checkPoint(name, t); err != nil {
		return 0, err
	}
	if ext == ExtrapolateError && (t < x[0] || t > x[len(x)-1]) {
		return 0, &OutsideGridError{}
	}
	return FindInterval(x, t), nil
}
