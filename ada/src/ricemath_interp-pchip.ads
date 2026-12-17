--  Monotone piecewise cubic Hermite slopes. No allocation or work slice is needed.
with Ricemath_Interp.Grid;

generic
   type Real is digits <>;
   with package Grids is new Ricemath_Interp.Grid (Real);
package Ricemath_Interp.Pchip with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   use Grids;
   --  Formula: zero at zero/opposite secants; otherwise the weighted harmonic mean
   --  (w1+w2)/(w1/m_left+w2/m_right), w1=2*h_right+h_left, w2=h_right+2*h_left.
   --  Ends: ((2*h0+h1)*m0-h0*m1)/(h0+h1), limited to zero for a sign unlike m0,
   --  or 3*m0 for unlike secant signs and magnitude >3*abs(m0). Reverse the right end.
   --  Two knots give the secant at both ends. All operations use Real.
   --  Units: X axis, Y value, D value/axis. X needs two knots; Y and D have its length.
   --  Errors in order: X count/finite/order; Y length/finite; D length;
   --  nonfinite computed D: Out_Of_Range "d". Output contents are not checked as input.
   procedure Pchip_Slopes
     (X, Y : Vector; D : in out Vector; Result : out Check_Result);
end Ricemath_Interp.Pchip;
