with AUnit.Assertions; use AUnit.Assertions;
with Fixture;
with Replay, Ricemath_Interp.Akima, Ricemath_Interp.Bilinear; use Replay;
with Ricemath_Interp;  use Ricemath_Interp;
with Ricemath_Interp.Float_Ops;
with Ricemath_Interp.Grid;

package body Grid_Tests is

   package G is new Ricemath_Interp.Grid (Real);
   package Ops is new Ricemath_Interp.Float_Ops (Real);
   use G;
   package A is new Ricemath_Interp.Akima (Real, G);
   package B is new Ricemath_Interp.Bilinear (Real, G);
   package C is new Constants (Real);

   function Make_NaN return Real is
      Z : constant Real := Ops.From_U32 (0);
   begin
      return Z / Z;
   end Make_NaN;

   function Make_Inf return Real is
      Z : constant Real := Ops.From_U32 (0);
   begin
      return 1.0 / Z;
   end Make_Inf;

   function V (X : Long_Float) return Real
   is (Ops.From_F64 (X));

   function Img (N : Natural) return String is
      S : constant String := Natural'Image (N);
   begin
      return S (S'First + 1 .. S'Last);
   end Img;

   --  The code of an error as the fixtures write it: Kind[:name[:index]].
   function Code (E : Error) return String is
   begin
      case E.Kind is
         when Too_Few_Points  =>
            return "TooFewPoints:" & Image (E.TF_Name);

         when Not_Increasing  =>
            return
              "NotIncreasing:" & Image (E.NI_Name) & ":" & Img (E.NI_Index);

         when Not_Finite      =>
            return "NotFinite:" & Image (E.NI_Name) & ":" & Img (E.NI_Index);

         when Length_Mismatch =>
            return "LengthMismatch:" & Image (E.LM_Name);

         when Buffer_Too_Short =>
            return "BufferTooShort:" & Image (E.BS_Name);

         when Invalid_Input   =>
            return "InvalidInput:" & Image (E.II_Name);

         when Outside_Grid    =>
            return "OutsideGrid";

         when Duplicate_Points =>
            return "DuplicatePoints";

         when Ill_Conditioned =>
            return "IllConditioned";

         when Out_Of_Range    =>
            return "OutOfRange:" & Image (E.OR_Name);
      end case;
   end Code;

   function Code (R : Check_Result) return String
   is (if R.Ok then "-" else Code (R.Err));

   procedure Want (R : Check_Result; Text : String) is
   begin
      Assert (Code (R) = Text, "got " & Code (R) & ", want " & Text);
   end Want;

   procedure Check_Order is
      Nan : constant Real := Make_NaN;
      Inf : constant Real := Make_Inf;
      Few : constant Check_Result := Check_Grid ("x", [V (1.0)], 2);
      Len : constant Check_Result := Check_Values ("y", [V (1.0), V (2.0)], 3);
   begin
      Want (Few, "TooFewPoints:x");
      Assert (Few.Err.TF_Count = 1 and Few.Err.TF_Needed = 2, "count, needed");
      Want (Check_Grid ("x", [V (0.0), Nan, V (0.0)], 2), "NotFinite:x:1");
      Want
        (Check_Grid ("y", [V (0.0), V (2.0), V (1.0)], 2),
         "NotIncreasing:y:2");
      Want (Check_Grid ("x", [V (-1.0), V (0.0), V (1.0E30)], 3), "-");
      Want
        (Check_Grid ("x", [V (0.0), V (1.0), V (1.0)], 2),
         "NotIncreasing:x:2");
      Want (Len, "LengthMismatch:y");
      Assert (Len.Err.LM_Expected = 3 and Len.Err.LM_Got = 2, "expected, got");
      Want (Check_Values ("y", [V (1.0), Inf], 2), "NotFinite:y:1");
      Want (Check_Values ("y", [V (-2.0), V (1.0)], 2), "-");
      Want (Check_Values ("y", [Nan], 2), "LengthMismatch:y");
   end Check_Order;

   procedure Interval_Rule is
      X  : constant Vector := [V (0.0), V (0.5), V (1.0), V (3.0), V (3.5)];
      T  : constant array (1 .. 10) of Long_Float :=
        [-1.0, 0.0, 0.25, 0.5, 0.75, 1.0, 2.9, 3.0, 3.5, 8.0];
      I  : constant array (1 .. 10) of Natural :=
        [0, 0, 0, 1, 1, 2, 2, 3, 3, 3];
      Sq : Vector (0 .. 8) := [others => V (0.0)];
   begin
      for K in T'Range loop
         Assert
           (Find_Interval (X, V (T (K))) = I (K),
            "t =" & Long_Float'Image (T (K)));
      end loop;
      Assert (Find_Interval (X, Make_NaN) = 0, "NaN");
      Assert (Find_Interval ([V (1.0)], V (2.0)) = 0, "one point");
      Assert (Find_Interval (Vector'(1 .. 0 => V (0.0)), V (0.0)) = 0, "none");
      for K in Sq'Range loop
         Sq (K) := V (Long_Float (K * K));
      end loop;
      for K in 0 .. 7 loop
         Assert (Find_Interval (Sq, Sq (K)) = K, "knot" & Natural'Image (K));
         Assert
           (Find_Interval (Sq, (Sq (K) + Sq (K + 1)) / 2.0) = K,
            "middle" & Natural'Image (K));
      end loop;
      --  A vector that does not start at 0 gives the same pieces.
      declare
         Y : constant Vector (5 .. 9) := X;
      begin
         Assert (Find_Interval (Y, V (0.75)) = 1, "offset start");
      end;
   end Interval_Rule;

   procedure Outside_Rule is
      X : constant Vector := [V (0.0), V (1.0), V (2.0)];
      R : Locate_Result := Locate ("t", X, V (2.0), Error_Outside);
   begin
      Assert (R.Ok and then R.Index = 1, "closed end");
      R := Locate ("t", X, V (2.5), Error_Outside);
      Assert (not R.Ok and then R.Err.Kind = Outside_Grid, "outside");
      R := Locate ("t", X, V (-0.5), End_Piece);
      Assert (R.Ok and then R.Index = 0, "end piece left");
      R := Locate ("t", X, Make_Inf, End_Piece);
      Assert
        (not R.Ok
         and then R.Err.Kind = Invalid_Input
         and then Image (R.Err.II_Name) = "t"
         and then Image (R.Err.II_Reason) = "must be finite",
         "inf");
      R := Locate ("t", X, Make_NaN, Error_Outside);
      Assert (not R.Ok and then R.Err.Kind = Invalid_Input, "nan");
      Assert (Extrapolate'First = Error_Outside, "the default rule");
   end Outside_Rule;

   procedure Checked_Access is
      Values : Vector := [V (1.0), V (2.0)];
      Item   : Real;
      Res    : Check_Result;
   begin
      Get (Values, 1, Item, Res);
      Assert (Res.Ok and Item = V (2.0), "get 1");
      Get (Values, 2, Item, Res);
      Want (Res, "InvalidInput:index");
      Assert (Image (Res.Err.II_Reason) = "outside validated slice", "reason");
      Set (Values, 2, V (9.0), Res);
      Want (Res, "InvalidInput:index");
      Set (Values, 1, V (3.0), Res);
      Assert (Res.Ok and Values = [V (1.0), V (3.0)], "set 1");
   end Checked_Access;

   package Fx renames Fixture;

   --  The numbers of a comma list, as reals.
   function List (Field : String) return Vector is
      Out_V : Vector (0 .. Field'Length) := [others => V (0.0)];
      N     : Natural := 0;
      From  : Natural := Field'First;
      Seen  : Boolean;

      procedure Take (Last : Natural) is
      begin
         Out_V (N) := V (Fx.To_Float (Field (From .. Last), Seen));
         N := N + 1;
      end Take;
   begin
      for K in Field'Range loop
         if Field (K) = ',' then
            Take (K - 1);
            From := K + 1;
         end if;
      end loop;
      Take (Field'Last);
      return Out_V (0 .. N - 1);
   end List;

   procedure Replay (Path : String; Rows, Error_Rows : out Natural) is
      T     : constant Fx.Table := Fx.Read (Path);
      C_It  : constant Natural := Fx.Column (T, "item");
      C_X   : constant Natural := Fx.Column (T, "x");
      C_Y   : constant Natural := Fx.Column (T, "y");
      C_Ext : constant Natural := Fx.Column (T, "ext");
      C_T   : constant Natural := Fx.Column (T, "t");
      C_Er  : constant Natural := Fx.Column (T, "error");

      --  The code that the grid functions give for one row.
      function Got_Code (R : Positive) return String is
         X    : constant Vector := List (Fx.Cell (T, R, C_X));
         Y    : constant Vector := List (Fx.Cell (T, R, C_Y));
         Seen : Boolean;
         Pt   : constant Real := V (Fx.To_Float (Fx.Cell (T, R, C_T), Seen));
         Rule : constant Extrapolate :=
           (if Fx.Cell (T, R, C_Ext) = "error"
            then Error_Outside
            else End_Piece);
         Grid : Check_Result := Check_Grid ("x", X, 2);
         Loc  : Locate_Result;
      begin
         if Grid.Ok then
            Grid := Check_Values ("y", Y, X'Length);
         end if;
         if not Grid.Ok then
            return Code (Grid);
         end if;
         Loc := Locate ("t", X, Pt, Rule);
         if not Loc.Ok then
            return Code (Loc.Err);
         end if;
         Assert (Loc.Index + 1 < X'Length, "piece of row" & Positive'Image (R));
         return "-";
      end Got_Code;
   begin
      Rows := 0;
      Error_Rows := 0;
      Assert (C_It * C_X * C_Y * C_Ext * C_T * C_Er > 0, "columns");
      for R in 1 .. Fx.Row_Count (T) loop
         if Fx.Cell (T, R, C_It) = "linear" then
            Rows := Rows + 1;
            if Fx.Cell (T, R, C_Er) /= "-" then
               Error_Rows := Error_Rows + 1;
            end if;
            declare
               Got : constant String := Got_Code (R);
            begin
               Assert
                 (Got = Fx.Cell (T, R, C_Er),
                  "row" & Positive'Image (R) & ": got " & Got & ", want "
                  & Fx.Cell (T, R, C_Er));
            end;
         end if;
      end loop;
   end Replay;

   Worst : Long_Float := 0.0;
   function Number (S : String) return Long_Float is
      Seen : Boolean;
   begin
      return Fixture.To_Float (S, Seen);
   end Number;
   procedure Check_Pchip is separate;
   procedure Check_Spline is separate;
   procedure Check_Bicubic is separate;
   procedure Check_Splines is separate;
   procedure Check_Rational is separate;
   procedure Check_Aaa is separate;
   procedure Check_Batch is separate;
   procedure Check_Ndgrid is separate;
   procedure Check_Uncertain is separate;

   type Method is access procedure (X, Y : Vector; D : in out Vector; Result : out Check_Result);
   Methods : constant array (Boolean) of Method :=
     [False => A.Akima_Slopes'Access, True => A.Makima_Slopes'Access];
   procedure Row_Test
     (T : Fixture.Table; Row : Positive; Name : String; Errors : in out Natural) is
      function Cell (Row : Positive; Col : String) return String is
        (Fixture.Cell (T, Row, Fixture.Column (T, Col)));
         X : constant Vector := List (Cell (Row, "x"));
         Y : constant Vector := List (Cell (Row, "y"));
         D : Vector (X'Range);
         R : Check_Result;
         Value : B.Triple := [others => 0.0];
         function Num (Col : String) return Real is
           (Ops.From_F64 (Number (Cell (Row, Col))));
         procedure Compare (Got : Real; Col, Scale : String) is
         begin
            Assert (Near (Long_Float (Got), Number (Cell (Row, Col)),
                    Number (Cell (Row, "k")), Long_Float (C.Epsilon),
                    Number (Cell (Row, Scale)), Worst), Name & Row'Image & ":" & Col);
         end Compare;
      begin
         if Name (Name'First) = 'g' then
            declare
               V : constant B.Evaluation := B.Bilinear
                 (X, Y, List (Cell (Row, "z")), [Num ("px"), Num ("py")],
                  (if Cell (Row, "ext") = "error" then Error_Outside else End_Piece));
            begin
               R := (if V.Ok then (Ok => True) else (False, V.Err));
               if V.Ok then Value := V.Value; end if;
            end;
         else
            Methods (Cell (Row, "item") = "makima").all (X, Y, D, R);
         end if;
         Assert ((if R.Ok then "-" else Code (R.Err)) = Cell (Row, "error"), Name & Row'Image & ": error");
         if not R.Ok then Errors := Errors + 1; return; end if;
         if Name (Name'First) = 's' then
            declare
               Want : constant String := Cell (Row, "slopes");
               First : Positive := Want'First;
               Last : Natural;
            begin
               for I in D'Range loop
                  Last := First;
                  while Last <= Want'Last and then Want (Last) /= ',' loop
                     Last := Last + 1;
                  end loop;
                  Assert (Near (Long_Float (D (I)), Number (Want (First .. Last - 1)),
                          Number (Cell (Row, "k")), Long_Float (C.Epsilon),
                          Number (Cell (Row, "scale")), Worst), Name & Row'Image);
                  First := Last + 1;
               end loop;
            end;
         else
            Compare (Value (0), "value", "s0");
            Compare (Value (1), "dx", "sx");
            Compare (Value (2), "dy", "sy");
         end if;
      end Row_Test;
   procedure Replay_File (Name : String; Expected, Error_Count : Natural) is
      T : constant Fixture.Table := Fx.Read ("../tests/fixtures/" & Name);
      Rows, Errors : Natural := 0;
      function Cell (Row : Positive; Col : String) return String is
        (Fixture.Cell (T, Row, Fixture.Column (T, Col)));
   begin
      for Row in 1 .. Fixture.Row_Count (T) loop
         if Cell (Row, "item") in "akima" | "makima" | "bilinear" then
            Row_Test (T, Row, Name, Errors);
            Rows := Rows + 1;
         end if;
      end loop;
      Assert (Rows = Expected and Errors = Error_Count, Name & ": row counts");
   end Replay_File;
   procedure Akima_Properties is
      X : constant Vector := [0.0, 0.25, 0.5, 1.0, 1.5, 2.0, 3.0, 4.0];
      Y, D, Before : Vector (X'Range);
      R : Check_Result;
      Bad, Two : Vector (5 .. 6) := [others => 99.0];
      Flat_X : constant Vector := [for I in 0 .. 8 => Real (I)];
      Flat_Y : constant Vector := [0.0, 1.0, 1.0, 1.0, 0.0, -1.0, -1.0, 2.0, 2.0];
      Flat_D : Vector (Flat_X'Range);
   begin
      for Modified in Boolean loop
         for I in X'Range loop Y (I) := 3.0 * X (I) - 1.0; end loop;
         Methods (Modified).all (X, Y, D, R);
         Assert (R.Ok and then (for all V of D => V = 3.0), "line slopes");
         Methods (Modified).all ([5 => 0.0, 6 => 2.0], [9 => -1.0, 10 => 5.0], Two, R);
         Assert (R.Ok and then Two = [3.0, 3.0], "two points and slice origins");
         Methods (Modified).all (X, Y, Bad, R);
         Assert (R = (False, (Length_Mismatch, To_Text ("d"), 8, 2)), "wrong output length");
      end loop;
      for I in X'Range loop Y (I) := 1.0 / (1.0 + X (I) * X (I)); end loop;
      A.Akima_Slopes (X, Y, Before, R);
      Assert (R.Ok, "locality before");
      Y (6) := Y (6) + 1.0;
      A.Akima_Slopes (X, Y, D, R);
      Assert (R.Ok and then D (0 .. 3) = Before (0 .. 3) and then D /= Before, "locality");
      A.Makima_Slopes (Flat_X, Flat_Y, Flat_D, R);
      Assert (R.Ok and then Flat_D (1 .. 3) = [0.0, 0.0, 0.0], "makima flat piece slopes");
   end Akima_Properties;
   procedure Bilinear_Properties is
      X : constant Vector := [0.0, Real (Long_Float'(0.1)), 0.35, 1.0, 1.5];
      Y : constant Vector := [0.0, 0.25, 0.5, 2.0, 2.25, 4.0];
      Z, Plane : Vector (0 .. 29);
      V : B.Evaluation;
      PX, PY, Want : Real;
      I, L : Natural;
   begin
      for I in X'Range loop
         for J in Y'Range loop
            Z (I * Y'Length + J) := Real (I * I) - 3.0 * Real (J * J) + Real (I * J);
            Plane (I * Y'Length + J) := 2.0 - X (I) + 3.0 * Y (J);
         end loop;
      end loop;
      for I in X'Range loop
         for J in Y'Range loop
            V := B.Bilinear (X, Y, Z, [X (I), Y (J)], Error_Outside);
            Assert (V.Ok and then V.Value (0) = Z (I * Y'Length + J), "node");
         end loop;
      end loop;
      for K in 0 .. 19 loop
         PX := X (4) * Real (K) / 19.0;
         PY := Y (5) * Real ((K * 7) mod 20) / 19.0;
         Want := 2.0 - PX + 3.0 * PY;
         V := B.Bilinear (X, Y, Plane, [PX, PY], Error_Outside);
         Assert (V.Ok and then abs (V.Value (0) - Want) <= 16.0 * C.Epsilon * abs Want
                 and then abs (V.Value (1) + 1.0) <= 48.0 * C.Epsilon
                 and then abs (V.Value (2) - 3.0) <= 48.0 * C.Epsilon, "plane gradient");
      end loop;
      for K in 0 .. 9 loop
         PX := X (4) * Real (K) / 9.0;
         I := Find_Interval (X, PX);
         L := I * Y'Length + 2;
         Want := Z (L) + (PX - X (I)) * ((Z (L + Y'Length) - Z (L)) / (X (I + 1) - X (I)));
         V := B.Bilinear (X, Y, Z, [PX, Y (2)], Error_Outside);
         Assert (V.Ok and then abs (V.Value (0) - Want) <= 4.0 * C.Epsilon * abs Want, "grid line");
      end loop;
   end Bilinear_Properties;
   procedure Error_Properties is
      Nan : constant Real := Make_NaN;
      Unit : constant Vector := [0.0, 1.0];
      Tiny : constant Vector := [0.0, C.Min_Positive];
      V : B.Evaluation;
      D : Vector (0 .. 1);
      R : Check_Result;
   begin
      for Rule in Extrapolate loop
         for P of Vector'[0.0, Nan, -1.0] loop
            V := B.Bilinear (Unit, Unit, [0.0, 0.0, 0.0, 0.0], [P, Nan], Rule);
            Assert (not V.Ok and then V.Err =
                    (Invalid_Input, To_Text ("p"), To_Text ("must be finite")), "NaN y");
         end loop;
         V := B.Bilinear (Unit, Unit, [0.0, 0.0, 0.0, 0.0], [Nan, 0.0], Rule);
         Assert (not V.Ok and then V.Err.Kind = Invalid_Input, "NaN x");
      end loop;
      V := B.Bilinear (Tiny, Unit, [0.0, 0.0, 8.0, 8.0], [0.0, 0.0]);
      Assert (not V.Ok and then V.Err = (Out_Of_Range, To_Text ("value")), "dx overflow");
      V := B.Bilinear (Unit, Tiny, [0.0, 8.0, 0.0, 8.0], [0.0, 0.0]);
      Assert (not V.Ok and then V.Err = (Out_Of_Range, To_Text ("value")), "dy overflow");
      V := B.Bilinear (Unit, Unit, [0.0, 0.0, 2.0, 2.0], [C.Max, 0.0], End_Piece);
      Assert (not V.Ok and then V.Err = (Out_Of_Range, To_Text ("value")), "value overflow");
      for Modified in Boolean loop
         Methods (Modified).all (Tiny, [-C.Max, C.Max], D, R);
         Assert (R = (False, (Out_Of_Range, To_Text ("d"))), "slope overflow");
      end loop;
   end Error_Properties;
   procedure Check_Interpolation is
begin
   Replay_File ((if Real'Machine_Mantissa = 24 then "slopes_f32.tsv" else "slopes.tsv"),
                34, (if Real'Machine_Mantissa = 24 then 14 else 12));
   Replay_File ((if Real'Machine_Mantissa = 24 then "grid2d_f32.tsv" else "grid2d.tsv"), 140, 17);
   Akima_Properties;
   Bilinear_Properties;
   Error_Properties;
   end Check_Interpolation;
end Grid_Tests;
