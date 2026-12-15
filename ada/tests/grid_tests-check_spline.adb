--  Given spline fixtures and Rust tests, replay slopes in both IEEE types with the row bounds.
with Ricemath_Interp.Cubic;
with Ricemath_Interp.Periodic;
with Ricemath_Interp.Spline;

separate (Grid_Tests)
procedure Check_Spline is
   package S is new Ricemath_Interp.Spline (Real, G);
   package P is new Ricemath_Interp.Periodic (Real, G);
   package Cub is new Ricemath_Interp.Cubic (Real, G);
   Suffix : constant String :=
     (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");

   function Cell (Table : Fixture.Table; Row : Positive; Column : String) return String
   is (Fixture.Cell (Table, Row, Fixture.Column (Table, Column)));

   function Condition (Item : String; Extra : String) return S.End_Condition is
      Ends : constant Vector := (if Extra = "-" then [0.0, 0.0] else List (Extra));
   begin
      return
        (Kind  =>
           (if Item = "spline_natural" then Natural_Spline
            elsif Item = "spline_clamped" then Clamped
            elsif Item = "spline_second" then Second_Derivative
            else Not_A_Knot),
         Left  => Ends (0),
         Right => Ends (1));
   end Condition;

   procedure Compare (D : Vector; Want : String; Table : Fixture.Table; Row : Positive) is
      First : Positive := Want'First;
      Last  : Natural;
   begin
      for I in D'Range loop
         Last := First;
         while Last <= Want'Last and then Want (Last) /= ',' loop
            Last := Last + 1;
         end loop;
         Assert
           (Near (Long_Float (D (I)), Number (Want (First .. Last - 1)),
                  Number (Cell (Table, Row, "k")), Long_Float (C.Epsilon),
                  Number (Cell (Table, Row, "scale")), Worst),
            "slopes row" & Row'Image & " " & Cell (Table, Row, "case"));
         First := Last + 1;
      end loop;
   end Compare;

   --  Given one fixture row, the error code or the slopes match the row.
   procedure Row_Test
     (Table : Fixture.Table; Row : Positive; Item : String; Errors : in out Natural)
   is
      X    : constant Vector := List (Cell (Table, Row, "x"));
      Y    : constant Vector := List (Cell (Table, Row, "y"));
      D    : Vector (X'Range) := [others => 0.0];
      Work : Vector (0 .. 2 * X'Length) := [others => 0.0];
      R    : Check_Result;
   begin
      if Item = "spline_periodic" then
         P.Periodic_Spline_Slopes (X, Y, Work, D, R);
      else
         S.Cubic_Spline_Slopes
           (X, Y, Condition (Item, Cell (Table, Row, "extra")), Work, D, R);
      end if;
      Want (R, Cell (Table, Row, "error"));
      if R.Ok then
         Compare (D, Cell (Table, Row, "slopes"), Table, Row);
      else
         Errors := Errors + 1;
      end if;
   end Row_Test;

   procedure Replay_Item (Item : String; Expected, Expected_Errors : Natural) is
      Table        : constant Fixture.Table :=
        Fixture.Read ("../tests/fixtures/slopes" & Suffix);
      Rows, Errors : Natural := 0;
   begin
      for Row in 1 .. Fixture.Row_Count (Table) loop
         if Cell (Table, Row, "item") = Item then
            Rows := Rows + 1;
            Row_Test (Table, Row, Item, Errors);
         end if;
      end loop;
      Assert (Rows = Expected and Errors = Expected_Errors, Item & " row counts");
   end Replay_Item;

   --  Given point and integral fixtures, the curve and errors meet each row bound.
   procedure Curve_Row (Table : Fixture.Table; Row : Positive; Integral : Boolean;
                        Errors : in out Natural) is
      X : constant Vector := List (Cell (Table, Row, "x"));
      Y : constant Vector := List (Cell (Table, Row, "y"));
      D : Vector (X'Range) := [others => 0.0];
      Work : Vector (0 .. 2 * X'Length) := [others => 0.0];
      R : Check_Result;
      Values : Cub.Triple;
      Value : Real;
      Rule : constant Extrapolate :=
        (if Cell (Table, Row, "ext") = "error" then Error_Outside else End_Piece);
      function Num (Col : String) return Real is (V (Number (Cell (Table, Row, Col))));
      procedure Compare (Got : Real; Col, Scale : String) is
      begin
         Assert (Near (Long_Float (Got), Number (Cell (Table, Row, Col)),
                       Number (Cell (Table, Row, "k")), Long_Float (C.Epsilon),
                       Number (Cell (Table, Row, Scale)), Worst),
                 "curve row" & Row'Image & " " & Col);
      end Compare;
   begin
      if Cell (Table, Row, "item") = "spline_periodic" then
         P.Periodic_Spline_Slopes (X, Y, Work, D, R);
      else
         S.Cubic_Spline_Slopes
           (X, Y, Condition (Cell (Table, Row, "item"), Cell (Table, Row, "extra")),
            Work, D, R);
      end if;
      if R.Ok then
         if Integral then
            Cub.Integral (X, Y, D, Num ("a"), Num ("b"), Rule, Value, R);
         else
            Cub.Eval (X, Y, D, Num ("t"), Rule, Values, R);
         end if;
      end if;
      Want (R, Cell (Table, Row, "error"));
      if not R.Ok then
         Errors := Errors + 1;
      elsif Integral then
         Compare (Value, "integral", "scale");
      else
         Compare (Values (0), "value", "s0");
         Compare (Values (1), "d1", "s1");
         Compare (Values (2), "d2", "s2");
      end if;
   end Curve_Row;

   procedure Replay_Curves (Item : String; Integral : Boolean;
                            Expected, Expected_Errors : Natural) is
      Table : constant Fixture.Table := Fixture.Read
        ("../tests/fixtures/" & (if Integral then "integrals" else "points") & Suffix);
      Rows, Errors : Natural := 0;
   begin
      for Row in 1 .. Fixture.Row_Count (Table) loop
         if Cell (Table, Row, "item") = Item then
            Rows := Rows + 1;
            Curve_Row (Table, Row, Integral, Errors);
         end if;
      end loop;
      Assert (Rows = Expected and Errors = Expected_Errors, Item & " curve row counts");
   end Replay_Curves;

   procedure Properties is separate;

   --  Given short buffers, the length of d is checked before work (Rust buffer tests).
   procedure Buffer_Order is
      Line  : constant Vector := [0.0, 1.0];
      Three : constant Vector := [0.0, 1.0, 3.0];
      Wrap  : constant Vector := [1.0, 2.0, 1.0];
      Nat   : constant S.End_Condition := (Natural_Spline, 0.0, 0.0);
      Nan   : constant Real := Make_NaN;
      Empty : Vector (1 .. 0);
      No_Output : Vector (1 .. 0);
      One   : Vector (1 .. 1) := [0.0];
      Two   : Vector (1 .. 2) := [0.0, 0.0];
      Six   : Vector (1 .. 6) := [others => 0.0];
      D3    : Vector (1 .. 3) := [others => 0.0];
      Twin  : Vector (1 .. 2) := [others => 0.0];
      R     : Check_Result;
   begin
      P.Periodic_Spline_Slopes (Vector'(1 .. 0 => 0.0),
                                Vector'(1 .. 0 => 0.0), Empty, No_Output, R);
      Want (R, "TooFewPoints:x");
      S.Cubic_Spline_Slopes (Line, [1.0, 2.0], Nat, Empty, One, R);
      Assert (not R.Ok and then R.Err = (Length_Mismatch, To_Text ("d"), 2, 1), "d first");
      S.Cubic_Spline_Slopes (Line, [1.0, 2.0], Nat, One, Two, R);
      Assert (not R.Ok and then R.Err = (Buffer_Too_Short, To_Text ("work"), 2, 1), "work");
      S.Cubic_Spline_Slopes (Line, [1.0, 2.0], S.End_Condition'(Clamped, Nan, 0.0), Two, Twin, R);
      Assert (not R.Ok and then Code (R) = "InvalidInput:end", "end");
      S.Cubic_Spline_Slopes
        ([0.0, C.Min_Positive * C.Epsilon], [1.0, 2.0], Nat, Two, Twin, R);
      Assert (not R.Ok and then R.Err = (Out_Of_Range, To_Text ("d")), "overflow");
      S.Cubic_Spline_Slopes (Line, [1.0, 2.0], Nat, Two, Twin, R);
      Assert (R.Ok and then Twin = [1.0, 1.0], "line");
      P.Periodic_Spline_Slopes (Three, Wrap, Six (1 .. 5), D3, R);
      Assert (not R.Ok and then R.Err = (Buffer_Too_Short, To_Text ("work"), 6, 5), "pwork");
      P.Periodic_Spline_Slopes (Three, Wrap, Empty, Twin, R);
      Assert (not R.Ok and then R.Err = (Length_Mismatch, To_Text ("d"), 3, 2), "pd");
      P.Periodic_Spline_Slopes (Three, [1.0, 2.0, 3.0], Empty, Twin (1 .. 0), R);
      Want (R, "InvalidInput:y");
      P.Periodic_Spline_Slopes (Three, Wrap, Six, D3, R);
      Assert (R.Ok and then D3 (1) = D3 (3), "periodic end slope");
   end Buffer_Order;

   --  Given three periodic points, both slopes are the sum of the two secants (Rust test).
   procedure Three_Points is
      X : constant Vector := [0.0, 1.0, 3.0];
      Y : constant Vector := [1.0, 2.0, 1.0];
      D, W : Vector (0 .. 2) := [others => 0.0];
      Work : Vector (0 .. 5) := [others => 0.0];
      R : Check_Result;
   begin
      P.Periodic_Spline_Slopes (X, Y, Work, D, R);
      W := [others => (Y (1) - Y (0)) / (X (1) - X (0)) + (Y (2) - Y (1)) / (X (2) - X (1))];
      Assert (R.Ok and then D = W, "three points solve two unknowns");
      P.Periodic_Spline_Slopes (X, [4.0, 4.0, 4.0], Work, D, R);
      Assert (R.Ok and then (for all V of D => V = 0.0), "constant data");
   end Three_Points;
begin
   Buffer_Order;
   Properties;
   Three_Points;
   for Kind in 0 .. 4 loop
      declare
         Item : constant String :=
           (case Kind is
              when 0 => "spline_not_a_knot", when 1 => "spline_natural",
              when 2 => "spline_clamped", when 3 => "spline_second",
              when others => "spline_periodic");
         F32 : constant Boolean := Real'Machine_Mantissa = 24;
      begin
         Replay_Curves (Item, False, (if Kind = 4 then 120 else 204),
                        (if Kind = 4 then 15 elsif F32 then 36 else 23));
         Replay_Curves (Item, True,
                        (if Kind = 4 then (if F32 then 37 else 42)
                         elsif not F32 then 66 elsif Kind = 0 then 57 else 56),
                        (if Kind = 4 then 7 elsif F32 and Kind = 0 then 12 else 11));
      end;
   end loop;
   Replay_Item ("spline_not_a_knot", 17, (if Real'Machine_Mantissa = 24 then 7 else 6));
   Replay_Item ("spline_natural", 17, (if Real'Machine_Mantissa = 24 then 7 else 6));
   Replay_Item ("spline_clamped", 18, (if Real'Machine_Mantissa = 24 then 8 else 7));
   Replay_Item ("spline_second", 18, (if Real'Machine_Mantissa = 24 then 8 else 7));
   Replay_Item ("spline_periodic", 14, 7);
end Check_Spline;
