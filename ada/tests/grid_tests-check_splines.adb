--  Given the B-spline and smoothing reference files of tests/, replay each row
--  with the tolerance of the Rust tests and check invalid inputs.
with Ada.Containers.Indefinite_Vectors;
with Ada.Text_IO;
with Ricemath_Interp.Bspline;
with Ricemath_Interp.Smoothing;
separate (Grid_Tests)
procedure Check_Splines is
   package B is new Ricemath_Interp.Bspline (Real, G);
   package Sm is new Ricemath_Interp.Smoothing (Real, G);
   package Fields_V is new Ada.Containers.Indefinite_Vectors (Natural, String);

   Eps : constant Long_Float := 2.0 ** (-52);
   Wide : constant Boolean := Real'Machine_Mantissa > 24;
   Count : Natural := 0;

   --  The tab separated fields of a line (empty fields are kept).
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
      if S'Length = 0 then
         return Vector'(1 .. 0 => V (0.0));
      end if;
      for K in Item'Range loop
         Item (K) := V (Fx.To_Float (Parts (K), Seen));
      end loop;
      return Item;
   end Floats;

   function Num (S : String) return Long_Float is
   begin
      return Number (S);
   end Num;

   function Max_Abs (X : Vector) return Long_Float is
      M : Long_Float := 0.0;
   begin
      for Item of X loop
         M := Long_Float'Max (M, abs Long_Float (Item));
      end loop;
      return M;
   end Max_Abs;

   procedure Within (Got : Real; Want : Long_Float; Scale, K : Long_Float; What : String) is
   begin
      Assert
        (Near (Long_Float (Got), Want, K, Eps, Long_Float'Max (Scale, 1.0), Worst),
         What & Count'Image);
   end Within;

   procedure Ok (R : Check_Result; What : String) is
   begin
      Assert (R.Ok, What & Count'Image & " " & Code (R));
   end Ok;

   procedure Bspline_Row (F : Fields_V.Vector) is
      Kind  : constant String := F (0);
      K     : constant Natural := Natural (Num (F (1)));
      R     : Check_Result;
   begin
      if Kind = "basis" then
         declare
            Knots : constant Vector := Floats (F (2));
            Want  : constant Vector := Floats (F (6));
            Out_V : Vector (0 .. 7) := [others => V (0.0)];
            Full  : Vector (Want'Range) := [others => V (0.0)];
            Span  : Natural;
         begin
            B.Basis (Knots, K, V (Num (F (4))), Out_V, Span, R);
            Ok (R, "basis");
            for M in 0 .. K loop
               Full (Span - K + M) := Out_V (M);
            end loop;
            for J in Want'Range loop
               Within (Full (J), Long_Float (Want (J)), 1.0, 16.0, "basis");
            end loop;
         end;
      elsif Kind = "value" then
         declare
            Knots : constant Vector := Floats (F (2));
            C     : constant Vector := Floats (F (3));
            Order : constant Natural := Natural (Num (F (5)));
            Got   : Real;
         begin
            B.Derivative (Knots, C, K, V (Num (F (4))), Order, Error_Outside, Got, R);
            Ok (R, "value");
            Within (Got, Num (F (6)), Max_Abs (C) * 16.0 ** Order, 256.0, "value");
         end;
      elsif Kind = "integral" then
         declare
            Knots : constant Vector := Floats (F (2));
            C     : constant Vector := Floats (F (3));
            Ab    : constant Vector := Floats (F (4));
            Got   : Real;
         begin
            B.Integral (Knots, C, K, Ab (0), Ab (1), Got, R);
            Ok (R, "integral");
            Within (Got, Num (F (6)), Max_Abs (C), 256.0, "integral");
         end;
      elsif Kind = "interp" or else Kind = "lsq" then
         declare
            Lsq    : constant Boolean := Kind = "lsq";
            Xs     : constant Vector := Floats (F (3));
            Ys     : constant Vector := Floats (F (4));
            Sides  : constant Fields_V.Vector := Split (F (5), '|');
            Left   : constant Vector :=
              (if Lsq then Vector'(1 .. 0 => V (0.0)) else Floats (Sides (0)));
            Right  : constant Vector :=
              (if Lsq then Vector'(1 .. 0 => V (0.0)) else Floats (Sides (1)));
            Pair   : constant Fields_V.Vector := Split (F (6), '|');
            Q      : constant Vector := Floats (Pair (0));
            Want   : constant Vector := Floats (Pair (1));
            Knots  : constant Vector := Floats (if Lsq then F (2) else "");
            H      : constant Natural := (Natural'Max (K, 1) - 1) / 2;
            Nak    : constant Boolean := not Lsq and then F (2) = "nak";
            N_Coef : constant Natural :=
              (if Lsq then Knots'Length - K - 1
               elsif Nak then Xs'Length else Xs'Length + 2 * H);
            Kn     : Vector (0 .. (if Lsq then Knots'Length else N_Coef + K + 1) - 1) :=
              [others => V (0.0)];
            C      : Vector (0 .. N_Coef - 1) := [others => V (0.0)];
            Work   : Vector (0 .. B.Work_Len (N_Coef, K) - 1) := [others => V (0.0)];
            Got    : Real;
         begin
            if Lsq then
               B.Least_Squares (Knots, Xs, Ys, K, C, Work, R);
            else
               B.Interpolate_End
                 (Xs, Ys, K,
                  (if Nak then B.Not_A_Knot_End
                   elsif F (2) = "natural" then B.Natural_End
                   else B.Clamped_End),
                  Left, Right, Kn, C, Work, R);
            end if;
            Ok (R, Kind);
            for J in Q'Range loop
               B.Value_At ((if Lsq then Knots else Kn), C, K, Q (J), Got, R);
               Ok (R, Kind & " value");
               if Lsq then
                  Within (Got, Long_Float (Want (J)), 2.0, 1.0e6, Kind);
               else
                  Within (Got, Long_Float (Want (J)), 9.0, 4096.0, Kind);
               end if;
            end loop;
         end;
      end if;
   end Bspline_Row;

   procedure Smoothing_Row (F : Fields_V.Vector) is
      Kind : constant String := F (0);
   begin
      if Kind = "line" then
         return;
      end if;
      declare
         X     : constant Vector := Floats (F (2));
         Y     : constant Vector := Floats (F (3));
         W     : constant Vector := Floats (F (4));
         N     : constant Natural := X'Length;
         Fit   : Vector (0 .. N - 1) := [others => V (0.0)];
         Slope : Vector (0 .. N - 1) := [others => V (0.0)];
         Work  : Vector (0 .. Sm.Work_Len (N) - 1) := [others => V (0.0)];
         Res   : Sm.Fit_Result;
         R     : Check_Result;
         Sc    : constant Long_Float := Max_Abs (Y);
         Want  : constant Vector := Floats (F (if Kind = "sse" then 7 else 6));
         Top   : constant Long_Float := Long_Float'Max (Sc, 1.0);
      begin
         if Kind = "lam" then
            Sm.Fit_Lambda (X, Y, W, V (Num (F (5))), Fit, Slope, Work, Res, R);
            Ok (R, "lam");
            for J in Want'Range loop
               Within (Fit (J), Long_Float (Want (J)), Sc, 4096.0, "fit");
            end loop;
            Within (Res.Edf, Num (F (7)), Long_Float (N), 4096.0, "edf");
            Within (Res.Sse, Num (F (8)), Sc * Sc * Long_Float (N), 4096.0, "sse");
            Assert (Res.Lambda = V (Num (F (5))), "lambda");
         elsif Kind = "sse" then
            Sm.Fit_Sse (X, Y, W, V (Num (F (5))), Fit, Slope, Work, Res, R);
            Ok (R, "sse");
            Assert (abs (Long_Float (Res.Lambda) - Num (F (6))) <= 1.0e-7 * Num (F (6)),
                    "sse lambda" & Count'Image);
            Assert (abs (Long_Float (Res.Sse) - Num (F (5))) <= 1.0e-9 * Num (F (5)),
                    "sse target" & Count'Image);
            for J in Want'Range loop
               Assert (abs (Long_Float (Fit (J)) - Long_Float (Want (J))) <= 1.0e-7 * Top,
                       "sse fit" & Count'Image);
            end loop;
         elsif Kind = "gcv" then
            Sm.Fit_Gcv (X, Y, W, Fit, Slope, Work, Res, R);
            Ok (R, "gcv");
            if F (10) = "1" then
               Assert (abs (Long_Float (Res.Lambda) - Num (F (5))) <= 1.0e-4 * Num (F (5)),
                       "gcv lambda" & Count'Image);
               for J in Want'Range loop
                  Assert (abs (Long_Float (Fit (J)) - Long_Float (Want (J))) <= 1.0e-4 * Top,
                          "gcv fit" & Count'Image);
               end loop;
            end if;
         end if;
      end;
   end Smoothing_Row;

   procedure Replay_File (Path : String; Smoothing : Boolean) is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               Count := Count + 1;
               if Smoothing then
                  Smoothing_Row (Split (Line, ASCII.HT));
               else
                  Bspline_Row (Split (Line, ASCII.HT));
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
   end Replay_File;

   procedure Invalid_Inputs is
      T    : constant Vector := [0.0, 0.0, 1.0, 1.0];
      C    : constant Vector := [1.0, 2.0];
      X    : constant Vector := [0.0, 1.0, 2.0, 3.0];
      Y    : constant Vector := [0.0, 1.0, 0.0, 1.0];
      Out_V : Vector (0 .. 3) := [others => 0.0];
      Kn   : Vector (0 .. 7) := [others => 0.0];
      Co   : Vector (0 .. 3) := [others => 0.0];
      Work : Vector (0 .. 63) := [others => 0.0];
      Fit  : Vector (0 .. 3) := [others => 0.0];
      Slope : Vector (0 .. 3) := [others => 0.0];
      None : constant Vector (1 .. 0) := [others => 0.0];
      Span : Natural;
      Got  : Real;
      Res  : Sm.Fit_Result;
      R    : Check_Result;
   begin
      B.Value_At (T, C, 1, 0.5, Got, R);
      Assert (R.Ok and then Got = 1.5, "linear value");
      B.Value_At (T, C, 1, 2.0, Got, R);
      Want (R, "OutsideGrid");
      B.Basis (T, 8, 0.5, Out_V, Span, R);
      Want (R, "InvalidInput:k");
      B.Interpolate (X, Y, 8, Kn, Co, Work, R);
      Want (R, "InvalidInput:k");
      B.Interpolate (X, Y, 3, Kn (0 .. 7), Co, Work (0 .. 3), R);
      Assert (not R.Ok, "short work");
      Sm.Fit_Lambda (X, Y, None, -1.0, Fit, Slope, Work, Res, R);
      Want (R, "InvalidInput:lambda");
      Sm.Fit_Lambda (X, Y, None, 1.0, Fit (0 .. 2), Slope, Work, Res, R);
      Want (R, "LengthMismatch:fit");
      Sm.Fit_Lambda (X (0 .. 1), Y (0 .. 1), None, 1.0, Fit, Slope, Work, Res, R);
      Want (R, "TooFewPoints:x");
   end Invalid_Inputs;
begin
   Invalid_Inputs;
   if Wide then
      Replay_File ("../tests/bspline_data/bspline.tsv", False);
      Replay_File ("../tests/smoothing_data/smoothing.tsv", True);
      Assert (Count = 481, "rows replayed" & Count'Image);
   end if;
end Check_Splines;
