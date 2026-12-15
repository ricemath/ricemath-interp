--  Given PCHIP fixtures and Rust properties, replay both IEEE types with the row bounds.
with Ricemath_Interp.Pchip;

separate (Grid_Tests)
package body Pchip_Checks is
   package P is new Ricemath_Interp.Pchip (Real, G);
   type Triple is array (0 .. 2) of Real;
   Worst  : Long_Float := 0.0;
   Suffix : constant String :=
     (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");

   function Number (S : String) return Long_Float is
      Seen : Boolean;
   begin
      return Fixture.To_Float (S, Seen);
   end Number;

   function List (S : String) return Vector is
      Values : Vector (0 .. S'Length);
      Count  : Natural := 0;
      First  : Positive := S'First;
   begin
      for I in S'First .. S'Last + 1 loop
         if I > S'Last or else S (I) = ',' then
            Values (Count) := Ops.From_F64 (Number (S (First .. I - 1)));
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      return Values (0 .. Count - 1);
   end List;

   function Code (R : Check_Result) return String is
   begin
      if R.Ok then
         return "-";
      end if;
      declare
         E     : Error renames R.Err;
         Index : constant String :=
           (if E.Kind in Not_Finite | Not_Increasing
            then Natural'Image (E.NI_Index)
            else "");
      begin
         case E.Kind is
            when Too_Few_Points   =>
               return "TooFewPoints:" & Image (E.TF_Name);

            when Not_Finite       =>
               return
                 "NotFinite:"
                 & Image (E.NI_Name)
                 & ":"
                 & Index (2 .. Index'Last);

            when Not_Increasing   =>
               return
                 "NotIncreasing:"
                 & Image (E.NI_Name)
                 & ":"
                 & Index (2 .. Index'Last);

            when Length_Mismatch  =>
               return "LengthMismatch:" & Image (E.LM_Name);

            when Out_Of_Range     =>
               return "OutOfRange:" & Image (E.OR_Name);

            when Invalid_Input    =>
               return "InvalidInput:" & Image (E.II_Name);

            when Outside_Grid     =>
               return "OutsideGrid";

            when Buffer_Too_Short =>
               return "BufferTooShort:" & Image (E.BS_Name);
         end case;
      end;
   end Code;

   --  Test-local Hermite form from src/cubic.rs; no public cubic Ada API exists yet.
   function Eval (X, Y, D : Vector; T : Real) return Triple is
      I      : constant Natural := Find_Interval (X, T);
      H      : constant Real := X (I + 1) - X (I);
      U      : constant Real := T - X (I);
      Secant : constant Real := (Y (I + 1) - Y (I)) / H;
      C2     : constant Real := (3.0 * Secant - 2.0 * D (I) - D (I + 1)) / H;
      C3     : constant Real := (D (I) + D (I + 1) - 2.0 * Secant) / (H * H);
   begin
      return
        [Y (I) + U * (D (I) + U * (C2 + U * C3)),
         D (I) + U * (2.0 * C2 + 3.0 * C3 * U),
         2.0 * C2 + 6.0 * C3 * U];
   end Eval;

   function Area (X, Y, D : Vector; A, B : Real) return Real is
      Lo    : constant Real := Real'Min (A, B);
      Hi    : constant Real := Real'Max (A, B);
      IA    : constant Natural := Find_Interval (X, Lo);
      IB    : constant Natural := Find_Interval (X, Hi);
      Total : Real;
      function Part (I : Natural; U : Real) return Real is
         H      : constant Real := X (I + 1) - X (I);
         Secant : constant Real := (Y (I + 1) - Y (I)) / H;
         C2     : constant Real :=
           (3.0 * Secant - 2.0 * D (I) - D (I + 1)) / H;
         C3     : constant Real :=
           (D (I) + D (I + 1) - 2.0 * Secant) / (H * H);
      begin
         return
           U * (Y (I) + U * (D (I) / 2.0 + U * (C2 / 3.0 + U * C3 / 4.0)));
      end Part;
      function Full (I : Natural) return Real is
         H : constant Real := X (I + 1) - X (I);
      begin
         return
           H * (Y (I) + Y (I + 1)) / 2.0 + H * H * (D (I) - D (I + 1)) / 12.0;
      end Full;
   begin
      if IA = IB then
         Total := Part (IA, Hi - X (IA)) - Part (IA, Lo - X (IA));
      else
         Total := Full (IA) - Part (IA, Lo - X (IA));
         for I in IA + 1 .. IB - 1 loop
            Total := Total + Full (I);
         end loop;
         Total := Total + Part (IB, Hi - X (IB));
      end if;
      return (if B < A then -Total else Total);
   end Area;

   function Cell
     (Table : Fixture.Table; Row : Positive; Column : String) return String
   is (Fixture.Cell (Table, Row, Fixture.Column (Table, Column)));

   procedure Compare_Row
     (Table  : Fixture.Table;
      Row    : Positive;
      Name   : String;
      D      : Vector;
      Values : Triple)
   is
      function Get (Column : String) return String
      is (Cell (Table, Row, Column));
      procedure Compare (Got : Real; Want : Long_Float; Scale : String) is
      begin
         Assert
           (Near
              (Long_Float (Got),
               Want,
               Number (Get ("k")),
               Long_Float (C.Epsilon),
               Number (Get (Scale)),
               Worst),
            Name & Row'Image & " " & Get ("case") & " value");
      end Compare;
   begin
      if Name = "slopes" then
         declare
            Want  : constant String := Get ("slopes");
            First : Positive := Want'First;
            Last  : Natural;
         begin
            for I in D'Range loop
               Last := First;
               while Last <= Want'Last and then Want (Last) /= ',' loop
                  Last := Last + 1;
               end loop;
               Compare (D (I), Number (Want (First .. Last - 1)), "scale");
               First := Last + 1;
            end loop;
         end;
      elsif Name = "points" then
         Compare (Values (0), Number (Get ("value")), "s0");
         Compare (Values (1), Number (Get ("d1")), "s1");
         Compare (Values (2), Number (Get ("d2")), "s2");
      else
         Compare (Values (0), Number (Get ("integral")), "scale");
      end if;
   end Compare_Row;

   procedure Row_Test
     (Table  : Fixture.Table;
      Row    : Positive;
      Name   : String;
      Errors : in out Natural)
   is
      X      : constant Vector := List (Cell (Table, Row, "x"));
      Y      : constant Vector := List (Cell (Table, Row, "y"));
      D      : Vector (X'Range);
      R      : Check_Result;
      Values : Triple := [others => 0.0];
      function Num (Column : String) return Real
      is (Ops.From_F64 (Number (Cell (Table, Row, Column))));
      procedure Locate_Point (Column : String) is
         Loc : constant Locate_Result :=
           Locate
             (Column,
              X,
              Num (Column),
              (if Cell (Table, Row, "ext") = "error"
               then Error_Outside
               else End_Piece));
      begin
         if not Loc.Ok then
            R := (False, Loc.Err);
         end if;
      end Locate_Point;
   begin
      P.Pchip_Slopes (X, Y, D, R);
      if R.Ok and Name = "points" then
         Locate_Point ("t");
         if R.Ok then
            Values := Eval (X, Y, D, Num ("t"));
         end if;
      elsif R.Ok and Name = "integrals" then
         Locate_Point ("a");
         if R.Ok then
            Locate_Point ("b");
         end if;
         if R.Ok then
            Values (0) := Area (X, Y, D, Num ("a"), Num ("b"));
         end if;
      end if;
      if R.Ok
        and then Name /= "slopes"
        and then (for some Value of Values => not Ops.Is_Finite (Value))
      then
         R := (False, (Out_Of_Range, To_Text ("value")));
      end if;
      Assert
        (Code (R) = Cell (Table, Row, "error"),
         Name
         & Row'Image
         & " got "
         & Code (R)
         & " want "
         & Cell (Table, Row, "error"));
      if not R.Ok then
         Errors := Errors + 1;
      else
         Compare_Row (Table, Row, Name, D, Values);
      end if;
   end Row_Test;

   procedure Replay_File (Name : String; Expected, Expected_Errors : Natural)
   is
      Table        : constant Fixture.Table :=
        Fixture.Read ("../tests/fixtures/" & Name & Suffix);
      Rows, Errors : Natural := 0;
   begin
      for Row in 1 .. Fixture.Row_Count (Table) loop
         if Cell (Table, Row, "item") = "pchip" then
            Rows := Rows + 1;
            Row_Test (Table, Row, Name, Errors);
         end if;
      end loop;
      Assert
        (Rows = Expected and Errors = Expected_Errors, Name & " row counts");
   end Replay_File;

   procedure Fixture_Properties is
      Table : constant Fixture.Table :=
        Fixture.Read ("../tests/fixtures/slopes" & Suffix);
      function Cell (Row : Positive; Column : String) return String
      is (Fixture.Cell (Table, Row, Fixture.Column (Table, Column)));
      procedure Property (Row : Positive; Monotone : Boolean) is
         X                     : constant Vector := List (Cell (Row, "x"));
         Y                     : constant Vector := List (Cell (Row, "y"));
         D                     : Vector (X'Range);
         R                     : Check_Result;
         Previous              : Real := Y (0);
         Value, T, Left, Right : Real;
      begin
         P.Pchip_Slopes (X, Y, D, R);
         Assert (R.Ok, "property slopes");
         if Monotone then
            for I in 0 .. X'Last - 1 loop
               for J in 1 .. 64 loop
                  T := X (I) + (X (I + 1) - X (I)) * Real (J) / 64.0;
                  Value := Eval (X, Y, D, T) (0);
                  Assert (Value >= Previous, "monotone");
                  Previous := Value;
               end loop;
            end loop;
         else
            for J in 0 .. 15 loop
               Assert
                 (Eval (X, Y, D, 1.0 + 2.0 * Real (J) / 15.0) (0) = 1.0,
                  "flat");
            end loop;
            for I in 1 .. X'Last - 1 loop
               Left := (Y (I) - Y (I - 1)) / (X (I) - X (I - 1));
               Right := (Y (I + 1) - Y (I)) / (X (I + 1) - X (I));
               if Left = 0.0 or Right = 0.0 or (Left > 0.0) /= (Right > 0.0)
               then
                  Assert (D (I) = 0.0, "sign change");
               end if;
            end loop;
         end if;
      end Property;
   begin
      for Row in 1 .. Fixture.Row_Count (Table) loop
         if Cell (Row, "item") = "pchip" then
            if Cell (Row, "case") = "06-monotone-steep" then
               Property (Row, True);
            elsif Cell (Row, "case") = "05-flat-and-sign-changes" then
               Property (Row, False);
            end if;
         end if;
      end loop;
   end Fixture_Properties;
   --  Given two knots, the Hermite form is the line even outside the grid.
   procedure Two_Points_And_Length is
      X : constant Vector (4 .. 5) := [0.0, 2.0];
      Y : constant Vector (8 .. 9) := [1.0, 5.0];
      D : Vector (2 .. 3);
      R : Check_Result;
      Z : Real;
   begin
      P.Pchip_Slopes (X, Y, D, R);
      Assert
        (R.Ok and then D = [2.0, 2.0],
         "two-point slopes with distinct bounds");
      for J in 0 .. 32 loop
         Z := Real (J) / 8.0 - 1.0;
         Assert
           (Eval ([0.0, 2.0], [1.0, 5.0], [D (2), D (3)], Z)
            = [1.0 + Z * 2.0, 2.0, 0.0],
            "two-point line");
      end loop;
      for Length in 0 .. 3 loop
         if Length /= 2 then
            declare
               Short : Vector (1 .. Length) := [others => 0.0];
            begin
               P.Pchip_Slopes (X, Y, Short, R);
               Assert
                 (not R.Ok
                  and then R.Err = (Length_Mismatch, To_Text ("d"), 2, Length),
                  "output length");
            end;
         end if;
      end loop;
   end Two_Points_And_Length;

   --  Given multiple bad inputs, the first Rust check wins and leaves output alone.
   procedure Error_Order is
      Unit  : constant Vector := [0.0, 1.0];
      Empty : constant Vector (1 .. 0) := [others => 0.0];
      Nan   : constant Real := Ops.From_F64 (Number ("NaN"));
      Tiny  : constant Real := C.Min_Positive * C.Epsilon;
      D     : Vector := [9.0, 9.0];
      R     : Check_Result;
      procedure Want (X, Y : Vector; Expected : Error) is
      begin
         P.Pchip_Slopes (X, Y, D, R);
         Assert
           (not R.Ok and then R.Err = Expected,
            "error precedence: " & Code (R));
         Assert (D = [9.0, 9.0], "output changed on invalid input");
      end Want;
   begin
      Want (Empty, Empty, (Too_Few_Points, To_Text ("x"), 0, 2));
      Want ([0.0, Nan], Empty, (Not_Finite, To_Text ("x"), 1));
      Want ([1.0, 1.0], Empty, (Not_Increasing, To_Text ("x"), 1));
      Want (Unit, Empty, (Length_Mismatch, To_Text ("y"), 2, 0));
      Want (Unit, [Nan, 0.0], (Not_Finite, To_Text ("y"), 0));
      declare
         Short : Vector (1 .. 0);
      begin
         P.Pchip_Slopes (Unit, [Nan, 0.0], Short, R);
         Assert
           (not R.Ok and then R.Err = (Not_Finite, To_Text ("y"), 0),
            "finite values before output length");
      end;
      P.Pchip_Slopes ([0.0, Tiny], Unit, D, R);
      Assert
        (not R.Ok and then R.Err = (Out_Of_Range, To_Text ("d")),
         "slope overflow");
      D := [Nan, Nan];
      P.Pchip_Slopes (Unit, Unit, D, R);
      Assert (R.Ok and then D = [1.0, 1.0], "overwrite nonfinite output");
   end Error_Order;

   --  Given reversed end secants, both limiter branches act at either end.
   procedure End_Limits is
      D : Vector (0 .. 2);
      R : Check_Result;
   begin
      P.Pchip_Slopes ([0.0, 1.0, 2.0], [0.0, 1.0, 10.0], D, R);
      Assert (R.Ok and then D (0) = 0.0, "left sign limit");
      P.Pchip_Slopes ([0.0, 1.0, 2.0], [10.0, 1.0, 0.0], D, R);
      Assert (R.Ok and then D (2) = 0.0, "right sign limit");
      P.Pchip_Slopes ([0.0, 1.0, 2.0], [0.0, 1.0, -10.0], D, R);
      Assert
        (R.Ok and then D (0) = 3.0 and then D (1) = 0.0,
         "left magnitude limit");
      P.Pchip_Slopes ([0.0, 1.0, 2.0], [-10.0, 1.0, 0.0], D, R);
      Assert
        (R.Ok and then D (2) = -3.0 and then D (1) = 0.0,
         "right magnitude limit");
   end End_Limits;
   procedure Run is
   begin
      Two_Points_And_Length;
      Error_Order;
      End_Limits;
      Replay_File
        ("slopes", 17, (if Real'Machine_Mantissa = 24 then 7 else 6));
      Replay_File
        ("points", 204, (if Real'Machine_Mantissa = 24 then 36 else 23));
      Replay_File
        ("integrals", (if Real'Machine_Mantissa = 24 then 56 else 66), 11);
      Fixture_Properties;
   end Run;
end Pchip_Checks;
