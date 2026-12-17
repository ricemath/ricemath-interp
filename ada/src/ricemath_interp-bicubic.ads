--  Tensor not-a-knot cubic splines on a rectilinear grid.
with Ricemath_Interp.Grid;

generic
   type Real is digits <>;
   with package Grids is new Ricemath_Interp.Grid (Real);
package Ricemath_Interp.Bicubic with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   use Grids;
   type Point is array (0 .. 1) of Real;
   type Triple is array (0 .. 2) of Real;
   type Evaluation (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Triple;

         when False =>
            Err : Error;
      end case;
   end record;
   --  Not-a-knot derivatives: zx along X, zy along Y, zxy along Y of zx.
   --  Z[i*ny+j] is node (i,j); Slopes needs 3*nx*ny entries: zx, zy, zxy.
   --  Units: Z/X, Z/Y, Z/(X*Y); Work needs 3*max(nx,ny) entries.
   --  Checks X, Y, Z, Slopes length, Work length. Errors: Too_Few_Points,
   --  Not_Finite, Not_Increasing, Length_Mismatch, Buffer_Too_Short;
   --  solver or nonfinite slopes: Out_Of_Range "slopes".
   procedure Bicubic_Slopes
     (X, Y, Z      : Vector;
      Work, Slopes : in out Vector;
      Result       : out Check_Result);
   --  Hermite along X, then Y, returns [Z, Z/X, Z/Y] at P = [X,Y].
   --  Z needs nx*ny entries; Slopes uses the Bicubic_Slopes layout.
   --  Checks X, Y, Z, Slopes: grid, finite and length errors as above.
   --  Nonfinite P: Invalid_Input "p"; outside: Outside_Grid (Error_Outside).
   --  End_Piece extends patches; nonfinite results: Out_Of_Range "value".
   function Bicubic
     (X, Y, Z, Slopes : Vector; P : Point; Rule : Extrapolate := Error_Outside)
      return Evaluation;
end Ricemath_Interp.Bicubic;
