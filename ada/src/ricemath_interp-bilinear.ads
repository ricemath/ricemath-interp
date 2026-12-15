--  Bilinear values and first partials on a rectilinear grid.
with Ricemath_Interp.Grid;

generic
   type Real is digits <>;
   with package Grids is new Ricemath_Interp.Grid (Real);
package Ricemath_Interp.Bilinear with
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

   --  Formula: sx=(px-xi)/hx, sy=(py-yj)/hy, a=z00+sx*(z10-z00),
   --  b=z01+sx*(z11-z01); value=a+sy*(b-a), dy=(b-a)/hy.
   --  dx=g0+sy*(g1-g0), g0=(z10-z00)/hx, g1=(z11-z01)/hx.
   --  Units: P in axis units; result [value, dx, dy] in Z, Z/X, Z/Y units.
   --  Each axis needs two knots; Z needs X'Length * Y'Length elements,
   --  stored at offset i * Y'Length + j for node (i,j).
   --  Errors, in order: X then Y count, finite, increasing; Z length, finite;
   --  Invalid_Input "p" for either nonfinite coordinate, then Outside_Grid.
   --  End_Piece extends the boundary cell. Nonfinite results give
   --  Out_Of_Range "value". Interior knots use the cell on their right.
   function Bilinear
     (X, Y, Z : Vector; P : Point; Rule : Extrapolate := Error_Outside)
      return Evaluation;
end Ricemath_Interp.Bilinear;
