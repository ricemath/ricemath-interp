--  AAA rational approximation (adaptive Antoulas-Anderson): a barycentric rational function
--  fitted to real samples, a port of the Rust module aaa. The caller gives every array;
--  nothing is allocated.
with Ricemath_Interp.Grid;

generic
   type Real is digits <>;
   with package Grids is new Ricemath_Interp.Grid (Real);
package Ricemath_Interp.Aaa with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   use Grids;

   --  The largest number of support points.
   Largest_Degree : constant := 60;

   --  The number of support points M of a fit, or the error.
   type Fit_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            M : Natural;

         when False =>
            Err : Error;
      end case;
   end record;

   type Evaluation (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Real;

         when False =>
            Err : Error;
      end case;
   end record;

   --  Length of Work for N samples and at most Max_Degree support points:
   --  N + N D + 2 D D + D with D = Max_Degree.
   function Work_Len (N : Natural; Max_Degree : Natural) return Natural;

   --  Fits r(x) = (sum w_j f_j/(x - z_j)) / (sum w_j/(x - z_j)) to the samples (Z, F).
   --  Z: at least 2 finite, all different values; F: finite, same length as Z; Tolerance:
   --  finite, 0 or more (stop when the largest error is at or below Tolerance * max |F|);
   --  Max_Degree: 1 .. 60 (a value of N or more is cut to N - 1). Output needs 3 * Max_Degree
   --  entries: the first M are the support points, then M values, then M weights. Work needs
   --  Work_Len (Z'Length, Max_Degree) entries. Errors: Length_Mismatch "f", Too_Few_Points "z",
   --  Not_Finite "z" or "f", Invalid_Input ("tolerance", "max_degree" or equal points "z"),
   --  Buffer_Too_Short "out" or "work", Out_Of_Range "value" (a pole at a sample).
   procedure Fit
     (Z, F       : Vector;
      Tolerance  : Real;
      Max_Degree : Natural;
      Output     : in out Vector;
      Work       : in out Vector;
      Result     : out Fit_Result);

   --  Value of the fit at X. Output is the first 3 * M entries of the result of Fit. At a
   --  support point the stored value is returned. Errors: Invalid_Input "out" (empty or not
   --  a multiple of 3 long), Not_Finite "x", Out_Of_Range "value" (X at a pole).
   function Eval (Output : Vector; X : Real) return Evaluation;
end Ricemath_Interp.Aaa;
