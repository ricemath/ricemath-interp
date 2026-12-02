package interp

import (
	"fmt"
	"math"
	"reflect"
	"strings"
	"testing"
)

func equal(t *testing.T, got, want any) {
	t.Helper()
	if !reflect.DeepEqual(got, want) {
		t.Errorf("got %#v, want %#v", got, want)
	}
}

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
		equal(t, c.got, c.want)
	}
}

// replayLine exercises the grid helpers using the Rust linear evaluation formula.
func replayLine[T Float](in replayInput[T]) ([3]T, error) {
	if e := CheckGrid("x", in.x, 2); e != nil {
		return [3]T{}, e
	}
	if e := CheckValues("y", in.y, len(in.x)); e != nil {
		return [3]T{}, e
	}
	i, e := locate("t", in.x, in.t, in.ext)
	if e != nil {
		return [3]T{}, e
	}
	h, dy := in.x[i+1]-in.x[i], in.y[i+1]-in.y[i]
	s := (in.t - in.x[i]) / h
	v := [3]T{in.y[i] + T(s*dy), dy / h, 0}
	if !isFinite(v[0]) || !isFinite(v[1]) {
		return [3]T{}, &OutOfRangeError{"value"}
	}
	return v, nil
}

type replayErrors []string

func (*replayErrors) Helper()                     {}
func (e *replayErrors) Errorf(f string, a ...any) { *e = append(*e, fmt.Sprintf(f, a...)) }

func TestReplayGrid(t *testing.T) {
	t.Logf("float64: %+v", replayPoints(t, "linear", replayLine[float64]))
	t.Logf("float32: %+v", replayPoints(t, "linear", replayLine[float32]))
	var failures replayErrors
	replayPoints(&failures, "linear", func(in replayInput[float64]) ([3]float64, error) {
		v, e := replayLine(in)
		v[0] *= 1 + 1e-6
		return v, e
	})
	equal(t, len(failures) == 1 && strings.HasPrefix(failures[0], "failed rows"), true)
	failures = nil
	replayPoints(&failures, "absent", replayLine[float64])
	equal(t, len(failures), 1)
}

func TestReplayFloatHelpers(t *testing.T) {
	type small float32
	equal(t, is32[small]() && !is32[float64]() && epsilon[small]() == 0x1p-23 && epsilon[float64]() == 0x1p-52, true)
	equal(t, sqrt(float32(9)) == 3 && sqrt(4.0) == 2 && mulAdd(float32(2), 3, 1) == 7 && abs(float32(-2.5)) == 2.5 && !math.Signbit(abs(math.Copysign(0, -1))), true)
	equal(t, fromF64[float32](0.1) == float32(0.1) && toF64(fromU32[float64](7)) == 7 && isNaN(math.NaN()), true)
	_, _, _ = replaySlopes[float64], replayIntegrals[float32], replayGrid2d[float64]
}

func TestFindIntervalRule(t *testing.T) {
	x := []float32{0, 0.5, 1, 3, 3.5}
	for i, v := range []float32{-1, 0, 0.25, 0.5, 0.75, 1, 2.9, 3, 3.5, 8, float32(math.NaN())} {
		want := []int{0, 0, 0, 1, 1, 2, 2, 3, 3, 3, 0}[i]
		equal(t, FindInterval(x, v), want)
	}
	equal(t, FindInterval([]float64{1}, 2)+FindInterval[float64](nil, 0), 0)
	g := make([]float64, 9)
	for i := range g {
		g[i] = float64(i * i)
	}
	for i := 0; i < 8; i++ {
		equal(t, []int{FindInterval(g, g[i]), FindInterval(g, (g[i]+g[i+1])/2)}, []int{i, i})
	}
}

func TestExtrapolateOutsideRule(t *testing.T) {
	x := []float64{0, 1, 2}
	for _, c := range []struct {
		v     float64
		ext   Extrapolate
		index int
		err   error
	}{
		{2, ExtrapolateError, 1, nil},
		{2.5, ExtrapolateError, 0, &OutsideGridError{}},
		{-0.5, ExtrapolateEndPiece, 0, nil},
		{math.Inf(1), ExtrapolateEndPiece, 0, &InvalidInputError{"t", "must be finite"}},
	} {
		i, err := locate("t", x, c.v, c.ext)
		equal(t, i, c.index)
		equal(t, err, c.err)
	}
	equal(t, Extrapolate(0), ExtrapolateError)
	equal(t, ExtrapolateError.String()+ExtrapolateEndPiece.String(), "ErrorEndPiece")
}
