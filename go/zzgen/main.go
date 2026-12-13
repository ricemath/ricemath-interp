package main

import (
	"errors"
	"fmt"

	interp "ricemath.com/interp"
)

var _ = errors.Is

func ex0() {
err := interp.CheckGrid("x", []float64{0, 1, 3}, 2)
fmt.Println(err)
}

func ex1() {
err := interp.CheckValues("y", []float64{1, 2}, 3)
fmt.Println(err)
}

func ex2() {
fmt.Println(interp.FindInterval([]float64{0, 1, 3}, 2.5))
}

func ex3() {
line, err := interp.NewLinear([]float64{0, 10, 20}, []float64{0, 5, 15}, interp.ExtrapolateError)
if err != nil {
	panic(err)
}
fmt.Println(line.Knots(), line.Values())
}

func ex4() {
line, err := interp.NewLinear([]float64{0, 10, 20}, []float64{0, 5, 15}, interp.ExtrapolateError)
if err != nil {
	panic(err)
}
v, err := line.Eval(15)
if err != nil {
	panic(err)
}
fmt.Println(v)
}

func ex5() {
line, err := interp.NewLinear([]float64{0, 10, 20}, []float64{0, 5, 15}, interp.ExtrapolateError)
if err != nil {
	panic(err)
}
v, err := line.Value(15)
if err != nil {
	panic(err)
}
fmt.Println(v)
}

func ex6() {
line, err := interp.NewLinear([]float64{0, 10, 20}, []float64{0, 5, 15}, interp.ExtrapolateError)
if err != nil {
	panic(err)
}
v, err := line.Derivative(15)
if err != nil {
	panic(err)
}
fmt.Println(v)
}

func ex7() {
line, err := interp.NewLinear([]float64{0, 10, 20}, []float64{0, 5, 15}, interp.ExtrapolateError)
if err != nil {
	panic(err)
}
v, err := line.Integral(0, 20)
if err != nil {
	panic(err)
}
fmt.Println(v)
}

func ex8() {
c, err := interp.NewPiecewiseCubic([]float64{0, 1, 2, 3}, []float64{0, 1, 8, 27}, []float64{0, 3, 12, 27}, interp.ExtrapolateError)
if err != nil {
	panic(err)
}
fmt.Println(c.Knots(), c.Slopes())
}

func ex9() {
c, err := interp.NewPiecewiseCubic([]float64{0, 1, 2, 3}, []float64{0, 1, 8, 27}, []float64{0, 3, 12, 27}, interp.ExtrapolateError)
if err != nil {
	panic(err)
}
v, err := c.Eval(1.5)
if err != nil {
	panic(err)
}
fmt.Println(v)
}

func ex10() {
c, err := interp.NewPiecewiseCubic([]float64{0, 1, 2, 3}, []float64{0, 1, 8, 27}, []float64{0, 3, 12, 27}, interp.ExtrapolateError)
if err != nil {
	panic(err)
}
v, err := c.Value(1.5)
if err != nil {
	panic(err)
}
fmt.Println(v)
}

func ex11() {
c, err := interp.NewPiecewiseCubic([]float64{0, 1, 2, 3}, []float64{0, 1, 8, 27}, []float64{0, 3, 12, 27}, interp.ExtrapolateError)
if err != nil {
	panic(err)
}
v, err := c.Derivative(1.5)
if err != nil {
	panic(err)
}
fmt.Println(v)
}

func ex12() {
c, err := interp.NewPiecewiseCubic([]float64{0, 1, 2, 3}, []float64{0, 1, 8, 27}, []float64{0, 3, 12, 27}, interp.ExtrapolateError)
if err != nil {
	panic(err)
}
v, err := c.SecondDerivative(1.5)
if err != nil {
	panic(err)
}
fmt.Println(v)
}

func ex13() {
c, err := interp.NewPiecewiseCubic([]float64{0, 1, 2, 3}, []float64{0, 1, 8, 27}, []float64{0, 3, 12, 27}, interp.ExtrapolateError)
if err != nil {
	panic(err)
}
v, err := c.Integral(0, 3)
if err != nil {
	panic(err)
}
fmt.Println(v)
}

func ex14() {
d := make([]float64, 4)
work := make([]float64, 4)
err := interp.CubicSplineSlopes([]float64{0, 1, 2, 4}, []float64{0, 1, 4, 9}, interp.Natural[float64](), work, d)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", d)
}

func ex15() {
d := make([]float64, 4)
work := make([]float64, 8)
err := interp.PeriodicSplineSlopes([]float64{0, 1, 2, 3}, []float64{0, 1, 0, 0}, work, d)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", d)
}

func ex16() {
d := make([]float64, 4)
err := interp.PchipSlopes([]float64{0, 1, 2, 4}, []float64{0, 1, 4, 9}, d)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", d)
}

func ex17() {
d := make([]float64, 4)
err := interp.AkimaSlopes([]float64{0, 1, 2, 4}, []float64{0, 1, 4, 9}, d)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", d)
}

func ex18() {
d := make([]float64, 4)
err := interp.MakimaSlopes([]float64{0, 1, 2, 4}, []float64{0, 1, 4, 9}, d)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", d)
}

func ex19() {
v, err := interp.Bilinear([]float64{0, 1, 2}, []float64{0, 1, 2}, []float64{0, 1, 2, 1, 2, 3, 4, 5, 6}, [2]float64{0.5, 1.5}, interp.ExtrapolateError)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", v)
}

func ex20() {
slopes := make([]float64, 27)
work := make([]float64, 9)
err := interp.BicubicSlopes([]float64{0, 1, 2}, []float64{0, 1, 2}, []float64{0, 1, 2, 1, 2, 3, 4, 5, 6}, work, slopes)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", slopes[:3])
}

func ex21() {
slopes := make([]float64, 27)
work := make([]float64, 9)
err := interp.BicubicSlopes([]float64{0, 1, 2}, []float64{0, 1, 2}, []float64{0, 1, 2, 1, 2, 3, 4, 5, 6}, work, slopes)
if err != nil {
	panic(err)
}
v, err := interp.Bicubic([]float64{0, 1, 2}, []float64{0, 1, 2}, []float64{0, 1, 2, 1, 2, 3, 4, 5, 6}, slopes, [2]float64{0.5, 1.5}, interp.ExtrapolateError)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", v)
}

func main() {
	ex0()
	fmt.Println("=====")
	ex1()
	fmt.Println("=====")
	ex2()
	fmt.Println("=====")
	ex3()
	fmt.Println("=====")
	ex4()
	fmt.Println("=====")
	ex5()
	fmt.Println("=====")
	ex6()
	fmt.Println("=====")
	ex7()
	fmt.Println("=====")
	ex8()
	fmt.Println("=====")
	ex9()
	fmt.Println("=====")
	ex10()
	fmt.Println("=====")
	ex11()
	fmt.Println("=====")
	ex12()
	fmt.Println("=====")
	ex13()
	fmt.Println("=====")
	ex14()
	fmt.Println("=====")
	ex15()
	fmt.Println("=====")
	ex16()
	fmt.Println("=====")
	ex17()
	fmt.Println("=====")
	ex18()
	fmt.Println("=====")
	ex19()
	fmt.Println("=====")
	ex20()
	fmt.Println("=====")
	ex21()
	fmt.Println("=====")
}
