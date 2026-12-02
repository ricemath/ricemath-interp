package interp

import (
	"math"
	"testing"
)

func TestBilinearReplay(t *testing.T) {
	r64 := replayGrid2d(t, "bilinear", func(in replayInput[float64]) ([3]float64, error) { return Bilinear(in.x, in.y, in.z, in.p, in.ext) })
	r32 := replayGrid2d(t, "bilinear", func(in replayInput[float32]) ([3]float32, error) { return Bilinear(in.x, in.y, in.z, in.p, in.ext) })
	for _, r := range []report{r64, r32} {
		equal(t, []int{r.rows, r.errorRows}, []int{140, 17})
		t.Logf("bilinear: %+v", r)
	}
}

func TestBilinearProperties(t *testing.T) {
	// Read uneven axes from the fixture; construct property values independently.
	var in replayInput[float64]
	for _, r := range rowsOf[float64]("grid2d", "bilinear") {
		if r["case"] == "03-uneven" {
			in = input[float64](r, 1, 1)
			break
		}
	}
	if len(in.x) != 5 || len(in.y) != 6 {
		t.Fatal("missing uneven fixture")
	}
	x, y := in.x, in.y
	z, plane, row := make([]float64, len(x)*len(y)), make([]float64, len(x)*len(y)), make([]float64, len(x))
	for i, q := range x {
		for j, r := range y {
			z[i*len(y)+j] = float64(i*i - 3*j*j + i*j)
			plane[i*len(y)+j] = 2 - q + 3*r
		}
		row[i] = z[i*len(y)+2]
	}
	for i, q := range x {
		for j, r := range y {
			v := must(Bilinear(x, y, z, [2]float64{q, r}, ExtrapolateError))
			equal(t, v[0], z[i*len(y)+j])
		}
	}
	for k := 0; k < 20; k++ {
		q, r := x[4]*float64(k)/19, y[5]*float64((k*7)%20)/19
		v := must(Bilinear(x, y, plane, [2]float64{q, r}, ExtrapolateError))
		want := 2 - q + 3*r
		equal(t, math.Abs(v[0]-want) <= 16*epsilon[float64]()*math.Abs(want), true)
		equal(t, math.Abs(v[1]+1) <= 48*epsilon[float64](), true)
		equal(t, math.Abs(v[2]-3) <= 48*epsilon[float64](), true)
	}
	for k := 0; k < 10; k++ {
		q := x[4] * float64(k) / 9
		v := must(Bilinear(x, y, z, [2]float64{q, y[2]}, ExtrapolateError))
		line := must(replayLine(replayInput[float64]{x: x, y: row, t: q}))
		equal(t, math.Abs(v[0]-line[0]) <= 4*epsilon[float64]()*math.Abs(line[0]), true)
	}
}

func TestBilinearErrors(t *testing.T) {
	unit, tiny := []float64{0, 1}, []float64{0, 0x1p-1022}
	for _, p := range [][2]float64{{math.NaN(), 0}, {0, math.NaN()}, {-1, math.NaN()}, {math.Inf(1), 0}} {
		for _, ext := range []Extrapolate{ExtrapolateError, ExtrapolateEndPiece} {
			_, err := Bilinear(unit, unit, make([]float64, 4), p, ext)
			equal(t, err, &InvalidInputError{"p", "must be finite"})
		}
	}
	for _, c := range []struct {
		x, y, z []float64
		p       [2]float64
		ext     Extrapolate
		want    error
	}{
		{nil, nil, nil, [2]float64{}, 0, &TooFewPointsError{"x", 0, 2}},
		{unit, nil, nil, [2]float64{}, 0, &TooFewPointsError{"y", 0, 2}},
		{unit, unit, nil, [2]float64{math.NaN(), 0}, 0, &LengthMismatchError{"z", 4, 0}},
		{unit, unit, []float64{0, math.NaN(), 0, 0}, [2]float64{}, 0, &NotFiniteError{"z", 1}},
		{unit, unit, make([]float64, 4), [2]float64{-1, 0}, 0, &OutsideGridError{}},
		{tiny, unit, []float64{0, 0, 8, 8}, [2]float64{}, 0, &OutOfRangeError{"value"}},
		{unit, tiny, []float64{0, 8, 0, 8}, [2]float64{}, 0, &OutOfRangeError{"value"}},
		{unit, unit, []float64{0, 0, 2, 2}, [2]float64{math.MaxFloat64, 0}, ExtrapolateEndPiece, &OutOfRangeError{"value"}},
	} {
		_, err := Bilinear(c.x, c.y, c.z, c.p, c.ext)
		equal(t, err, c.want)
	}
}
