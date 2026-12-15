--  The operations of the Rust Float trait that the functions use, for one
--  float type. Sqrt and Mul_Add go through the ports of libm.

generic
   type Real is digits <>;
package Ricemath_Interp.Float_Ops with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is

   --  The value nearest to V (a Long_Float constant becomes Real (C64)).
   function From_F64 (V : Long_Float) return Real;

   function From_U32 (V : Natural) return Real;

   --  The value as a Long_Float (exact).
   function To_F64 (X : Real) return Long_Float;

   function Abs_Of (X : Real) return Real;
   function Sqrt (X : Real) return Real;
   function Mul_Add (X, A, B : Real) return Real;
   function Is_NaN (X : Real) return Boolean;
   function Is_Finite (X : Real) return Boolean;

end Ricemath_Interp.Float_Ops;
