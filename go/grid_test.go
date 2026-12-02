package interp

import (
	"fmt"
	"math"
	"reflect"
	"strings"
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
		if !reflect.DeepEqual(c.got, c.want) {
			t.Errorf("got %#v, want %#v", c.got, c.want)
		}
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
	if len(failures) != 1 || !strings.HasPrefix(failures[0], "failed rows") {
		t.Errorf("changed value not rejected: %v", failures)
	}
	failures = nil
	replayPoints(&failures, "absent", replayLine[float64])
	if len(failures) != 1 {
		t.Error("absent item accepted")
	}
}

func TestReplayFloatHelpers(t *testing.T) {
	type small float32
	if !is32[small]() || is32[float64]() || epsilon[small]() != 0x1p-23 || epsilon[float64]() != 0x1p-52 {
		t.Error("float type or epsilon")
	}
	if sqrt(float32(9)) != 3 || sqrt(4.0) != 2 || mulAdd(float32(2), 3, 1) != 7 || abs(float32(-2.5)) != 2.5 || math.Signbit(abs(math.Copysign(0, -1))) {
		t.Error("math wrappers")
	}
	if fromF64[float32](0.1) != float32(0.1) || toF64(fromU32[float64](7)) != 7 || !isNaN(math.NaN()) {
		t.Error("conversions")
	}
	_ = replaySlopes[float64]
	_ = replayIntegrals[float32]
	_ = replayGrid2d[float64]
}

func TestFindIntervalRule(t *testing.T) {
	x := []float32{0, 0.5, 1, 3, 3.5}
	for i, v := range []float32{-1, 0, 0.25, 0.5, 0.75, 1, 2.9, 3, 3.5, 8, float32(math.NaN())} {
		want := []int{0, 0, 0, 1, 1, 2, 2, 3, 3, 3, 0}[i]
		if got := FindInterval(x, v); got != want {
			t.Errorf("t=%v: %d != %d", v, got, want)
		}
	}
	if FindInterval([]float64{1}, 2) != 0 || FindInterval[float64](nil, 0) != 0 {
		t.Error("short grid")
	}
	g := make([]float64, 9)
	for i := range g {
		g[i] = float64(i * i)
	}
	for i := 0; i < 8; i++ {
		if FindInterval(g, g[i]) != i || FindInterval(g, (g[i]+g[i+1])/2) != i {
			t.Errorf("piece %d", i)
		}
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
		if i != c.index || !reflect.DeepEqual(err, c.err) {
			t.Errorf("%v: %d, %v", c, i, err)
		}
	}
	var ext Extrapolate
	if ext != ExtrapolateError || ext.String() != "Error" || ExtrapolateEndPiece.String() != "EndPiece" {
		t.Error("extrapolation names/default")
	}
}
