--  The Hermite evaluation and integration used by the spline routines.
with Ricemath_Interp.Grid;

generic
   type Real is digits <>;
   with package Grids is new Ricemath_Interp.Grid (Real);
package Ricemath_Interp.Cubic with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   use Grids;
   type Triple is array (0 .. 2) of Real;
   --  Formula: y + u*(d + u*(c2 + u*c3)), with its first two derivatives.
   --  Units: outputs Y, Y/X, Y/X squared. X has n >= 2 knots; Y and D length n.
   --  Check X, Y, D, T: grid/value errors, Invalid_Input "t", Outside_Grid,
   --  or Out_Of_Range "value" when any output is not finite.
   procedure Eval
     (X, Y, D : Vector;
      T       : Real;
      Rule    : Extrapolate;
      Values  : out Triple;
      Result  : out Check_Result);
   --  Formula: full pieces h*(y0+y1)/2+h*h*(d0-d1)/12; partial pieces
   --  u*(y0+u*(d0/2+u*(c2/3+u*c3/4))). Units: Y times X; A and B in X units.
   --  X has n >= 2 knots; Y and D length n. Check X, Y, D, A, B.
   --  Errors: grid/value errors, Invalid_Input "a" then "b", Outside_Grid,
   --  Out_Of_Range "value" for a nonfinite result.
   procedure Integral
     (X, Y, D : Vector;
      A, B    : Real;
      Rule    : Extrapolate;
      Value   : out Real;
      Result  : out Check_Result);
end Ricemath_Interp.Cubic;
