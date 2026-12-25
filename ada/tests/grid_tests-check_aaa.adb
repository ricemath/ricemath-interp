--  Replay of tests/aaa_data/aaa.tsv with the tolerance of the Rust test, and invalid input.
with Ada.Text_IO;
with Ricemath_Interp.Aaa;
separate (Grid_Tests)
procedure Check_Aaa is
   package A is new Ricemath_Interp.Aaa (Real, G);
   Wide : constant Boolean := Real'Machine_Mantissa > 24;

   --  Count of the fields of S separated by the character Sep.
   function Count (S : String; Sep : Character) return Natural is
      N : Natural := 1;
   begin
      for C of S loop
         if C = Sep then
            N := N + 1;
         end if;
      end loop;
      return N;
   end Count;

   --  The K-th (from 1) field of S separated by Sep.
   function Field (S : String; Sep : Character; K : Positive) return String is
      First : Positive := S'First;
      N     : Natural := 1;
   begin
      for I in S'Range loop
         if S (I) = Sep then
            if N = K then
               return S (First .. I - 1);
            end if;
            N := N + 1;
            First := I + 1;
         end if;
      end loop;
      return S (First .. S'Last);
   end Field;

   function List (S : String) return Vector is
      V : Vector (0 .. Count (S, ';') - 1);
   begin
      for I in V'Range loop
         V (I) := Real (Long_Float'Value (Field (S, ';', I + 1)));
      end loop;
      return V;
   end List;

   File : Ada.Text_IO.File_Type;
   Rows : Natural := 0;
begin
   Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "../tests/aaa_data/aaa.tsv");
   while not Ada.Text_IO.End_Of_File (File) loop
      declare
         Line : constant String := Ada.Text_IO.Get_Line (File);
      begin
         if Line'Length > 0 and then Line (Line'First) /= '#' then
            declare
               Name : constant String := Field (Line, ASCII.HT, 1);
               Tol  : constant Real := Real (Long_Float'Value (Field (Line, ASCII.HT, 2)));
               Deg  : constant Natural := Natural'Value (Field (Line, ASCII.HT, 3));
               Z    : constant Vector := List (Field (Line, ASCII.HT, 4));
               F    : constant Vector := List (Field (Line, ASCII.HT, 5));
               Q    : constant Vector := List (Field (Line, ASCII.HT, 6));
               E    : constant Vector := List (Field (Line, ASCII.HT, 7));
               Bound : constant Real :=
                 (if not Wide then 2.0E-1
                  elsif Name = "rational33" then 1.0E-12
                  elsif Name = "exp" then 1.0E-14
                  else 1.0E-8);
               Output : Vector (0 .. 3 * Deg - 1) := [others => 0.0];
               Work   : Vector (0 .. A.Work_Len (Z'Length, Deg) - 1) := [others => 0.0];
               Res    : A.Fit_Result;
            begin
               if Wide then
                  A.Fit (Z, F, Tol, Deg, Output, Work, Res);
                  Assert (Res.Ok, "fit " & Name);
                  for K in Q'Range loop
                     declare
                        V : constant A.Evaluation :=
                          A.Eval (Output (0 .. 3 * Res.M - 1), Q (K));
                     begin
                        Assert (V.Ok, "eval " & Name);
                        Assert
                          (abs (V.Value - E (K)) / Real'Max (1.0, abs E (K)) < Bound,
                           "value " & Name);
                     end;
                  end loop;
               end if;
               Rows := Rows + 1;
            end;
         end if;
      end;
   end loop;
   Ada.Text_IO.Close (File);
   Assert (Rows >= 3, "reference rows");

   --  The example of docs/ada.md.
   declare
      Z   : constant Vector := [0.0, 1.0, 2.0, 3.0, 4.0, 5.0];
      F   : constant Vector := [1.0, 1.0 / 2.0, 1.0 / 3.0, 1.0 / 4.0, 1.0 / 5.0, 1.0 / 6.0];
      Out1 : Vector (0 .. 14) := [others => 0.0];
      Wk   : Vector (0 .. A.Work_Len (6, 5) - 1) := [others => 0.0];
      Res  : A.Fit_Result;
   begin
      A.Fit (Z, F, 1.0E-6, 5, Out1, Wk, Res);
      Assert (Res.Ok, "example fit");
      declare
         V : constant A.Evaluation := A.Eval (Out1 (0 .. 3 * Res.M - 1), 2.5);
      begin
         Assert (V.Ok and then abs (V.Value - 1.0 / 3.5) < 1.0E-4, "example value");
      end;
   end;

   declare
      Z    : constant Vector := [0.0, 1.0, 1.0];
      F    : constant Vector := [0.0, 1.0, 2.0];
      Out1 : Vector (0 .. 5) := [others => 0.0];
      Wk   : Vector (0 .. A.Work_Len (3, 2) - 1) := [others => 0.0];
      Res  : A.Fit_Result;
   begin
      A.Fit (Z, F, 1.0E-8, 2, Out1, Wk, Res);
      Assert (not Res.Ok and then Res.Err.Kind = Invalid_Input, "equal points");
      A.Fit (Z, F, 1.0E-8, 61, Out1, Wk, Res);
      Assert (not Res.Ok and then Res.Err.Kind = Invalid_Input, "degree");
      A.Fit (Z (0 .. 1), F, 1.0E-8, 2, Out1, Wk, Res);
      Assert (not Res.Ok and then Res.Err.Kind = Length_Mismatch, "length");
      A.Fit ([0.0, 1.0], [0.0, 1.0], 1.0E-8, 2, Out1 (0 .. 4), Wk, Res);
      Assert (not Res.Ok and then Res.Err.Kind = Buffer_Too_Short, "out short");
      declare
         V : constant A.Evaluation := A.Eval ([1.0, 5.0, 1.0], 3.0);
         B : constant A.Evaluation := A.Eval ([1.0, 5.0], 3.0);
      begin
         Assert (V.Ok and then V.Value = 5.0, "constant fit");
         Assert (not B.Ok and then B.Err.Kind = Invalid_Input, "eval length");
      end;
   end;
end Check_Aaa;
