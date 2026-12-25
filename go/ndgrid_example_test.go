package interp_test

import (
	"fmt"

	interp "ricemath.com/interp"
)

// The example of docs/go.md for 3-D linear interpolation and inverse-distance weighting.
func ExampleLinear3() {
	a := []float64{0, 1}
	z := []float64{0, 3, 2, 5, 1, 4, 3, 6} // z = x + 2y + 3w
	r, err := interp.Linear3(a, a, a, z, [3]float64{0.5, 0.5, 0.5}, interp.OutsideError)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(r)
	pts := []float64{0, 1}
	fmt.Println(interp.IDWValue(1, pts, []float64{10, 20}, 2, []float64{0.5}))
	// Output:
	// [3 1 2 3]
	// 15 <nil>
}
