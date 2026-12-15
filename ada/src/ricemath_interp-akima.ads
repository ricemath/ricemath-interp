--  Akima and modified Akima slopes. No allocation or work slice is needed.
with Ricemath_Interp.Grid;

generic
   type Real is digits <>;
   with package Grids is new Ricemath_Interp.Grid (Real);
package Ricemath_Interp.Akima with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   use Grids;
   --  Formula: d = m_left + w2 / (w1 + w2) * (m_right - m_left).
   --  Secants extend twice at each end. Zero weight gives their mean.
   --  Weights are absolute differences; two knots give the secant.
   --  Units: X in axis units, Y in value units, D in value/axis units.
   --  X needs two knots; Y and D have X'Length elements.
   --  Errors, in order: X count, finite, increasing; Y length, finite;
   --  D length; Out_Of_Range named "d" if a computed slope is not finite.
   procedure Akima_Slopes
     (X, Y : Vector; D : in out Vector; Result : out Check_Result);
   --  Formula, units, lengths and errors are those of Akima_Slopes.
   --  Each weight adds half the absolute sum of its two secants.
   procedure Makima_Slopes
     (X, Y : Vector; D : in out Vector; Result : out Check_Result);
end Ricemath_Interp.Akima;
