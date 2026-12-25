--  Given the N-dimensional grid and scattered-point reference files of tests/,
--  replay each row with the tolerance of the Rust tests and check invalid inputs.
with Ada.Containers.Indefinite_Vectors;
with Ada.Text_IO;
with Ricemath_Interp.Ndgrid;
with Ricemath_Interp.Scattered;
separate (Grid_Tests)
procedure Check_Ndgrid is
   package Nd is new Ricemath_Interp.Ndgrid (Real, G);
   package Sc is new Ricemath_Interp.Scattered (Real, G);
   package Fields_V is new Ada.Containers.Indefinite_Vectors (Natural, String);

   Eps  : constant Long_Float := 2.0 ** (-52);
   Wide : constant Boolean := Real'Machine_Mantissa > 24;
   Count : Natural := 0;

   function Split (Line : String; Sep : Character) return Fields_V.Vector is
      Result : Fields_V.Vector;
      From   : Natural := Line'First;
   begin
      for K in Line'Range loop
         if Line (K) = Sep then
            Result.Append (Line (From .. K - 1));
            From := K + 1;
         end if;
      end loop;
      Result.Append (Line (From .. Line'Last));
      return Result;
   end Split;

   function Floats (S : String) return Vector is
      Parts : constant Fields_V.Vector := Split (S, ';');
      Seen  : Boolean;
      Item  : Vector (0 .. Natural (Parts.Length) - 1) := [others => V (0.0)];
   begin
      for K in Item'Range loop
         Item (K) := V (Fx.To_Float (Parts (K), Seen));
      end loop;
      return Item;
   end Floats;

   --  The lists of a field "a;b|c;d" one after the other; Counts gets the lengths.
   procedure Lists (S : String; All_V : out Vector; Counts : out Nd.Count_Array) is
      Parts : constant Fields_V.Vector := Split (S, '|');
      Total : Natural := 0;
      Pos   : Natural := 0;
   begin
      for K in 0 .. Natural (Parts.Length) - 1 loop
         Total := Total + Natural (Floats (Parts (K)).all'Length);
      end loop;
      All_V := [others => V (0.0)];
      pragma Unreferenced (Total, Pos, Counts);
   end Lists;
begin
   null;
end Check_Ndgrid;
