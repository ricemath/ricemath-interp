package interp

import (
	"errors"
	"math"
	"reflect"
	"testing"
)

// Hermite adapters keep point/integral replays independent of future Go cubic APIs.
func akimaCoefficients[T Float](in replayInput[T], d []T, i int) (T, T, T) {
	h := in.x[i+1] - in.x[i]
	s := (in.y[i+1] - in.y[i]) / h
	return h, (T(3*s) - T(2*d[i]) - d[i+1]) / h, (d[i] + d[i+1] - T(2*s)) / T(h*h)
}

func akimaPoint[T Float](in replayInput[T], d []T) ([3]T, error) {
	i, err := locate("t", in.x, in.t, in.ext)
	if err != nil {
		return [3]T{}, err
	}
	_, c2, c3 := akimaCoefficients(in, d, i)
	u := in.t - in.x[i]
	v := [3]T{in.y[i] + T(u*T(d[i]+T(u*T(c2+T(u*c3))))), d[i] + T(u*T(T(2*c2)+T(T(3*c3)*u))), T(2*c2) + T(T(6*c3)*u)}
	for _, q := range v {
		if !isFinite(q) {
			return [3]T{}, &OutOfRangeError{"value"}
		}
	}
	return v, nil
}

func akimaIntegral[T Float](in replayInput[T], d []T) (T, error) {
	if _, err := locate("a", in.x, in.a, in.ext); err != nil {
		return 0, err
	}
	if _, err := locate("b", in.x, in.b, in.ext); err != nil {
		return 0, err
	}
	a, b, sign := in.a, in.b, T(1)
	if b < a {
		a, b, sign = b, a, -1
	}
	ia, ib := FindInterval(in.x, a), FindInterval(in.x, b)
	part := func(i int, u T) T {
		_, c2, c3 := akimaCoefficients(in, d, i)
		return T(u * T(in.y[i]+T(u*T(d[i]/2+T(u*T(c2/3+T(T(u*c3)/4)))))))
	}
	full := func(i int) T {
		h := in.x[i+1] - in.x[i]
		return T(T(h*T(in.y[i]+in.y[i+1]))/2) + T(T(T(h*h)*T(d[i]-d[i+1]))/12)
	}
	v := part(ib, b-in.x[ib]) - part(ia, a-in.x[ia])
	if ia != ib {
		v = full(ia) - part(ia, a-in.x[ia])
		for i := ia + 1; i < ib; i++ {
			v += full(i)
		}
		v += part(ib, b-in.x[ib])
	}
	v = T(sign * v)
	if !isFinite(v) {
		return 0, &OutOfRangeError{"value"}
	}
	return v, nil
}

func akimaReplays[T Float](t *testing.T) {
	for _, method := range []struct {
		name string
		f    func([]T, []T, []T) error
	}{{"AkimaSlopes", AkimaSlopes[T]}, {"MakimaSlopes", MakimaSlopes[T]}} {
		t.Run(method.name, func(t *testing.T) {
			item := "akima"
			if method.name == "MakimaSlopes" {
				item = "makima"
			}
			slopes := func(in replayInput[T]) ([]T, error) {
				d := make([]T, len(in.x))
				err := method.f(in.x, in.y, d)
				return d, err
			}
			r := replaySlopes(t, item, slopes)
			equal(t, r.rows, 17)
			equal(t, r.errorRows, 6+map[bool]int{true: 1}[is32[T]()])
			t.Logf("slopes: %+v", r)
			r = replayPoints(t, item, func(in replayInput[T]) ([3]T, error) {
				d, err := slopes(in)
				if err != nil {
					return [3]T{}, err
				}
				return akimaPoint(in, d)
			})
			equal(t, r.rows, 204)
			equal(t, r.errorRows, 23+map[bool]int{true: 13}[is32[T]()])
			t.Logf("points: %+v", r)
			r = replayIntegrals(t, item, func(in replayInput[T]) (T, error) {
				d, err := slopes(in)
				if err != nil {
					return 0, err
				}
				return akimaIntegral(in, d)
			})
			equal(t, r.rows, 66-map[bool]int{true: 10}[is32[T]()])
			equal(t, r.errorRows, 11)
			t.Logf("integrals: %+v", r)
		})
	}
}

func TestAkimaSlopesReplayF64(t *testing.T) { akimaReplays[float64](t) }
func TestAkimaSlopesReplayF32(t *testing.T) { akimaReplays[float32](t) }

func TestAkimaSlopesProperties(t *testing.T) {
	var x []float64
	for _, r := range rowsOf[float64]("slopes", "akima") {
		if r["case"] == "03-smooth" {
			x = input[float64](r, 1, 1).x
			break
		}
	}
	if len(x) != 8 {
		t.Fatal("missing smooth fixture")
	}
	for _, f := range []func([]float64, []float64, []float64) error{AkimaSlopes[float64], MakimaSlopes[float64]} {
		y, d := make([]float64, len(x)), make([]float64, len(x))
		for i, q := range x {
			y[i] = 3*q - 1
		}
		equal(t, f(x, y, d), nil)
		for i := range x {
			equal(t, d[i], 3.0)
		}
		in := replayInput[float64]{x: x, y: y}
		for i := 0; i < len(x)-1; i++ {
			in.t = (x[i] + x[i+1]) / 2
			v := must(akimaPoint(in, d))
			equal(t, v[0], 3*in.t-1)
		}
		in.x, in.y, in.ext = []float64{0, 2}, []float64{-1, 5}, ExtrapolateEndPiece
		d = make([]float64, 2)
		equal(t, f(in.x, in.y, d), nil)
		equal(t, d, []float64{3, 3})
		for _, q := range []float64{-1, 0.5, 2, 3} {
			in.t = q
			v := must(akimaPoint(in, d))
			equal(t, v[0], -1+3*q)
		}
	}
	y, before, after := make([]float64, 8), make([]float64, 8), make([]float64, 8)
	for i, q := range x {
		y[i] = 1 / (1 + q*q)
	}
	equal(t, AkimaSlopes(x, y, before), nil)
	y[6]++
	equal(t, AkimaSlopes(x, y, after), nil)
	equal(t, before[:4], after[:4])
	equal(t, before[5] != after[5], true)
	// Load the flat-run fixture rather than copying fixture values.
	for _, r := range rowsOf[float64]("slopes", "makima") {
		if r["case"] != "05-flat-and-sign-changes" {
			continue
		}
		in := input[float64](r, 1, 1)
		d := make([]float64, len(in.x))
		equal(t, MakimaSlopes(in.x, in.y, d), nil)
		for k := 0; k < 16; k++ {
			in.t = 1 + 2*float64(k)/15
			v := must(akimaPoint(in, d))
			equal(t, v[0], 1.0)
		}
	}
}

func TestAkimaSlopesErrors(t *testing.T) {
	for _, f := range []func([]float64, []float64, []float64) error{AkimaSlopes[float64], MakimaSlopes[float64]} {
		for _, c := range []struct {
			x, y, d []float64
			want    error
		}{
			{nil, nil, nil, &TooFewPointsError{"x", 0, 2}},
			{[]float64{0, math.NaN()}, nil, nil, &NotFiniteError{"x", 1}},
			{[]float64{1, 1}, nil, nil, &NotIncreasingError{"x", 1}},
			{[]float64{0, 1}, []float64{math.NaN()}, nil, &LengthMismatchError{"y", 2, 1}},
			{[]float64{0, 1}, []float64{0, math.Inf(1)}, nil, &NotFiniteError{"y", 1}},
			{[]float64{0, 1, 2}, []float64{0, 1, 0}, make([]float64, 2), &LengthMismatchError{"d", 3, 2}},
			{[]float64{0, math.SmallestNonzeroFloat64}, []float64{0, 1}, make([]float64, 2), &OutOfRangeError{"d"}},
		} {
			err := f(c.x, c.y, c.d)
			equal(t, err, c.want)
			target := reflect.New(reflect.TypeOf(c.want)).Interface()
			equal(t, errors.As(err, target), true)
			equal(t, reflect.ValueOf(target).Elem().Interface(), c.want)
		}
	}
}
