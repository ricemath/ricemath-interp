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
   --  Formula: not-a-knot splines give zx along X, zy along Y, zxy along Y
   --  of zx. Two knots give a line; three give a parabola. Z[i*ny+j] is node
   --  (i,j). Slopes has exactly 3*nx*ny entries in zx, zy, zxy blocks.
   --  Units: Z/X, Z/Y, Z/(X*Y). Work needs 3*max(nx,ny) entries.
   --  Checks X, Y (count, finite, order), Z (length, finite), Slopes length,
   --  then Work length. Errors: Too_Few_Points, Not_Finite, Not_Increasing,
   --  Length_Mismatch, Buffer_Too_Short; solver failures and nonfinite slopes
   --  give Out_Of_Range "slopes".
   procedure Bicubic_Slopes
     (X, Y, Z      : Vector;
      Work, Slopes : in out Vector;
      Result       : out Check_Result);
   --  Formula: Hermite cubics along X give values and Y slopes on both Y
   --  edges; Hermite interpolation along Y combines them and the X partials.
   --  Units: result [Z, Z/X, Z/Y]; P is [X,Y]. Z has nx*ny entries and
   --  Slopes has 3*nx*ny, in the layout from Bicubic_Slopes.
   --  Checks X, Y, Z, Slopes in order: count, finite, order, length errors.
   --  Nonfinite coordinates: Invalid_Input "p"; outside: Outside_Grid with
   --  Error_Outside. End_Piece extends boundary patches. Nonfinite requested
   --  results: Out_Of_Range "value".
   function Bicubic
     (X, Y, Z, Slopes : Vector; P : Point; Rule : Extrapolate := Error_Outside)
      return Evaluation;
end Ricemath_Interp.Bicubic;
