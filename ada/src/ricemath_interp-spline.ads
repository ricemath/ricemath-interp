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

   --  Formula: with h_i = x(i+1)-x(i) and secants s_i, each interior row is
   --  h_i d(i-1) + 2 (h(i-1)+h_i) d(i) + h(i-1) d(i+1) = 3 (h_i s(i-1) + h(i-1) s_i).
   --  The end rows impose End_At. Not_A_Knot with two or three knots gives the
   --  line or the parabola. A Thomas solve keeps the super-diagonal in Work.
   --  Units: X any axis unit (2 or more knots); Y any unit; D is Y per X unit;
   --  Work has at least n elements.
   --  Errors in order: X count/finite/order; Y length/finite; Invalid_Input "end"
   --  (a given end value is not finite); D Length_Mismatch; Work
   --  Buffer_Too_Short; Out_Of_Range "d" (a computed slope is not finite).
   procedure Cubic_Spline_Slopes
     (X, Y    : Vector;
      End_At  : End_Condition;
      Work, D : in out Vector;
      Result  : out Check_Result);
end Ricemath_Interp.Spline;
