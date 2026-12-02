package interp_test

import (
	"errors"
	"fmt"

	interp "github.com/ricemath/ricemath-interp-rust/go"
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
	// PLACEHOLDER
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
