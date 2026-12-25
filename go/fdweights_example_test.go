package interp_test

import (
	"fmt"

	interp "ricemath.com/interp"
)

func ExampleFdWeights() {
	out := make([]float64, 3)
	work := make([]float64, 3)
	err := interp.FdWeights(0, []float64{-1, 0, 1}, 1, out, work)
	fmt.Printf("%.3f %.3f %v\n", out[0], out[2], err)
	// Output: -0.500 0.500 <nil>
}

func ExampleLinearU() {
	v, u, err := interp.LinearU([]float64{0, 1, 2, 3}, []float64{1, 3, 5, 7}, []float64{0.1, 0.1, 0.1, 0.1}, 1.5)
	fmt.Printf("%.4f %.4f %v\n", v, u, err)
	// Output: 4.0000 0.0707 <nil>
}

func ExampleDerivativeAtU() {
	x := []float64{0, 1, 2, 3, 4}
	y := []float64{0, 1, 4, 9, 16}
	u := []float64{0.1, 0.1, 0.1, 0.1, 0.1}
	d, ud, err := interp.DerivativeAtU(x, y, u, 2, 1, 3)
	fmt.Printf("%.4f %.4f %v\n", d, ud, err)
	// Output: 4.0000 0.0707 <nil>
}
