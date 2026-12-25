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

   Eps   : constant Long_Float := 2.0 ** (-52);
   Wide  : constant Boolean := Real'Machine_Mantissa > 24;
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

   --  The lists of a field "a;b|c;d" one after the other.
   function Joined (S : String) return Vector is
      Parts  : constant Fields_V.Vector := Split (S, '|');
      Result : Vector (0 .. S'Length) := [others => V (0.0)];
      Last   : Integer := -1;
   begin
      for K in 0 .. Natural (Parts.Length) - 1 loop
         declare
            L : constant Vector := Floats (Parts (K));
         begin
            Result (Last + 1 .. Last + L'Length) := L;
            Last := Last + L'Length;
         end;
      end loop;
      return Result (0 .. Last);
   end Joined;

   function Lengths (S : String) return Nd.Count_Array is
      Parts  : constant Fields_V.Vector := Split (S, '|');
      Result : Nd.Count_Array (0 .. Natural (Parts.Length) - 1) := [others => 0];
   begin
      for K in Result'Range loop
         Result (K) := Floats (Parts (K))'Length;
      end loop;
      return Result;
   end Lengths;

   function Scale_Of (Z : Vector) return Long_Float is
      M : Long_Float := 0.0;
   begin
      for Item of Z loop
         M := Long_Float'Max (M, abs Long_Float (Item));
      end loop;
      return 1.0 + 16.0 * M;
   end Scale_Of;

   procedure Within (Got : Real; Want : Long_Float; Scale, K : Long_Float; What : String) is
   begin
      Assert
        (Near (Long_Float (Got), Want, K, Eps, Scale, Worst),
         What & Count'Image);
   end Within;

   procedure Ndgrid_Row (F : Fields_V.Vector) is
      Axes  : constant Vector := Joined (F (1));
      Cnt   : constant Nd.Count_Array := Lengths (F (1));
      Z     : constant Vector := Floats (F (2));
      P     : constant Vector := Floats (F (3));
      Want_V : constant Vector := Floats (F (4));
      Scale : constant Long_Float := Scale_Of (Z);
      Grad  : Vector (0 .. Cnt'Length - 1) := [others => V (0.0)];
      Val   : Real;
      R     : Check_Result;
   begin
      if F (0) = "linear" then
         Nd.Linear_ND_Grad (Axes, Cnt, Z, P, Nd.Outside_Error, Grad, Val, R);
         Assert (R.Ok, "linear" & Count'Image & " " & Code (R));
         Within (Val, Long_Float (Want_V (0)), Scale, 450.0, "linear value");
         for K in Grad'Range loop
            Within (Grad (K), Long_Float (Want_V (1 + K)), Scale, 3600.0, "gradient");
         end loop;
         declare
            S : constant Nd.Scalar_Result := Nd.Linear_ND (Axes, Cnt, Z, P);
         begin
            Assert (S.Ok and then S.Value = Val, "value only" & Count'Image);
         end;
      elsif F (0) = "nearest" then
         declare
            S : constant Nd.Scalar_Result := Nd.Nearest_ND (Axes, Cnt, Z, P);
         begin
            Assert (S.Ok and then S.Value = Want_V (0), "nearest" & Count'Image);
         end;
      else
         declare
            X : constant Vector := Axes (0 .. Cnt (0) - 1);
            Y : constant Vector := Axes (Cnt (0) .. Cnt (0) + Cnt (1) - 1);
            W : constant Vector := Axes (Cnt (0) + Cnt (1) .. Axes'Last);
            Slopes : Vector (0 .. Nd.Tricubic_Slopes_Len (X'Length, Y'Length, W'Length) - 1) :=
              [others => V (0.0)];
            Work : Vector (0 .. 23) := [others => V (0.0)];
         begin
            Nd.Tricubic_Slopes (X, Y, W, Z, Work, Slopes, R);
            Assert (R.Ok, "slopes" & Count'Image & " " & Code (R));
            declare
               Q : constant Nd.Quad_Result :=
                 Nd.Tricubic (X, Y, W, Z, Slopes, [P (0), P (1), P (2)]);
            begin
               Assert (Q.Ok, "tricubic" & Count'Image);
               for K in 0 .. 3 loop
                  Within (Q.Values (K), Long_Float (Want_V (K)), Scale, 45_000.0, "tricubic");
               end loop;
            end;
         end;
      end if;
   end Ndgrid_Row;

   procedure Scattered_Row (F : Fields_V.Vector) is
      Pts   : constant Vector := Joined (F (5));
      Y     : constant Vector := Floats (F (6));
      Q     : constant Vector := Floats (F (7));
      Want_N : constant Long_Float := Number (F (8));
      Dim   : constant Natural := Natural'Value (F (2));
      Scale : constant Long_Float := 1.0 + abs Want_N;
   begin
      if F (0) = "idw" then
         declare
            S : constant Sc.Scalar_Result :=
              Sc.IDW_Value (Dim, Pts, Y, Natural'Value (F (4)), Q);
         begin
            Assert (S.Ok, "idw" & Count'Image);
            Within (S.Value, Want_N, Scale, 450.0, "idw");
         end;
      else
         declare
            K : constant Sc.Kernel :=
              (if F (1) = "thin_plate" then Sc.Thin_Plate
               elsif F (1) = "cubic" then Sc.Cubic
               elsif F (1) = "gaussian" then Sc.Gaussian else Sc.Multiquadric);
            Shape : constant Real := V (Number (F (3)));
            Coef  : Vector (0 .. Sc.RBF_Coef_Len (K, Dim, Y'Length) - 1) := [others => V (0.0)];
            Work  : Vector (0 .. Sc.RBF_Work_Len (K, Dim, Y'Length) - 1) := [others => V (0.0)];
            Cond  : Real;
            R     : Check_Result;
         begin
            Sc.RBF_Fit (K, Dim, Pts, Y, Shape, V (Number (F (4))), Work, Coef, Cond, R);
            Assert (R.Ok, "fit" & Count'Image & " " & Code (R));
            declare
               S : constant Sc.Scalar_Result := Sc.RBF_Value (K, Dim, Pts, Coef, Shape, Q);
            begin
               Assert (S.Ok, "value" & Count'Image);
               --  The Rust tolerance is 1e-8; a condition estimate above 1e10 limits it.
               Within (S.Value, Want_N, Scale, (if Cond > 1.0E10 then 4.5E9 else 4.5E7), "rbf");
            end;
         end;
      end if;
   end Scattered_Row;

   procedure Replay_File (Path : String; Scattered : Boolean) is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               Count := Count + 1;
               if Scattered then
                  Scattered_Row (Split (Line, ASCII.HT));
               else
                  Ndgrid_Row (Split (Line, ASCII.HT));
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
   end Replay_File;

   procedure Invalid_Inputs is
      A    : constant Vector := [0.0, 1.0];
      Z    : constant Vector := [0.0, 3.0, 2.0, 5.0, 1.0, 4.0, 3.0, 6.0];
      Axes : constant Vector := A & A & A;
      Cnt  : constant Nd.Count_Array := [2, 2, 2];
      Grad : Vector (0 .. 1) := [others => 0.0];
      Val  : Real;
      R    : Check_Result;
      Q    : constant Nd.Quad_Result := Nd.Linear3 (A, A, A, Z, [2.0, 0.5, 0.5], Nd.Outside_Edge);
      E    : constant Nd.Quad_Result := Nd.Linear3 (A, A, A, Z, [2.0, 0.5, 0.5]);
      Pts  : constant Vector := [0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
      Sl   : Vector (0 .. 55) := [others => 0.0];
      Work : Vector (0 .. 63) := [others => 0.0];
      Co   : Vector (0 .. 4) := [others => 0.0];
      Cond : Real;
   begin
      Assert (Q.Ok and then Q.Values (0) = 3.5 and then Q.Values (1) = 0.0, "edge");
      Assert (not E.Ok and then E.Err.Kind = Outside_Grid, "outside");
      Assert (not Nd.Linear_ND (Axes, Cnt, Z, [0.5, Make_NaN, 0.5]).Ok, "nan point");
      Want (Check_Result'(Ok => False, Err => Nd.Linear_ND (Axes, Cnt, Z (0 .. 6), [0.5, 0.5, 0.5]).Err),
            "LengthMismatch:z");
      Nd.Linear_ND_Grad (Axes, Cnt, Z, [0.5, 0.5, 0.5], Nd.Outside_Error, Grad, Val, R);
      Want (R, "LengthMismatch:grad");
      Nd.Tricubic_Slopes (A, A, A, Z, Work (0 .. 4), Sl, R);
      Want (R, "BufferTooShort:work");
      Sc.RBF_Fit (Sc.Thin_Plate, 2, Pts, [1.0, 2.0, 3.0, 4.0], 1.0, 0.0, Work, Co, Cond, R);
      Assert (not R.Ok and then R.Err.Kind = Duplicate_Points
              and then R.Err.DP_First = 0 and then R.Err.DP_Second = 3, "duplicate points");
      Sc.RBF_Fit (Sc.Gaussian, 2, Pts (0 .. 5), [1.0, 2.0, 3.0], 0.0, 0.0, Work, Co (0 .. 2), Cond, R);
      Want (R, "InvalidInput:shape");
      Sc.RBF_Fit (Sc.Thin_Plate, 2, [0.0, 0.0, 1.0, 1.0, 2.0, 2.0], [1.0, 2.0, 3.0], 1.0, 0.0,
                  Work, Co (0 .. 4), Cond, R);
      Want (R, "IllConditioned");
      Assert (not Sc.IDW_Value (1, [0.0, 1.0], [1.0, 2.0], 0, [0.5]).Ok, "power 0");
   end Invalid_Inputs;
begin
   Invalid_Inputs;
   if Wide then
      Replay_File ("../tests/ndgrid_data/ndgrid.tsv", False);
      Replay_File ("../tests/scattered_data/scattered.tsv", True);
      Assert (Count = 34 + 99, "rows replayed" & Count'Image);
   end if;
end Check_Ndgrid;
