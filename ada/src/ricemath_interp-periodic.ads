--  Periodic C2 cubic spline slopes from a cyclic tridiagonal system.
with Ricemath_Interp.Grid;

generic
   type Real is digits <>;
   with package Grids is new Ricemath_Interp.Grid (Real);
package Ricemath_Interp.Periodic with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   use Grids;
   --  Formula: cyclic rows h_i*d_prev + 2*(h_left+h_i)*d_i + h_left*d_next
   --  = 3*(h_i*s_left + h_left*s_i). The last slope equals the first.
   --  Cramer's rule for two unknowns; Sherman-Morrison and Thomas otherwise.
   --  Units: D is Y per X. X has n >= 3 knots; Y and D have n elements;
   --  Work needs 2*n elements. Check X, Y, equal end values, D, then Work.
   --  Errors: grid/value errors; Invalid_Input "y" (end values differ);
   --  Length_Mismatch "d"; Buffer_Too_Short "work"; Out_Of_Range "d".
   procedure Periodic_Spline_Slopes
     (X, Y : Vector; Work, D : in out Vector; Result : out Check_Result);
end Ricemath_Interp.Periodic;
