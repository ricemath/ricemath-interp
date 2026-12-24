package interp

import (
	"errors"
	"math"
	"testing"
)

func smRun(t *testing.T, r []string, f func(x, y, w, fit, slopes, work []float64) (SmoothingFit[float64], error)) ([]float64, SmoothingFit[float64], []float64, []float64) {
	t.Helper()
	x, y := tsvList(r[2]), tsvList(r[3])
	w := tsvList(r[4])
	n := len(x)
	fit, slopes := make([]float64, n), make([]float64, n)
	res, err := f(x, y, w, fit, slopes, make([]float64, SmoothingSplineWorkLen(n)))
	if err != nil {
		t.Fatal(err)
	}
	return fit, res, x, y
}

func TestSmoothingReplayReferenceRows(t *testing.T) {
	for _, r := range tsvRows("../tests/smoothing_data/smoothing.tsv") {
		switch r[0] {
		case "lam":
			lambda := tsvNum(r[5])
			fit, res, x, y := smRun(t, r, func(x, y, w, f, s, k []float64) (SmoothingFit[float64], error) {
				return SmoothingSplineLambda(x, y, w, lambda, f, s, k)
			})
			sc, n := maxAbs(y), float64(len(x))
			for i, e := range tsvList(r[6]) {
				within(t, fit[i], e, sc, 4096, "fit")
			}
			within(t, res.Edf, tsvNum(r[7]), n, 4096, "edf")
			within(t, res.Sse, tsvNum(r[8]), sc*sc*n, 4096, "sse")
			if res.Lambda != lambda {
				t.Fatalf("lambda %v", res.Lambda)
			}
		case "sse":
			target := tsvNum(r[5])
			fit, res, _, y := smRun(t, r, func(x, y, w, f, s, k []float64) (SmoothingFit[float64], error) {
				return SmoothingSplineSse(x, y, w, target, f, s, k)
			})
			want := tsvNum(r[6])
			if math.Abs(res.Lambda-want) > 1e-7*want || math.Abs(res.Sse-target) > 1e-9*target {
				t.Fatalf("lambda %v want %v sse %v target %v", res.Lambda, want, res.Sse, target)
			}
			for i, e := range tsvList(r[7]) {
				if math.Abs(fit[i]-e) > 1e-7*math.Max(maxAbs(y), 1) {
					t.Fatalf("fit %v want %v", fit[i], e)
				}
			}
		case "gcv":
			fit, res, _, y := smRun(t, r, func(x, y, w, f, s, k []float64) (SmoothingFit[float64], error) {
				return SmoothingSplineGcv(x, y, w, f, s, k)
			})
			if r[10] == "1" {
				want := tsvNum(r[5])
				if math.Abs(res.Lambda-want) > 1e-4*want {
					t.Fatalf("lambda %v want %v", res.Lambda, want)
				}
				for i, e := range tsvList(r[6]) {
					if math.Abs(fit[i]-e) > 1e-4*math.Max(maxAbs(y), 1) {
						t.Fatalf("fit %v want %v", fit[i], e)
					}
				}
			}
		}
	}
}

func TestSmoothingInvalidInput(t *testing.T) {
	x, y := []float64{0, 1, 2, 3}, []float64{0, 1, 0, 1}
	f, s, w := make([]float64, 4), make([]float64, 4), make([]float64, 28)
	cases := []struct {
		name string
		err  error
		want error
	}{
		{"lambda", func() error { _, e := SmoothingSplineLambda(x, y, nil, -1, f, s, w); return e }(), ErrInvalidInput},
		{"few", func() error { _, e := SmoothingSplineLambda(x[:2], y[:2], nil, 1, f, s, w); return e }(), ErrTooFewPoints},
		{"weight", func() error { _, e := SmoothingSplineGcv(x, y, []float64{1, 0, 1, 1}, f, s, w); return e }(), ErrInvalidInput},
		{"work", func() error { _, e := SmoothingSplineLambda(x, y, nil, 1, f, s, w[:5]); return e }(), ErrBufferTooShort},
		{"target", func() error { _, e := SmoothingSplineSse(x, y, nil, 0, f, s, w); return e }(), ErrInvalidInput},
	}
	for _, c := range cases {
		if !errors.Is(c.err, c.want) {
			t.Errorf("%s: %v", c.name, c.err)
		}
	}
}
