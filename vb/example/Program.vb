Imports RiceMath.Interp

Module Program
    Sub Main()
        Dim x As Double() = {0.0, 1.0, 2.0, 3.0, 4.0}
        Dim y As Double() = {0.0, 1.0, 8.0, 27.0, 64.0}

        ' Slopes of a not-a-knot cubic spline, then the value, slope and curvature at 2.5.
        Dim d As Double() = Interp.CubicSplineSlopes(x, y, [End].NotAKnot())
        Dim e As Eval3 = Interp.CubicEval(x, y, d, Extrapolate.Error, 2.5)
        Console.WriteLine($"value {e.Value}, slope {e.Derivative}, curvature {e.SecondDerivative}")

        ' The area under the curve from 1 to 3.
        Console.WriteLine($"area {Interp.CubicIntegral(x, y, d, Extrapolate.Error, 1.0, 3.0)}")

        ' A value with a standard deviation: two points, each with a standard deviation of 0.2.
        Dim m = Interp.LinearU({0.0, 1.0}, {10.0, 20.0}, {0.2, 0.2}, 0.5)
        Console.WriteLine($"measured {m.Value} +/- {Math.Round(m.Uncertainty, 6)}")

        ' Points that do not increase: the call throws, and the program goes on.
        Try
            Interp.PchipSlopes({0.0, 1.0, 1.0}, {1.0, 2.0, 3.0})
        Catch ex As InterpException
            Console.WriteLine($"error {ex.Kind} in {ex.Field} at index {ex.Index}")
        End Try
    End Sub
End Module
