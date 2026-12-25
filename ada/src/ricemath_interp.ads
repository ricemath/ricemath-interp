--  Ricemath_Interp: piecewise interpolation, a port of the Rust crate.
--  An error is a value, not an exception.

package Ricemath_Interp
  with SPARK_Mode => On, Pure
is

   Version : constant String := "0.1.2";

   --  Longest name or reason text that an error holds.
   Max_Text : constant := 64;

   subtype Text_Length is Natural range 0 .. Max_Text;

   type Text is record
      Length : Text_Length := 0;
      Data   : String (1 .. Max_Text) := [others => ' '];
   end record;

   function To_Text (S : String) return Text
   with Pre => S'Length <= Max_Text;

   function Image (T : Text) return String;

   type Error_Kind is
     (Too_Few_Points,
      Not_Increasing,
      Not_Finite,
      Length_Mismatch,
      Buffer_Too_Short,
      Invalid_Input,
      Outside_Grid,
      Out_Of_Range,
      Duplicate_Points,
      Ill_Conditioned);

   --  One variant for each variant of the Rust Error enum.
   type Error (Kind : Error_Kind := Outside_Grid) is record
      case Kind is
         when Too_Few_Points =>
            TF_Name   : Text;
            TF_Count  : Natural;
            TF_Needed : Natural;

         when Not_Increasing | Not_Finite =>
            NI_Name  : Text;
            NI_Index : Natural;

         when Length_Mismatch =>
            LM_Name     : Text;
            LM_Expected : Natural;
            LM_Got      : Natural;

         when Buffer_Too_Short =>
            BS_Name   : Text;
            BS_Needed : Natural;
            BS_Got    : Natural;

         when Invalid_Input =>
            II_Name   : Text;
            II_Reason : Text;

         when Outside_Grid =>
            null;

         when Duplicate_Points =>
            DP_First  : Natural;
            DP_Second : Natural;

         when Ill_Conditioned =>
            IC_Log10 : Long_Long_Integer;

         when Out_Of_Range =>
            OR_Name : Text;
      end case;
   end record;

   --  The Rust Display text of an error.
   function Message (E : Error) return String;

   --  The rule for a point outside the grid.
   type Extrapolate is (Error_Outside, End_Piece);

   --  The end conditions of a spline.
   type End_Condition_Kind is
     (Not_A_Knot, Natural_Spline, Clamped, Second_Derivative);

   --  A result: a value or an error.
   type Status is (Ok, Failed);

   --  The public float constants of the Rust Float trait, for one float type.
   --  A constant that Rust builds from an f64 is built from a Long_Float one.
   generic
      type Real is digits <>;
   package Constants with
       SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
   is
      Zero            : constant Real := 0.0;
      One             : constant Real := 1.0;
      Two             : constant Real := 2.0;
      Three           : constant Real := 3.0;
      Half            : constant Real := 0.5;
      Epsilon         : constant Real := 2.0**(1 - Real'Machine_Mantissa);
      Min_Positive    : constant Real := 2.0**(Real'Machine_Emin - 1);
      Max             : constant Real := Real'Last;
      Mantissa_Digits : constant Positive := Real'Machine_Mantissa;

   end Constants;

end Ricemath_Interp;
