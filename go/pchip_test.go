package interp

import (
	"errors"
	"math"
	"reflect"
	"testing"
)

func pchipCurve[T Float](in replayInput[T]) (PiecewiseCubic[T], error) {
	d := make([]T, len(in.x))
	if err := PchipSlopes(in.x, in.y, d); err != nil {
		return PiecewiseCubic[T]{}, err
	}
	return NewPiecewiseCubic(in.x, in.y, d, in.ext)
}

func pchipReplays[T Float](t *testing.T) {
	t.Helper()
	s := replaySlopes(t, "pchip", func(in replayInput[T]) ([]T, error) {
		d := make([]T, len(in.x))
		err := PchipSlopes(in.x, in.y, d)
		return d, err
	})
	p := replayPoints(t, "pchip", func(in replayInput[T]) ([3]T, error) {
		c, err := pchipCurve(in)
		if err != nil {
			return [3]T{}, err
		}
		return c.Eval(in.t)
	})
	r := replayIntegrals(t, "pchip", func(in replayInput[T]) (T, error) {
		c, err := pchipCurve(in)
		if err != nil {
			return 0, err
		}
		return c.Integral(in.a, in.b)
	})
	se, pe, n := 6, 23, 66
	if is32[T]() {
		se, pe, n = 7, 36, 56
	}
	equal(t, []int{s.rows, s.errorRows, p.rows, p.errorRows, r.rows, r.errorRows}, []int{17, se, 204, pe, n, 11})
	t.Logf("slopes: %+v; points: %+v; integrals: %+v", s, p, r)
}

func TestPchipSlopesReplays(t *testing.T) {
	t.Run("f64", pchipReplays[float64])
	t.Run("f32", pchipReplays[float32])
}

func pchipCase[T Float](t *testing.T, name string) replayInput[T] {
	t.Helper()
	for _, r := range rowsOf[T]("slopes", "pchip") {
		if r["case"] == name {
			return input[T](r, 1, 1)
		}
	}
	t.Fatal("missing case", name)
	return replayInput[T]{}
}

func pchipMonotone[T Float](t *testing.T) {
	t.Helper()
	in := pchipCase[T](t, "06-monotone-steep")
	c := must(pchipCurve(in))
	previous := in.y[0]
	for i := 0; i < len(in.x)-1; i++ {
		for j := 1; j <= 64; j++ {
			q := in.x[i] + T((in.x[i+1]-in.x[i])*T(j))/64
			v := must(c.Value(q))
			if v < previous {
				t.Fatalf("piece %d sample %d: %v < %v", i, j, v, previous)
			}
			previous = v
		}
	}
}

func pchipFlatAndSignChanges[T Float](t *testing.T) {
	t.Helper()
	in := pchipCase[T](t, "05-flat-and-sign-changes")
	d := make([]T, len(in.x))
	equal(t, PchipSlopes(in.x, in.y, d), nil)
	c := must(NewPiecewiseCubic(in.x, in.y, d, ExtrapolateError))
	for j := 0; j < 16; j++ {
		equal(t, must(c.Value(1+T(2*T(j))/15)), T(1))
	}
	for i := 1; i < len(in.x)-1; i++ {
		left := (in.y[i] - in.y[i-1]) / (in.x[i] - in.x[i-1])
		right := (in.y[i+1] - in.y[i]) / (in.x[i+1] - in.x[i])
		if left == 0 || right == 0 || (left > 0) != (right > 0) {
			equal(t, d[i], T(0))
		}
	}
}

func pchipTwoPointsAndLength[T Float](t *testing.T) {
	t.Helper()
	x, y, d := []T{0, 2}, []T{1, 5}, make([]T, 2)
	equal(t, PchipSlopes(x, y, d), nil)
	equal(t, d, []T{2, 2})
	c := must(NewPiecewiseCubic(x, y, d, ExtrapolateEndPiece))
	line := must(NewLinear(x, y, ExtrapolateEndPiece))
	for j := 0; j <= 32; j++ {
		q := T(j)/8 - 1
		equal(t, must(c.Value(q)), must(line.Value(q)))
		equal(t, must(c.Eval(q)), [3]T{must(line.Value(q)), 2, 0})
	}
	for _, n := range []int{0, 1, 3} {
		equal(t, PchipSlopes(x, y, make([]T, n)), &LengthMismatchError{"d", 2, n})
	}
}

func TestPchipSlopesProperties(t *testing.T) {
	t.Run("monotone_f64", pchipMonotone[float64])
	t.Run("monotone_f32", pchipMonotone[float32])
	t.Run("flat_and_sign_changes_f64", pchipFlatAndSignChanges[float64])
	t.Run("flat_and_sign_changes_f32", pchipFlatAndSignChanges[float32])
	t.Run("two_points_and_length_f64", pchipTwoPointsAndLength[float64])
	t.Run("two_points_and_length_f32", pchipTwoPointsAndLength[float32])
}

func TestPchipSlopesErrors(t *testing.T) {
	unit, nan := []float64{0, 1}, math.NaN()
	for _, tc := range []struct {
		x, y, d []float64
		want    error
	}{
		{nil, nil, nil, &TooFewPointsError{"x", 0, 2}},
		{[]float64{0, nan}, nil, nil, &NotFiniteError{"x", 1}},
		{[]float64{1, 1}, nil, nil, &NotIncreasingError{"x", 1}},
		{unit, nil, nil, &LengthMismatchError{"y", 2, 0}},
		{unit, []float64{nan, 0}, nil, &NotFiniteError{"y", 0}},
		{unit, unit, nil, &LengthMismatchError{"d", 2, 0}},
		{[]float64{0, math.SmallestNonzeroFloat64}, unit, make([]float64, 2), &OutOfRangeError{"d"}},
	} {
		err := PchipSlopes(tc.x, tc.y, tc.d)
		target := reflect.New(reflect.TypeOf(tc.want))
		if !errors.As(err, target.Interface()) {
			t.Fatalf("errors.As(%v, %T) failed", err, tc.want)
		}
		equal(t, target.Elem().Interface(), tc.want)
	}
	// Output entries are overwritten, not validated as input slopes.
	d := []float64{nan, nan}
	equal(t, PchipSlopes(unit, unit, d), nil)
	equal(t, d, []float64{1, 1})
}
