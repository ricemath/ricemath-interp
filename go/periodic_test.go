package interp

import (
	"errors"
	"testing"
)

func periodicSolve64[T Float](x, y []T) ([]T, error) {
	d := make([]T, len(x))
	return d, PeriodicSplineSlopes(x, y, make([]T, 2*len(x)), d)
}

func periodicReplays[T Float](t *testing.T) {
	n := map[bool]int{false: 42, true: 37}[is32[T]()]
	curveReplays(t, "spline_periodic", func(in replayInput[T]) ([]T, error) { return periodicSolve64(in.x, in.y) },
		[]int{14, 7, 120, 15, n, 7})
}

func TestPeriodicSplineSlopesReplays(t *testing.T) {
	t.Run("f64", periodicReplays[float64])
	t.Run("f32", periodicReplays[float32])
}

func periodicCase(name string) ([]float64, []float64) {
	for _, r := range rowsOf[float64]("slopes", "spline_periodic") {
		if r["case"] == name {
			return r.list("x"), r.list("y")
		}
	}
	panic("no case " + name)
}

func TestPeriodicSplineSlopesErrors(t *testing.T) {
	x, y := periodicCase("01-three-points")
	d := make([]float64, 3)
	equal(t, PeriodicSplineSlopes(x, y, make([]float64, 5), d), &BufferTooShortError{"work", 6, 5})
	for _, n := range []int{2, 4} {
		equal(t, PeriodicSplineSlopes(x, y, nil, make([]float64, n)), &LengthMismatchError{"d", 3, n})
	}
	equal(t, PeriodicSplineSlopes(x, y, make([]float64, 7), d), nil)
	bad := []float64{y[0], y[1], y[2] + 1}
	err := PeriodicSplineSlopes(x, bad, nil, nil)
	var invalid *InvalidInputError
	equal(t, errors.As(err, &invalid), true)
	equal(t, invalid.Name, "y")
	equal(t, errors.Is(err, ErrInvalidInput), true)
	equal(t, PeriodicSplineSlopes(x[:2], y[:2], nil, nil), &TooFewPointsError{"x", 2, 3})
	equal(t, PeriodicSplineSlopes([]float64{0, 1, 1}, y, nil, nil), &NotIncreasingError{"x", 2})
	equal(t, PeriodicSplineSlopes(x, y[:2], nil, nil), &LengthMismatchError{"y", 3, 2})
}
