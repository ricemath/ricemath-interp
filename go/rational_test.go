package interp

import (
	"errors"
	"math"
	"testing"
)

func ratCubic(t float64) float64  { return 1 + t*(-2+t*(0.5+t*0.25)) }
func ratCubicD(t float64) float64 { return -2 + t*(1+t*0.75) }

var ratX = []float64{0, 0.3, 1.1, 1.5, 2.6, 3.0, 4.2}

func TestFloaterHormannReproducesCubic(t *testing.T) {
	y := make([]float64, len(ratX))
	for i, v := range ratX {
		y[i] = ratCubic(v)
	}
	w := make([]float64, len(ratX))
	if err := FloaterHormannWeights(ratX, 3, w); err != nil {
		t.Fatal(err)
	}
	for _, q := range []float64{0.1, 0.77, 2.0, 3.9, 4.2, 5.0} {
		ext := ExtrapolateEndPiece
		v, err := BarycentricRationalEval(ratX, y, w, q, ext)
		if err != nil || math.Abs(v-ratCubic(q)) > 1e-9 {
			t.Errorf("eval %v: %v %v", q, v, err)
		}
		d, err := BarycentricRationalDerivative(ratX, y, w, q, ext)
		if err != nil || math.Abs(d-ratCubicD(q)) > 1e-8 {
			t.Errorf("deriv %v: %v %v", q, d, err)
		}
		w2 := make([]float64, len(ratX))
		v2, err := FloaterHormann(ratX, y, 3, w2, q, ext)
		if err != nil || v2 != v {
			t.Errorf("one-call %v: %v %v", q, v2, err)
		}
	}
	for i, xv := range ratX {
		v, err := BarycentricRationalEval(ratX, y, w, xv, ExtrapolateError)
		if err != nil || v != y[i] {
			t.Errorf("node %d not exact", i)
		}
		d, err := BarycentricRationalDerivative(ratX, y, w, xv, ExtrapolateError)
		if err != nil || math.Abs(d-ratCubicD(xv)) > 1e-8 {
			t.Errorf("node deriv %d: %v %v", i, d, err)
		}
	}
}

func TestFloaterHormannFloat32(t *testing.T) {
	x := []float32{0, 1, 2, 3}
	y := []float32{0, 1, 8, 27}
	w := make([]float32, 4)
	v, err := FloaterHormann(x, y, 3, w, 1.5, ExtrapolateError)
	if err != nil || math.Abs(float64(v)-3.375) > 1e-4 {
		t.Errorf("%v %v", v, err)
	}
}

func TestFloaterHormannInvalidInputs(t *testing.T) {
	x := []float64{0, 1, 2}
	y := []float64{0, 1, 4}
	w := make([]float64, 3)
	if err := FloaterHormannWeights(x, 3, w); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("d too large: %v", err)
	}
	if err := FloaterHormannWeights(x, 1, w[:2]); !errors.Is(err, ErrBufferTooShort) {
		t.Errorf("short w: %v", err)
	}
	if err := FloaterHormannWeights([]float64{0}, 0, w); !errors.Is(err, ErrTooFewPoints) {
		t.Errorf("one point: %v", err)
	}
	if _, err := FloaterHormann(x, y, 2, w, 5, ExtrapolateError); !errors.Is(err, ErrOutsideGrid) {
		t.Errorf("outside: %v", err)
	}
	if _, err := FloaterHormann(x, y, 2, w, math.NaN(), ExtrapolateError); !errors.Is(err, ErrNotFinite) {
		t.Errorf("NaN t: %v", err)
	}
}
