--  The public float constants of the Rust Float trait, for one float type.
--  A constant that Rust builds from an f64 is built from a Long_Float one.

generic
   type Real is digits <>;
package Ricemath_Interp.Constants
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is

   Zero         : constant Real := 0.0;
   One          : constant Real := 1.0;
   Two          : constant Real := 2.0;
   Three        : constant Real := 3.0;
   Half         : constant Real := Real (0.5);
   Epsilon      : constant Real := Real'Model_Epsilon * 2.0;
   Min_Positive : constant Real := Real'Model_Small;
   Max          : constant Real := Real'Last;
   Mantissa_Digits : constant Positive := Real'Machine_Mantissa;

end Ricemath_Interp.Constants;
