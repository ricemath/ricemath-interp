--  The two libm functions that the Rust Float trait uses: sqrt and fma.
--  Both give the correctly rounded result, so the bits equal those of the
--  Rust crate "libm" 0.2.16 (MIT licence, see the notice in the body).

package Ricemath_Interp.Libm
  with SPARK_Mode => Off  --  Float arithmetic and bit conversion.
is

   --  The square root, rounded to nearest even.
   function Sqrt (X : Long_Float) return Long_Float;
   function Sqrtf (X : Float) return Float;

   --  X * Y + Z with one rounding.
   function Fma (X, Y, Z : Long_Float) return Long_Float;
   function Fmaf (X, Y, Z : Float) return Float;

end Ricemath_Interp.Libm;
