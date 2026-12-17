--  C2 cubic spline slopes with four end conditions.
with Ricemath_Interp.Grid;

generic
   type Real is digits <>;
   with package Grids is new Ricemath_Interp.Grid (Real);
package Ricemath_Interp.Spline with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   use Grids;
   --  The end condition. Left and Right are used by Clamped (slope, Y per X)
   --  and Second_Derivative (Y per X squared); the other kinds ignore them.
   type End_Condition is record
      Kind        : End_Condition_Kind := Not_A_Knot;
      Left, Right : Real := 0.0;
   end record;
   --  Formula: interior rows h_i*d_prev + 2*(h_prev+h_i)*d_i + h_prev*d_next
   --  = 3*(h_i*s_prev + h_prev*s_i); end rows impose End_At. Thomas solve.
   --  Not_A_Knot with two or three knots gives the line or parabola.
   --  Units: D is Y per X. X has n >= 2 knots; Y and D have n elements;
   --  Work needs n elements. Check X, Y, End_At, D, then Work.
   --  Errors: grid/value errors; Invalid_Input "end" (not finite);
   --  Length_Mismatch "d"; Buffer_Too_Short "work"; Out_Of_Range "d".
   procedure Cubic_Spline_Slopes
     (X, Y    : Vector;
      End_At  : End_Condition;
      Work, D : in out Vector;
      Result  : out Check_Result);
end Ricemath_Interp.Spline;
