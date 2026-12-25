package interp

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func tsvList(s string) []float64 {
	var v []float64
	for _, f := range strings.Split(s, ";") {
		v = append(v, tsvNum(f))
	}
	return v
}

func TestFdWeightsReplayReference(t *testing.T) {
	rows := tsvRows(t, "tests/fd_weights_data/fd_weights.tsv")
	if len(rows) != 100 {
		t.Fatalf("%d cases", len(rows))
	}
	for i, r := range rows {
		x0, nodes, m, want := tsvNum(r[1]), tsvList(r[2]), int(tsvNum(r[3])), tsvList(r[4])
		got := make([]float64, len(nodes))
		if err := FdWeights(x0, nodes, m, got, make([]float64, len(nodes))); err != nil {
			t.Fatal(err)
		}
		scale := maxAbs(want)
		for j := range got {
			if math.Abs(got[j]-want[j]) > 1e-12*scale {
				t.Fatalf("case %d: %g vs %g", i, got[j], want[j])
			}
		}
		table := make([]float64, (m+1)*len(nodes))
		if err := FdWeightsAllOrders(x0, nodes, m, table); err != nil {
			t.Fatal(err)
		}
		for j := range got {
			if math.Abs(table[m*len(nodes)+j]-want[j]) > 1e-12*scale {
				t.Fatalf("case %d table", i)
			}
		}
	}
}

func TestFdStencilsAndDerivatives(t *testing.T) {
	out := make([]float64, 8)
	n, err := FdStencilUniform(1, 2, StencilCentral, out)
	if err != nil || n != 3 || math.Abs(out[0]+0.5) > 1e-15 || out[1] != 0 || math.Abs(out[2]-0.5) > 1e-15 {
		t.Fatalf("central %v %v %v", n, out, err)
	}
	n, err = FdStencilUniform(1, 2, StencilForward, out)
	if err != nil || n != 3 || math.Abs(out[0]+1.5) > 1e-15 || math.Abs(out[1]-2) > 1e-15 || math.Abs(out[2]+0.5) > 1e-15 {
		t.Fatalf("forward %v %v %v", n, out, err)
	}
	x := []float64{0, 0.5, 1.25, 2, 3, 3.5, 5}
	y := make([]float64, len(x))
	u := make([]float64, len(x))
	for i, v := range x {
		y[i], u[i] = v*v*v, 0.1
	}
	d := make([]float64, len(x))
	du := make([]float64, len(x))
	if err := DerivativeSampledU(x, y, u, 1, 4, d, du); err != nil {
		t.Fatal(err)
	}
	for i, v := range x {
		if math.Abs(d[i]-3*v*v) > 1e-10 || du[i] <= 0 {
			t.Fatalf("sample %d: %g %g", i, d[i], du[i])
		}
	}
	if err := DerivativeSampled(x, y, 1, 4, d); err != nil {
		t.Fatal(err)
	}
	q, err := DerivativeAt(x, y, 1.5, 1, 4)
	if err != nil || math.Abs(q-6.75) > 1e-10 {
		t.Fatalf("at %v %v", q, err)
	}
	q, uq, err := DerivativeAtU(x, y, u, 1.5, 1, 4)
	if err != nil || math.Abs(q-6.75) > 1e-10 || uq <= 0 {
		t.Fatalf("atu %v %v %v", q, uq, err)
	}
	if g := NoiseGain([]float64{3, 4}); g != 5 {
		t.Fatal(g)
	}
}

func TestFdInvalidInput(t *testing.T) {
	out := make([]float64, 2)
	err := FdWeights(0, []float64{1, 1}, 1, out, make([]float64, 2))
	var dup *DuplicatePointsError
	if !errors.As(err, &dup) || !errors.Is(err, ErrDuplicatePoints) {
		t.Fatal(err)
	}
	if err := FdWeights(0, []float64{1, 2}, 2, out, make([]float64, 2)); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	if _, err := DerivativeAt([]float64{0, 1, 2}, []float64{0, 1, 4}, 3, 1, 2); !errors.Is(err, ErrOutsideGrid) {
		t.Fatal(err)
	}
}
