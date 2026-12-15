--  Given bicubic fixtures and Rust properties, check both IEEE types with row bounds.
with Ricemath_Interp.Bicubic;
with Ricemath_Interp.Spline;
separate (Grid_Tests)
procedure Check_Bicubic is
   package BC is new Ricemath_Interp.Bicubic (Real, G);
   package S is new Ricemath_Interp.Spline (Real, G);
   Table : constant Fixture.Table := Fixture.Read
     ("../tests/fixtures/grid2d" &
      (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv"));
   function Cell (Row : Positive; Col : String) return String
   is (Fixture.Cell (Table, Row, Fixture.Column (Table, Col)));
   function Case_Row (Name : String) return Positive is
   begin
      for Row in 1 .. Fixture.Row_Count (Table) loop
         if Cell (Row, "item") = "bicubic" and Cell (Row, "case") = Name then
            return Row;
         end if;
      end loop;
      Assert (False, "missing bicubic case " & Name);
      return 1;
   end Case_Row;
   procedure Replay_Rows is
      Rows, Errors : Natural := 0;
      procedure Row_Test (Row : Positive) is
         X : constant Vector := List (Cell (Row, "x"));
         Y : constant Vector := List (Cell (Row, "y"));
         Z : constant Vector := List (Cell (Row, "z"));
         D : Vector (0 .. 3 * X'Length * Y'Length - 1) := [others => 0.0];
         Work : Vector (0 .. 3 * Natural'Max (X'Length, Y'Length) - 1) := [others => 0.0];
         R : Check_Result;
         Got : BC.Evaluation;
         procedure Compare (I : Natural; Col, Scale : String) is
         begin
            Assert (Near (Long_Float (Got.Value (I)), Number (Cell (Row, Col)),
                          Number (Cell (Row, "k")), Long_Float (C.Epsilon),
                          Number (Cell (Row, Scale)), Worst),
                    "bicubic row" & Row'Image & " " & Col);
         end Compare;
      begin
         BC.Bicubic_Slopes (X, Y, Z, Work, D, R);
         if R.Ok then
            Got := BC.Bicubic
              (X, Y, Z, D, [V (Number (Cell (Row, "px"))), V (Number (Cell (Row, "py")))],
               (if Cell (Row, "ext") = "error" then Error_Outside else End_Piece));
            R := (if Got.Ok then (Ok => True) else (False, Got.Err));
         end if;
         Want (R, Cell (Row, "error"));
         if R.Ok then
            Compare (0, "value", "s0");
            Compare (1, "dx", "sx");
            Compare (2, "dy", "sy");
         else
            Errors := Errors + 1;
         end if;
      end Row_Test;
   begin
      for Row in 1 .. Fixture.Row_Count (Table) loop
         if Cell (Row, "item") = "bicubic" then
            Rows := Rows + 1;
            Row_Test (Row);
         end if;
      end loop;
      Assert (Rows = 140 and Errors = 17, "bicubic replay counts");
   end Replay_Rows;
   procedure Tensor is
      Row : constant Positive := Case_Row ("06-cubic-tensor");
      X : constant Vector := List (Cell (Row, "x"));
      Y : constant Vector := List (Cell (Row, "y"));
      Z : Vector (0 .. X'Length * Y'Length - 1);
      D : Vector (0 .. 3 * Z'Length - 1) := [others => 0.0];
      Work : Vector (0 .. 3 * Natural'Max (X'Length, Y'Length) - 1) := [others => 0.0];
      R : Check_Result;
      function P (T : Real) return Real is (1.0 - T + T * T / 2.0 + T * T * T / 4.0);
      function Q (T : Real) return Real is (1.0 - T + T * T * T);
      function DP (T : Real) return Real is (-1.0 + T + 0.75 * T * T);
      function DQ (T : Real) return Real is (-1.0 + 3.0 * T * T);
   begin
      for I in X'Range loop
         for J in Y'Range loop
            Z (I * Y'Length + J) := P (X (I)) * Q (Y (J));
         end loop;
      end loop;
      BC.Bicubic_Slopes (X, Y, Z, Work, D, R);
      Want (R, "-");
      for I in 0 .. 4 loop
         for J in 0 .. 3 loop
            declare
               PX : constant Real := X (X'First) + (X (X'Last) - X (X'First)) * (Real (I) + 0.5) / 5.0;
               PY : constant Real := Y (Y'First) + (Y (Y'Last) - Y (Y'First)) * (Real (J) + 0.5) / 4.0;
               Got : constant BC.Evaluation := BC.Bicubic (X, Y, Z, D, [PX, PY]);
               Expected : constant BC.Triple := [P (PX) * Q (PY), DP (PX) * Q (PY), P (PX) * DQ (PY)];
            begin
               Assert (Got.Ok, "tensor evaluation");
               for K in Expected'Range loop
                  Assert (abs (Got.Value (K) - Expected (K)) <=
                          256.0 * C.Epsilon * Real'Max (abs Expected (K), 1.0), "tensor component");
               end loop;
            end;
         end loop;
      end loop;
   end Tensor;
   procedure Nodes_And_Slopes is
      Row : constant Positive := Case_Row ("03-uneven");
      X : constant Vector := List (Cell (Row, "x"));
      Y : constant Vector := List (Cell (Row, "y"));
      Z : constant Vector := List (Cell (Row, "z"));
      D : Vector (7 .. 6 + 3 * Z'Length) := [others => 0.0];
      Work : Vector (5 .. 4 + 3 * Natural'Max (X'Length, Y'Length)) := [others => 0.0];
      Line, Expected, Scratch : Vector (X'Range) := [others => 0.0];
      R : Check_Result;
      Scale : Real := 0.0;
   begin
      BC.Bicubic_Slopes (X, Y, Z, Work, D, R);
      Want (R, "-");
      for Value of Z loop
         Scale := Real'Max (Scale, abs Value);
      end loop;
      for J in Y'Range loop
         for I in X'Range loop
            Line (I) := Z (I * Y'Length + J);
         end loop;
         S.Cubic_Spline_Slopes (X, Line, S.End_Condition'(Not_A_Knot, 0.0, 0.0), Scratch, Expected, R);
         Want (R, "-");
         for I in X'Range loop
            Assert (Same_Bits (Long_Float (D (D'First + I * Y'Length + J)),
                               Long_Float (Expected (I))), "x slope bits");
            declare
               Got : constant BC.Evaluation := BC.Bicubic (X, Y, Z, D, [X (I), Y (J)]);
            begin
               Assert (Got.Ok and then abs (Got.Value (0) - Z (I * Y'Length + J)) <=
                       64.0 * C.Epsilon * Scale, "node value");
            end;
         end loop;
      end loop;
   end Nodes_And_Slopes;
   procedure Errors is
      Unit : constant Vector := [0.0, 1.0];
      Z : constant Vector := [0.0, 0.0, 0.0, 0.0];
      Nan : constant Real := Make_NaN;
      D : Vector (0 .. 12) := [others => 0.0];
      Work : Vector (0 .. 8) := [others => 0.0];
      R : Check_Result;
      Got : BC.Evaluation;
      procedure Both (X, Y, Values : Vector; Expected : Error) is
      begin
         BC.Bicubic_Slopes (X, Y, Values, Work, D (0 .. 11), R);
         Assert (not R.Ok and then R.Err = Expected, "slope checks " & Message (Expected));
         Got := BC.Bicubic (X, Y, Values, D (0 .. 11), [Nan, Nan]);
         Assert (not Got.Ok and then Got.Err = Expected, "evaluation checks " & Message (Expected));
      end Both;
   begin
      Both (Vector'(1 .. 0 => 0.0), Unit, Z, (Too_Few_Points, To_Text ("x"), 0, 2));
      Both ([Nan], Unit, Z, (Too_Few_Points, To_Text ("x"), 1, 2));
      Both ([0.0, Nan], Unit, Z, (Not_Finite, To_Text ("x"), 1));
      Both ([0.0, 0.0], Unit, Z, (Not_Increasing, To_Text ("x"), 1));
      Both (Unit, Vector'(1 .. 0 => 0.0), Z, (Too_Few_Points, To_Text ("y"), 0, 2));
      Both (Unit, [0.0, Make_Inf], Z, (Not_Finite, To_Text ("y"), 1));
      Both (Unit, [1.0, 0.0], Z, (Not_Increasing, To_Text ("y"), 1));
      Both (Unit, Unit, Vector'(1 .. 0 => 0.0), (Length_Mismatch, To_Text ("z"), 4, 0));
      Both (Unit, Unit, [Nan, 0.0, 0.0, 0.0], (Not_Finite, To_Text ("z"), 0));
      BC.Bicubic_Slopes (Unit, Unit, Z, Work (1 .. 0), D (0 .. 10), R);
      Assert (not R.Ok and then R.Err = (Length_Mismatch, To_Text ("slopes"), 12, 11), "short output");
      BC.Bicubic_Slopes (Unit, Unit, Z, Work, D, R);
      Assert (not R.Ok and then R.Err = (Length_Mismatch, To_Text ("slopes"), 12, 13), "long output");
      BC.Bicubic_Slopes (Unit, Unit, Z, Work (0 .. 4), D (0 .. 11), R);
      Assert (not R.Ok and then R.Err = (Buffer_Too_Short, To_Text ("work"), 6, 5), "short work");
      Got := BC.Bicubic (Unit, Unit, Z, D (0 .. 10), [Nan, Nan]);
      Assert (not Got.Ok and then Got.Err = (Length_Mismatch, To_Text ("slopes"), 12, 11), "slopes before p");
      D (0) := Nan;
      Got := BC.Bicubic (Unit, Unit, Z, D (0 .. 11), [Nan, Nan]);
      Assert (not Got.Ok and then Got.Err = (Not_Finite, To_Text ("slopes"), 0), "finite slopes");
      D (0) := 0.0;
      for Rule in Extrapolate loop
         Got := BC.Bicubic (Unit, Unit, Z, D (0 .. 11), [Nan, 0.0], Rule);
         Assert (not Got.Ok and then Code (Got.Err) = "InvalidInput:p", "first coordinate");
         Got := BC.Bicubic (Unit, Unit, Z, D (0 .. 11), [-1.0, Nan], Rule);
         Assert (not Got.Ok and then Code (Got.Err) = "InvalidInput:p", "p before outside");
      end loop;
      BC.Bicubic_Slopes ([0.0, C.Min_Positive], Unit, [0.0, 0.0, 8.0, 8.0], Work, D (0 .. 11), R);
      Want (R, "OutOfRange:slopes");
   end Errors;
begin
   Replay_Rows;
   Tensor;
   Nodes_And_Slopes;
   Errors;
end Check_Bicubic;
