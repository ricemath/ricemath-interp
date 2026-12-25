--  Values of a broken line or a piecewise cubic at sorted points, with one
--  forward walk over the pieces. A port of src/batch.rs.
with Ricemath_Interp.Cubic;
with Ricemath_Interp.Grid;

generic
   type Real is digits <>;
   with package Grids is new Ricemath_Interp.Grid (Real);
   with package Cubics is new Ricemath_Interp.Cubic (Real, Grids);
package Ricemath_Interp.Batch with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   use Grids;

   --  Write the values of the broken line through (X, Y) at the points T into
   --  Out_V. T is nondecreasing, in X units; Out_V has the length of T. Empty
   --  T and repeated points are allowed. Formula on piece i:
   --  y(i) + s * (y(i+1) - y(i)), s = (t - x(i)) / (x(i+1) - x(i)); a knot
   --  inside the grid belongs to the piece on its right. Time is O (n + m)
   --  for n knots and m points. Units: the Y unit.
   --  Errors in order: X count, finite, increasing; Y length, finite;
   --  Length_Mismatch "out"; then for each point Invalid_Input "t" (not
   --  finite, or smaller than the point before it), Outside_Grid under
   --  Error_Outside, Out_Of_Range "value". Values before the first bad point
   --  are written.
   procedure Linear_Values_Sorted
     (X, Y, T : Vector;
      Rule    : Extrapolate;
      Out_V   : in out Vector;
      Result  : out Check_Result);

   --  The same for the piecewise cubic of knots X, values Y and slopes D (Y
   --  per X), with the formula of Cubic.Hermite_Local. Errors: those of
   --  Linear_Values_Sorted, and Length_Mismatch or Not_Finite for D after Y.
   procedure Cubic_Values_Sorted
     (X, Y, D, T : Vector;
      Rule       : Extrapolate;
      Out_V      : in out Vector;
      Result     : out Check_Result);

end Ricemath_Interp.Batch;
