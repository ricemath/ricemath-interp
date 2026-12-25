--  Interpolation on a rectilinear grid in 3 and more dimensions.
--  Axes holds the knots of every axis one after the other; Counts(k) is the
--  number of knots of axis k (1 to 8 axes, 2 or more knots each, strictly
--  increasing). Z is row-major, last axis fastest: z[(i*ny+j)*nw+k] is the
--  value at (x(i), y(j), w(k)).
with Ricemath_Interp.Grid;

generic
   type Real is digits <>;
   with package Grids is new Ricemath_Interp.Grid (Real);
package Ricemath_Interp.Ndgrid with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   use Grids;

   --  What to do for a point outside the grid: an error (Outside_Grid), the
   --  edge value (the gradient of a moved axis is 0), or the end cell continued.
   type Outside_Rule is (Outside_Error, Outside_Edge, Outside_Extend);

   type Count_Array is array (Natural range <>) of Natural;

   type Quad is array (0 .. 3) of Real;
   type Point3 is array (0 .. 2) of Real;

   type Scalar_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Real;

         when False =>
            Err : Error;
      end case;
   end record;

   --  [value, d/dx, d/dy, d/dw].
   type Quad_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Values : Quad;

         when False =>
            Err : Error;
      end case;
   end record;

   --  Multilinear value at P (one coordinate for each axis), in Z units.
   --  Errors: Invalid_Input "axes"; Too_Few_Points, Not_Finite, Not_Increasing
   --  (name "axes[k]"); Length_Mismatch "axes", "z", "p"; Not_Finite "z";
   --  Invalid_Input "p"; Outside_Grid; Out_Of_Range "value".
   function Linear_ND
     (Axes   : Vector;
      Counts : Count_Array;
      Z, P   : Vector;
      Rule   : Outside_Rule := Outside_Error) return Scalar_Result;

   --  The same, with the partial derivatives written to Grad (one for each
   --  axis, Z units per axis unit). Wrong length of Grad: Length_Mismatch "grad".
   procedure Linear_ND_Grad
     (Axes   : Vector;
      Counts : Count_Array;
      Z, P   : Vector;
      Rule   : Outside_Rule;
      Grad   : in out Vector;
      Value  : out Real;
      Result : out Check_Result);

   --  Linear interpolation on 3 axes: [value, d/dx, d/dy, d/dw].
   function Linear3
     (X, Y, W, Z : Vector; P : Point3; Rule : Outside_Rule := Outside_Error)
      return Quad_Result;

   --  The value at the nearest knot (the lower one at a tie).
   function Nearest_ND
     (Axes   : Vector;
      Counts : Count_Array;
      Z, P   : Vector;
      Rule   : Outside_Rule := Outside_Error) return Scalar_Result;

   --  7*nx*ny*nw, the length of Slopes.
   function Tricubic_Slopes_Len (NX, NY, NW : Natural) return Natural;

   --  Slopes in 7 blocks of n = nx*ny*nw: zx, zy, zxy, zw, zxw, zyw, zxyw
   --  (not-a-knot splines in the tensor order). Work needs 3*max(nx,ny,nw).
   --  Errors: the axis and Z errors above; Length_Mismatch "slopes";
   --  Buffer_Too_Short "work"; Out_Of_Range "slopes".
   procedure Tricubic_Slopes
     (X, Y, W, Z   : Vector;
      Work, Slopes : in out Vector;
      Result       : out Check_Result);

   --  Tricubic Hermite interpolation: [value, d/dx, d/dy, d/dw].
   function Tricubic
     (X, Y, W, Z, Slopes : Vector;
      P                  : Point3;
      Rule               : Outside_Rule := Outside_Error) return Quad_Result;
end Ricemath_Interp.Ndgrid;
