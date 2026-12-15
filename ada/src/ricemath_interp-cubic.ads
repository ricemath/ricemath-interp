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

   --  Formula: y + u*(d + u*(c2 + u*c3)), and its two derivatives.
   --  Units: T and X share a unit; outputs are Y, Y/X and Y/X squared.
   --  X has n >= 2 points; Y and D have n elements. Checks: X, Y, D, T.
   --  Errors: grid/value errors; Invalid_Input "t"; Outside_Grid;
   --  Out_Of_Range "value" when any output is not finite.
   procedure Eval
     (X, Y, D : Vector; T : Real; Rule : Extrapolate;
      Values : out Triple; Result : out Check_Result);

   --  Formula: sum full pieces h*(y0+y1)/2 + h*h*(d0-d1)/12 and
   --  partial pieces u*(y0 + u*(d0/2 + u*(c2/3 + u*c3/4))).
   --  Units: A, B and X share a unit; Value has units Y times X.
   --  X has n >= 2 points; Y and D have n elements. Checks: X, Y, D, A, B.
   --  Errors: grid/value errors; Invalid_Input "a" then "b";
   --  Outside_Grid; Out_Of_Range "value" for a nonfinite result.
   procedure Integral
     (X, Y, D : Vector; A, B : Real; Rule : Extrapolate;
      Value : out Real; Result : out Check_Result);
end Ricemath_Interp.Cubic;
