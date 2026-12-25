--  Interpolation between scattered points in 1, 2 and 3 dimensions: radial
--  basis functions (RBF) and inverse-distance weighting (IDW).
--  Pts holds n points row-major (Pts(i*dim+k)); Y holds the n values.
with Ricemath_Interp.Grid;

generic
   type Real is digits <>;
   with package Grids is new Ricemath_Interp.Grid (Real);
package Ricemath_Interp.Scattered with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   use Grids;

   --  Thin_Plate: r^2 ln r, degree 1 tail. Cubic: r^3, degree 1 tail.
   --  Gaussian: exp(-(e r)^2), no tail. Multiquadric: sqrt(1+(e r)^2), constant
   --  tail. Shape (e, 1 per length) is used by the last two and must be above 0.
   type Kernel is (Thin_Plate, Cubic, Gaussian, Multiquadric);

   type Scalar_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Real;

         when False =>
            Err : Error;
      end case;
   end record;

   --  Tail terms: constant, then one for each coordinate.
   function RBF_Tail_Len (K : Kernel; Dim : Natural) return Natural;
   --  Length of Coef: n weights then the tail.
   function RBF_Coef_Len (K : Kernel; Dim, N : Natural) return Natural;
   --  Length of Work: the square of RBF_Coef_Len.
   function RBF_Work_Len (K : Kernel; Dim, N : Natural) return Natural;

   --  Fits the model and fills Coef; Condition is the estimate of the condition
   --  number. Smoothing (0 or more) is added to the diagonal: 0 interpolates.
   --  Errors: Invalid_Input (dim, shape, smoothing), Too_Few_Points,
   --  Length_Mismatch (pts, coef), Not_Finite (pts, y), Buffer_Too_Short (work),
   --  Duplicate_Points, Ill_Conditioned, Out_Of_Range "coef".
   procedure RBF_Fit
     (K                : Kernel;
      Dim              : Natural;
      Pts, Y           : Vector;
      Shape, Smoothing : Real;
      Work, Coef       : in out Vector;
      Condition        : out Real;
      Result           : out Check_Result);

   --  The value of the fitted model at P (Dim coordinates), in Y units.
   --  Errors: Invalid_Input (dim, shape, p, coef), Length_Mismatch (p, pts),
   --  Out_Of_Range "value".
   function RBF_Value
     (K : Kernel; Dim : Natural; Pts, Coef : Vector; Shape : Real; P : Vector)
      return Scalar_Result;

   --  Inverse-distance (Shepard) value with weights 1/d^Power (Power >= 1).
   --  Errors: Invalid_Input (dim, power, p), Too_Few_Points, Length_Mismatch
   --  (pts, p), Not_Finite (pts, y), Out_Of_Range "value".
   function IDW_Value
     (Dim : Natural; Pts, Y : Vector; Power : Natural; P : Vector)
      return Scalar_Result;
end Ricemath_Interp.Scattered;
