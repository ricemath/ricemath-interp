with Ada.Long_Float_Text_IO;
with Ricemath_Interp;          use Ricemath_Interp;
with Ricemath_Interp.Bilinear;
with Ricemath_Interp.Grid;
with Ricemath_Interp.Pchip;

package body Example_Run is

   package Grids is new Ricemath_Interp.Grid (Long_Float);
   package Slopes is new Ricemath_Interp.Pchip (Long_Float, Grids);
   package Plane is new Ricemath_Interp.Bilinear (Long_Float, Grids);

   function Image (V : Long_Float) return String is
      Text : String (1 .. 12);
   begin
      Ada.Long_Float_Text_IO.Put (Text, V, Aft => 3, Exp => 0);
      for I in Text'Range loop
         if Text (I) /= ' ' then
            return Text (I .. Text'Last);
         end if;
      end loop;
      return Text;
   end Image;

   procedure Run (Put_Line : not null access procedure (S : String)) is
      X     : constant Grids.Vector := [0.0, 1.0, 3.0];
      Y     : constant Grids.Vector := [0.0, 1.0, 5.0];
      D     : Grids.Vector (0 .. 2) := [others => 0.0];
      Check : Grids.Check_Result;
      Axis  : constant Grids.Vector := [0.0, 1.0];
      Z     : constant Grids.Vector := [0.0, 1.0, 2.0, 3.0];
   begin
      Check := Grids.Check_Grid ("x", X, 2);
      Put_Line ("good grid: " & Boolean'Image (Check.Ok));
      Slopes.Pchip_Slopes (X, Y, D, Check);
      Put_Line ("slope at 1: " & Image (D (1)));

      declare
         Hit : constant Plane.Evaluation :=
           Plane.Bilinear (Axis, Axis, Z, [0.5, 0.5]);
      begin
         Put_Line ("bilinear value: " & Image (Hit.Value (0)));
         Put_Line ("bilinear d/dx: " & Image (Hit.Value (1)));
      end;

      Check := Grids.Check_Grid ("x", [0.0, 1.0, 1.0], 2);
      Put_Line ("bad grid: " & Message (Check.Err));
      declare
         Miss : constant Plane.Evaluation :=
           Plane.Bilinear (Axis, Axis, Z, [2.0, 0.5]);
      begin
         Put_Line ("outside: " & Message (Miss.Err));
      end;
   end Run;

end Example_Run;
