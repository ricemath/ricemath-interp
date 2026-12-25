using RiceMath.Interp;

double[] x = [0.0, 1.0, 2.0, 3.0, 4.0];
double[] y = [0.0, 1.0, 8.0, 27.0, 64.0];

// Slopes of a not-a-knot cubic spline, then the value, slope and curvature at 2.5.
double[] d = Interp.CubicSplineSlopes(x, y, End.NotAKnot());
Eval3 e = Interp.CubicEval(x, y, d, Extrapolate.Error, 2.5);
Console.WriteLine($"value {e.Value}, slope {e.Derivative}, curvature {e.SecondDerivative}");

// The area under the curve from 1 to 3.
Console.WriteLine($"area {Interp.CubicIntegral(x, y, d, Extrapolate.Error, 1.0, 3.0)}");

// A rational interpolant without poles through the same points; a cubic is reproduced with d = 3.
Console.WriteLine($"rational {Math.Round(Interp.FloaterHormann(x, y, 3, 2.5, Extrapolate.Error), 9)}");

// Points that do not increase: the call throws, and the program goes on.
try
{
    Interp.PchipSlopes([0.0, 1.0, 1.0], [1.0, 2.0, 3.0]);
}
catch (InterpException ex)
{
    Console.WriteLine($"error {ex.Kind} in {ex.Field} at index {ex.Index}");
}
