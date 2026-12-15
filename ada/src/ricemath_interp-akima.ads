--  Akima and modified Akima slopes. No allocation or work slice is needed.
with Ricemath_Interp.Grid;

generic
   type Real is digits <>;
   with package Grids is new Ricemath_Interp.Grid (Real);
package Ricemath_Interp.Akima with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   use Grids;
   --  Formula: d=m_left+w2/(w1+w2)*(m_right-m_left); weights are secant differences.
   --  Extend secants twice. Zero weight gives the mean; two knots give the secant.
   --  Units: X axis, Y value, D value/axis. X needs two knots; Y and D have its length.
   --  Errors: X count/finite/order; Y length/finite; D length; nonfinite D: Out_Of_Range "d".
   procedure Akima_Slopes
     (X, Y : Vector; D : in out Vector; Result : out Check_Result);
   --  Formula, units, lengths and errors are those of Akima_Slopes.
   --  Each weight adds half the absolute sum of its two secants.
   procedure Makima_Slopes
     (X, Y : Vector; D : in out Vector; Result : out Check_Result);
end Ricemath_Interp.Akima;
