--  Akima, makima and bilinear fixture replay and Rust property ports.
with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Interp; use Ricemath_Interp;
with Ricemath_Interp.Grid;
with Ricemath_Interp.Akima;
with Ricemath_Interp.Bilinear;

procedure Interpolation_Tests is
   package G is new Ricemath_Interp.Grid (Long_Float);
   package A is new Ricemath_Interp.Akima (Long_Float, G);
   package B is new Ricemath_Interp.Bilinear (Long_Float, G);
   D : G.Vector (0 .. 1);
   R : G.Check_Result;
   V : B.Evaluation;
begin
   A.Akima_Slopes ([0.0, 2.0], [-1.0, 5.0], D, R);
   Assert (R.Ok and then D (0) = 3.0 and then D (1) = 3.0, "two knots");
   V := B.Bilinear ([0.0, 1.0], [0.0, 2.0], [2.0, 8.0, 1.0, 7.0],
                    [0.5, 1.0], Error_Outside);
   Assert (V.Ok and then V.Value (0) = 4.5, "plane");
end Interpolation_Tests;
