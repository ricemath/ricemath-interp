--  Periodic C2 cubic spline slopes from a cyclic tridiagonal system.
with Ricemath_Interp.Grid;

generic
   type Real is digits <>;
   with package Grids is new Ricemath_Interp.Grid (Real);
package Ricemath_Interp.Periodic with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   use Grids;
   --  Formula: with h_i = x(i+1)-x(i) and secants s_i, each cyclic row is
   --  h_i d(i-1) + 2 (h_left + h_i) d(i) + h_left d(i+1) = 3 (h_i s_left + h_left s_i).
   --  Two unknowns use Cramer's rule; more use Sherman-Morrison with gamma = -b0
   --  and one Thomas sweep for two right sides. The last slope equals the first.
   --  Units: X any axis unit (3 or more knots); Y any unit with Y(first) = Y(last);
   --  D is Y per X unit. Work has at least 2*n elements and is overwritten.
   --  Errors in order: X count/finite/order; Y length/finite; Invalid_Input "y"
   --  (end values differ); D Length_Mismatch; Work Buffer_Too_Short;
   --  Out_Of_Range "d" (a computed slope is not finite).
   procedure Periodic_Spline_Slopes
     (X, Y : Vector; Work, D : in out Vector; Result : out Check_Result);
end Ricemath_Interp.Periodic;
