package interp_test

import (
	"fmt"

	"ricemath.com/interp"
)

func ExampleBsplineInterpolate() {
	// docs-splines:start
	x := []float64{0, 1, 2, 3, 4}
	y := []float64{0, 1, 4, 9, 16}
	t, c := make([]float64, 9), make([]float64, 5)
	work := make([]float64, interp.BsplineWorkLen(5, 3))
	if err := interp.BsplineInterpolate(x, y, 3, t, c, work); err != nil {
		fmt.Println(err)
		return
	}
	v, _ := interp.BsplineValue(t, c, 3, 2.5)
	fmt.Printf("value at 2.5: %.4f\n", v)
	fit, slopes := make([]float64, 5), make([]float64, 5)
	res, _ := interp.SmoothingSplineLambda(x, y, nil, 0, fit, slopes, make([]float64, interp.SmoothingSplineWorkLen(5)))
	fmt.Printf("degrees of freedom: %.3f\n", res.Edf)
	// docs-splines:end
	// Output:
	// value at 2.5: 6.2500
	// degrees of freedom: 5.000
}
