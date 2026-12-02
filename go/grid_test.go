package interp

import (
	"math"
	"reflect"
	"testing"
)

func TestCheckGridChecksInOrder(t *testing.T) {
	checks := []struct{ got, want error }{
		{CheckGrid("x", []float64{1}, 2), &TooFewPointsError{"x", 1, 2}},
		{CheckGrid("x", []float64{math.NaN()}, 2), &TooFewPointsError{"x", 1, 2}},
		{CheckGrid("x", []float64{0, math.NaN(), 0}, 2), &NotFiniteError{"x", 1}},
		{CheckGrid("y", []float32{0, 2, 1}, 2), &NotIncreasingError{"y", 2}},
		{CheckGrid("x", []float64{0, 0, math.Inf(1)}, 2), &NotIncreasingError{"x", 1}},
		{CheckGrid("x", []float32{-1, 0, 1e30}, 3), nil},
		{CheckValues("y", []float64{1, 2}, 3), &LengthMismatchError{"y", 3, 2}},
		{CheckValues("y", []float64{math.NaN()}, 2), &LengthMismatchError{"y", 2, 1}},
		{CheckValues("y", []float64{1, math.Inf(1)}, 2), &NotFiniteError{"y", 1}},
		{CheckValues("y", []float32{-2, 1}, 2), nil},
	}
	for _, c := range checks {
		if !reflect.DeepEqual(c.got, c.want) { t.Errorf("got %#v, want %#v", c.got, c.want) }
	}
}

func TestFindIntervalRule(t *testing.T) {
	x := []float32{0, 0.5, 1, 3, 3.5}
	for i, v := range []float32{-1, 0, 0.25, 0.5, 0.75, 1, 2.9, 3, 3.5, 8, float32(math.NaN())} {
		want := []int{0, 0, 0, 1, 1, 2, 2, 3, 3, 3, 0}[i]
		if got := FindInterval(x, v); got != want { t.Errorf("t=%v: %d != %d", v, got, want) }
	}
	if FindInterval([]float64{1}, 2) != 0 || FindInterval[float64](nil, 0) != 0 { t.Error("short grid") }
	g := make([]float64, 9)
	for i := range g { g[i] = float64(i*i) }
	for i := 0; i < 8; i++ {
		if FindInterval(g, g[i]) != i || FindInterval(g, (g[i]+g[i+1])/2) != i { t.Errorf("piece %d", i) }
	}
}

func TestExtrapolateOutsideRule(t *testing.T) {
	x := []float64{0, 1, 2}
	for _, c := range []struct { v float64; ext Extrapolate; index int; err error }{
		{2, ExtrapolateError, 1, nil}, {2.5, ExtrapolateError, 0, &OutsideGridError{}},
		{-0.5, ExtrapolateEndPiece, 0, nil}, {math.Inf(1), ExtrapolateEndPiece, 0, &InvalidInputError{"t", "must be finite"}},
	} {
		i, err := locate("t", x, c.v, c.ext)
		if i != c.index || !reflect.DeepEqual(err, c.err) { t.Errorf("%v: %d, %v", c, i, err) }
	}
	var ext Extrapolate
	if ext != ExtrapolateError || ext.String() != "Error" || ExtrapolateEndPiece.String() != "EndPiece" { t.Error("extrapolation names/default") }
}
