with Ricemath_Interp.Libm;

package body Ricemath_Interp.Float_Ops
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is

   Wide : constant Boolean := Real'Machine_Mantissa > 24;

   function From_F64 (V : Long_Float) return Real
   is (Real (V));

   function From_U32 (V : Natural) return Real
   is (Real (Long_Float (V)));

   function To_F64 (X : Real) return Long_Float
   is (Long_Float (X));

   function Abs_Of (X : Real) return Real
   is (abs X);

   function Sqrt (X : Real) return Real
   is (if Wide
       then Real (Libm.Sqrt (Long_Float (X)))
       else Real (Libm.Sqrtf (Float (X))));

   function Mul_Add (X, A, B : Real) return Real
   is (if Wide
       then Real (Libm.Fma (Long_Float (X), Long_Float (A), Long_Float (B)))
       else Real (Libm.Fmaf (Float (X), Float (A), Float (B))));

   function Is_NaN (X : Real) return Boolean
   is (X /= X);

   function Is_Finite (X : Real) return Boolean
   is (X = X and then abs X <= Real'Last);

end Ricemath_Interp.Float_Ops;
