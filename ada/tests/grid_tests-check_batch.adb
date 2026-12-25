--  Replay of the linear and hermite rows of points.tsv as one-point batches at the
--  tolerance of the Rust test, the bits of Cubic.Eval for a sorted list, and invalid input.
with Ada.Directories;
with Ricemath_Interp.Batch;
with Ricemath_Interp.Cubic;
separate (Grid_Tests)
procedure Check_Batch is
   package Cu is new Ricemath_Interp.Cubic (Real, G);
   package Bt is new Ricemath_Interp.Batch (Real, G, Cu);
   Eps  : constant Long_Float := Long_Float (C.Epsilon);
   Dir  : constant String :=
     (if Ada.Directories.Exists ("../tests/fixtures/MANIFEST")
      then "../tests/fixtures/" else "../../tests/fixtures/");
   T    : constant Fx.Table :=
     Fx.Read (Dir & (if Real'Machine_Mantissa > 24 then "points.tsv" else "points_f32.tsv"));
   C_It : constant Natural := Fx.Column (T, "item");
   C_X  : constant Natural := Fx.Column (T, "x");
   C_Y  : constant Natural := Fx.Column (T, "y");
   C_D  : constant Natural := Fx.Column (T, "extra");
   C_Ex : constant Natural := Fx.Column (T, "ext");
   C_T  : constant Natural := Fx.Column (T, "t");
   C_Er : constant Natural := Fx.Column (T, "error");
   C_Va : constant Natural := Fx.Column (T, "value");
   C_S0 : constant Natural := Fx.Column (T, "s0");
   C_K  : constant Natural := Fx.Column (T, "k");
   Rows : Natural := 0;
   Err_Rows : Natural := 0;
   Worst : Long_Float := 0.0;
   Res  : Check_Result;
begin
   for R in 1 .. Fx.Row_Count (T) loop
      declare
         Item : constant String := Fx.Cell (T, R, C_It);
      begin
         if Item = "linear" or else Item = "hermite" then
            declare
               X    : constant Vector := List (Fx.Cell (T, R, C_X));
               Y    : constant Vector := List (Fx.Cell (T, R, C_Y));
               D    : constant Vector :=
                 (if Item = "hermite" then List (Fx.Cell (T, R, C_D)) else Y);
               Seen : Boolean;
               Pt   : constant Vector (0 .. 0) :=
                 [V (Fx.To_Float (Fx.Cell (T, R, C_T), Seen))];
               Rule : constant Extrapolate :=
                 (if Fx.Cell (T, R, C_Ex) = "error" then Error_Outside else End_Piece);
               Out_V : Vector (0 .. 0) := [0.0];
            begin
               if Item = "hermite" then
                  Bt.Cubic_Values_Sorted (X, Y, D, Pt, Rule, Out_V, Res);
               else
                  Bt.Linear_Values_Sorted (X, Y, Pt, Rule, Out_V, Res);
               end if;
               Rows := Rows + 1;
               Assert
                 (Code (Res) = Fx.Cell (T, R, C_Er),
                  "row" & Positive'Image (R) & ": got " & Code (Res));
               if Fx.Cell (T, R, C_Er) /= "-" then
                  Err_Rows := Err_Rows + 1;
               else
                  Assert
                    (Near
                       (Long_Float (Out_V (0)), Number (Fx.Cell (T, R, C_Va)),
                        Number (Fx.Cell (T, R, C_K)), Eps,
                        Number (Fx.Cell (T, R, C_S0)), Worst),
                     "value of row" & Positive'Image (R));
               end if;
            end;
         end if;
      end;
   end loop;
   Assert (Rows = 391 and then Err_Rows = 55, "rows" & Natural'Image (Rows) & Natural'Image (Err_Rows));

   --  A sorted list gives the bits of Cubic.Eval.
   declare
      X   : constant Vector := [0.0, 1.0, 2.5, 4.0];
      Y   : constant Vector := [1.0, -2.0, 0.5, 3.0];
      D   : constant Vector := [0.5, 1.0, -1.0, 2.0];
      Pts : constant Vector := [-0.5, 0.0, 0.25, 1.0, 1.0, 2.5, 3.9, 4.0, 5.0];
      Out_V : Vector (Pts'Range) := [others => 0.0];
      Tri : Cu.Triple;
   begin
      Bt.Cubic_Values_Sorted (X, Y, D, Pts, End_Piece, Out_V, Res);
      Want (Res, "-");
      for K in Pts'Range loop
         Cu.Eval (X, Y, D, Pts (K), End_Piece, Tri, Res);
         Assert (Out_V (K) = Tri (0), "bits at point" & Natural'Image (K));
      end loop;

      --  Invalid input.
      Bt.Cubic_Values_Sorted (X, Y, D, Pts, End_Piece, Out_V (0 .. 2), Res);
      Want (Res, "LengthMismatch:out");
      Bt.Cubic_Values_Sorted (X, Y, D, [1.0, 0.5], End_Piece, Out_V (0 .. 1), Res);
      Want (Res, "InvalidInput:t");
      Bt.Cubic_Values_Sorted (X, Y, D, [0.0, Make_NaN], End_Piece, Out_V (0 .. 1), Res);
      Want (Res, "InvalidInput:t");
      Out_V := [others => 7.0];
      Bt.Linear_Values_Sorted (X, Y, [0.0, 1.0, 9.0], Error_Outside, Out_V (0 .. 2), Res);
      Want (Res, "OutsideGrid");
      Assert (Out_V (0) = 1.0 and then Out_V (1) = -2.0 and then Out_V (2) = 7.0,
              "values before the bad point are written");
      Bt.Linear_Values_Sorted (X, Y (0 .. 2), [0.0], End_Piece, Out_V (0 .. 0), Res);
      Want (Res, "LengthMismatch:y");
   end;
end Check_Batch;
