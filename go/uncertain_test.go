package interp

import (
	"errors"
	"math"
	"testing"
)

func TestInfluenceWeightsReplayReference(t *testing.T) {
	rows := tsvRows(t, "tests/uncertain_data/weights.tsv")
	if len(rows) != 60 {
		t.Fatalf("%d cases", len(rows))
	}
	for _, r := range rows {
		var vals []float64
		if r[1] != "-" {
			vals = tsvList(r[1])
		}
		x, xq, want := tsvList(r[2]), tsvNum(r[3]), tsvList(r[4])
		got := make([]float64, len(x))
		work := make([]float64, 3*len(x))
		var err error
		switch r[0] {
		case "linear":
			err = InfluenceWeightsLinear(x, xq, got)
		case "not_a_knot":
			err = InfluenceWeightsCubic(x, NotAKnot[float64](), xq, got, work)
		case "natural":
			err = InfluenceWeightsCubic(x, Natural[float64](), xq, got, work)
		case "clamped":
			err = InfluenceWeightsCubic(x, Clamped(vals[0], vals[1]), xq, got, work)
		default:
			err = InfluenceWeightsCubic(x, SecondDerivative(vals[0], vals[1]), xq, got, work)
		}
		if err != nil {
			t.Fatal(err)
		}
		for j := range got {
			if math.Abs(got[j]-want[j]) > 1e-12*(1+math.Abs(want[j])) {
				t.Fatalf("%s: %g vs %g", r[0], got[j], want[j])
			}
		}
	}
}

func TestUncertainHandCases(t *testing.T) {
	x, y, u := []float64{0, 1}, []float64{10, 20}, []float64{0.2, 0.2}
	v, s, err := LinearU(x, y, u, 0.5)
	if err != nil || v != 15 || math.Abs(s-0.1414213562373095) > 1e-15 {
		t.Fatal(v, s, err)
	}
	c, err := CovarianceBetweenLinear(x, u, 0.25, 0.75)
	if err != nil || math.Abs(c-0.015) > 1e-15 {
		t.Fatal(c, err)
	}
	_, sc, err := LinearUCov(x, y, []float64{0.04, 0, 0, 0.04}, 0.5)
	if err != nil || math.Abs(sc-s) > 1e-15 {
		t.Fatal(sc, err)
	}
	_, sx, err := LinearUXq(x, y, []float64{0, 0}, 0.5, 0.1)
	if err != nil || math.Abs(sx-1) > 1e-14 {
		t.Fatal(sx, err)
	}
}

func TestUncertainCubicAndRules(t *testing.T) {
	x4, y4, u4 := []float64{0, 1, 2, 3}, []float64{0, 1, 4, 9}, []float64{.1, .1, .1, .1}
	work := make([]float64, 20)
	_, s1, err := CubicU(x4, y4, u4, Natural[float64](), 1.5, work)
	if err != nil || s1 <= 0 || s1 > 0.2 {
		t.Fatal(s1, err)
	}
	cov := make([]float64, 16)
	for i := 0; i < 4; i++ {
		cov[i*4+i] = 0.01
	}
	_, s2, err := CubicUCov(x4, y4, cov, Natural[float64](), 1.5, work)
	if err != nil || math.Abs(s2-s1) > 1e-12 {
		t.Fatal(s2, err)
	}
	if _, _, err := CubicUXq(x4, y4, u4, Natural[float64](), 1.5, 0.1, work); err != nil {
		t.Fatal(err)
	}
	if c, err := CovarianceBetweenCubic(x4, u4, Natural[float64](), 1.5, 1.5, work); err != nil || math.Abs(math.Sqrt(c)-s1) > 1e-12 {
		t.Fatal(c, err)
	}
	for _, f := range []func([]float64, []float64, []float64, float64, []float64) (float64, float64, bool, error){PchipU[float64], AkimaU[float64]} {
		v, s, _, err := f(x4, y4, u4, 1.5, work)
		if err != nil || s <= 0 || math.Abs(v-2.25) > 0.3 {
			t.Fatal(v, s, err)
		}
	}
	if _, _, _, err := PchipUXq(x4, y4, u4, 1.5, 0.1, work); err != nil {
		t.Fatal(err)
	}
	if _, _, _, err := AkimaUXq(x4, y4, u4, 1.5, 0.1, work); err != nil {
		t.Fatal(err)
	}
}

func TestUncertainInvalidInput(t *testing.T) {
	x, y := []float64{0, 1}, []float64{10, 20}
	if _, _, err := LinearU(x, y, []float64{0.2, -1}, 0.5); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	if _, _, err := LinearU(x, y, []float64{0.2, 0.2}, 2); !errors.Is(err, ErrOutsideGrid) {
		t.Fatal(err)
	}
	if _, _, _, err := PchipU(x, y, []float64{0.2, 0.2}, 0.5, make([]float64, 1)); !errors.Is(err, ErrBufferTooShort) {
		t.Fatal(err)
	}
}
