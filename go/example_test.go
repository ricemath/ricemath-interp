package interp_test

import (
	"errors"
	"fmt"

	interp "ricemath.com/interp"
)

func ExampleCheckGrid() {
	// docs:start
	x := []float64{0, 1, 3}
	err := interp.CheckGrid("x", x, 2)
	fmt.Printf("good grid: %v\n", err)
	err = interp.CheckGrid("x", []float64{0, 1, 1}, 2)
	fmt.Printf("bad grid: %v\n", err)
	// docs:end

	// Output:
	// good grid: <nil>
	// bad grid: grid x is not strictly increasing at index 2
}

func ExampleAkimaSlopes() {
	x, y, d := []float64{0, 1}, []float64{1, 3}, make([]float64, 2)
	if err := interp.AkimaSlopes(x, y, d); err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g %.10g\n", d[0], d[1])
	// Output:
	// 2 2
}

func ExamplePchipSlopes() {
	x, y, d := []float64{0, 1}, []float64{1, 3}, make([]float64, 2)
	if err := interp.PchipSlopes(x, y, d); err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g %.10g\n", d[0], d[1])
	// Output:
	// 2 2
}

func ExamplePeriodicSplineSlopes() {
	x, y := []float64{0, 1, 3}, []float64{1, -1, 1}
	d, work := make([]float64, 3), make([]float64, 6)
	if err := interp.PeriodicSplineSlopes(x, y, work, d); err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g %.10g %.10g\n", d[0], d[1], d[2])
	// Output:
	// -1 -1 -1
}

func Example_errors() {
	// docs:start
	err := interp.CheckGrid("x", []float64{0, 1, 1}, 2)
	var bad *interp.NotIncreasingError
	if errors.Is(err, interp.ErrNotIncreasing) && errors.As(err, &bad) {
		fmt.Printf("name %s, index %d\n", bad.Name, bad.Index)
	}
	err = interp.CheckGrid("x", []float64{0}, 2)
	var few *interp.TooFewPointsError
	if errors.As(err, &few) {
		fmt.Printf("%d points, needs %d\n", few.Count, few.Needed)
	}
	// docs:end

	// Output:
	// name x, index 2
	// 1 points, needs 2
}

func Example_readmeQuickStart() {
	// readme:start
	x := []float64{0, 1, 2, 3}
	y := []float64{0, 1, 4, 9}
	d := make([]float64, 4)
	if err := interp.PchipSlopes(x, y, d); err != nil {
		fmt.Println("error:", err)
		return
	}
	c, err := interp.NewPiecewiseCubic(x, y, d, interp.ExtrapolateError)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	v, err := c.Value(1.5)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("value at 1.5: %.4f\n", v)
	// readme:end

	// Output:
	// value at 1.5: 2.2188
}

func Example_readmeQuickStartError() {
	// readme:start
	err := interp.CheckGrid("x", []float64{0, 1, 1}, 2)
	var bad *interp.NotIncreasingError
	if errors.Is(err, interp.ErrNotIncreasing) && errors.As(err, &bad) {
		fmt.Printf("name %s, index %d\n", bad.Name, bad.Index)
	}
	// readme:end

	// Output:
	// name x, index 2
}
