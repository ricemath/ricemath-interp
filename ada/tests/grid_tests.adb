with AUnit.Assertions; use AUnit.Assertions;
with Fixture;
with Ricemath_Interp;  use Ricemath_Interp;
with Ricemath_Interp.Float_Ops;
with Ricemath_Interp.Grid;

package body Grid_Tests is

   package G is new Ricemath_Interp.Grid (Real);
   package Ops is new Ricemath_Interp.Float_Ops (Real);
   use G;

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

end Grid_Tests;
