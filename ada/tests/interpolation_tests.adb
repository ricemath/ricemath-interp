--  Fixture replay and property tests in the caller's number type.
with Ada.Directories;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture;
with Replay;
with Ricemath_Interp; use Ricemath_Interp;
with Ricemath_Interp.Float_Ops;
with Ricemath_Interp.Grid;
with Ricemath_Interp.Akima;
with Ricemath_Interp.Bilinear;

package body Interpolation_Tests
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package G is new Ricemath_Interp.Grid (Real);
   package A is new Ricemath_Interp.Akima (Real, G);
   package B is new Ricemath_Interp.Bilinear (Real, G);
   package Ops is new Ricemath_Interp.Float_Ops (Real);
   package C is new Constants (Real);
   use G;
   Worst : Long_Float := 0.0;
   Dir : constant String :=
     (if Ada.Directories.Exists ("../tests/fixtures/MANIFEST")
      then "../tests/fixtures/" else "../../tests/fixtures/");

   function Number (S : String) return Long_Float is
      Seen : Boolean;
   begin
      return Fixture.To_Float (S, Seen);
   end Number;

   function Reference (S : String; Index : Natural) return Long_Float is
      First : Positive := S'First;
      N : Natural := 0;
   begin
      for I in S'Range loop
         if S (I) = ',' then
            if N = Index then return Number (S (First .. I - 1)); end if;
            N := N + 1;
            First := I + 1;
         end if;
      end loop;
      Assert (N = Index, "oracle index");
      return Number (S (First .. S'Last));
   end Reference;

   function List (S : String) return Vector is
      V : Vector (0 .. S'Length);
      N : Natural := 0;
      First : Positive := S'First;
   begin
      for I in S'Range loop
         if S (I) = ',' then
            V (N) := Ops.From_F64 (Number (S (First .. I - 1)));
            N := N + 1;
            First := I + 1;
         end if;
      end loop;
      V (N) := Ops.From_F64 (Number (S (First .. S'Last)));
      return V (0 .. N);
   end List;

   function Img (N : Natural) return String is
      S : constant String := Natural'Image (N);
   begin
      return S (2 .. S'Last);
   end Img;

   function Code (R : Check_Result) return String is
   begin
      if R.Ok then
         return "-";
      end if;
      case R.Err.Kind is
         when Too_Few_Points => return "TooFewPoints:" & Image (R.Err.TF_Name);
         when Not_Increasing =>
            return "NotIncreasing:" & Image (R.Err.NI_Name) & ":" & Img (R.Err.NI_Index);
         when Not_Finite =>
            return "NotFinite:" & Image (R.Err.NI_Name) & ":" & Img (R.Err.NI_Index);
         when Length_Mismatch => return "LengthMismatch:" & Image (R.Err.LM_Name);
         when Buffer_Too_Short => return "BufferTooShort:" & Image (R.Err.BS_Name);
         when Invalid_Input => return "InvalidInput:" & Image (R.Err.II_Name);
         when Outside_Grid => return "OutsideGrid";
         when Out_Of_Range => return "OutOfRange:" & Image (R.Err.OR_Name);
      end case;
   end Code;

   procedure Slopes (X, Y : Vector; Modified : Boolean;
                     D : in out Vector; R : out Check_Result) is
   begin
      if Modified then
         A.Makima_Slopes (X, Y, D, R);
      else
         A.Akima_Slopes (X, Y, D, R);
      end if;
   end Slopes;

   --  Test-only Hermite local form, including the Rust normalized fallback.
   function Local (X, Y, D : Vector; I : Natural; T : Real) return B.Triple is
      H : constant Real := X (I + 1) - X (I);
      U : constant Real := T - X (I);
      Secant : Real := (Y (I + 1) - Y (I)) / H;
      N2 : constant Real := 3.0 * Secant - 2.0 * D (I) - D (I + 1);
      N3 : constant Real := D (I) + D (I + 1) - 2.0 * Secant;
      C2 : constant Real := N2 / H;
      C3 : constant Real := N3 / (H * H);
      Width, S, R, Factor, Base, Curvature, V2 : Real;
      Diff : constant Real := Y (I + 1) - Y (I);
   begin
      if Ops.Is_Finite (H * H) and then H * H >= C.Min_Positive
        and then (Diff = 0.0 or else abs Secant >= C.Min_Positive)
        and then Ops.Is_Finite (C2) and then Ops.Is_Finite (C3)
        and then (N2 = 0.0 or else abs C2 >= C.Min_Positive)
        and then (N3 = 0.0 or else abs C3 >= C.Min_Positive)
      then
         return [Y (I) + U * (D (I) + U * (C2 + U * C3)),
                 D (I) + U * (2.0 * C2 + 3.0 * C3 * U),
                 2.0 * C2 + 6.0 * C3 * U];
      end if;
      Width := H;
      Factor := 1.0;
      S := U / H;
      if not Ops.Is_Finite (H) then
         Width := X (I + 1) * 0.5 - X (I) * 0.5;
         S := (T * 0.5 - X (I) * 0.5) / Width;
         Factor := 2.0;
      end if;
      R := 1.0 - S;
      if Ops.Is_Finite (Diff) then
         Base := Y (I) + S * S * (3.0 - 2.0 * S) * Diff;
         Secant := Diff / Width / Factor;
      else
         Base := (1.0 + 2.0 * S) * R * R * Y (I)
           + S * S * (3.0 - 2.0 * S) * Y (I + 1);
         Secant := Y (I + 1) / Width / Factor - Y (I) / Width / Factor;
      end if;
      Curvature := 6.0 * (1.0 - 2.0 * S) * Secant
        + (6.0 * S - 4.0) * D (I) + (6.0 * S - 2.0) * D (I + 1);
      V2 := Curvature / Width / Factor;
      if not Ops.Is_Finite (Curvature) then
         V2 := 6.0 * (1.0 - 2.0 * S) * (Secant / Width / Factor)
           + (6.0 * S - 4.0) * (D (I) / Width / Factor)
           + (6.0 * S - 2.0) * (D (I + 1) / Width / Factor);
      end if;
      return [Base + ((S * R * R * Width) * D (I)
                       - (S * S * R * Width) * D (I + 1)) * Factor,
              6.0 * S * R * Secant + R * (1.0 - 3.0 * S) * D (I)
                + S * (3.0 * S - 2.0) * D (I + 1), V2];
   end Local;

   function Integral (X, Y, D : Vector; Left, Right : Real) return Real is
      Lo : constant Real := Real'Min (Left, Right);
      Hi : constant Real := Real'Max (Left, Right);
      IA : constant Natural := Find_Interval (X, Lo);
      IB : constant Natural := Find_Interval (X, Hi);
      Total : Real;
      function Part (I : Natural; U : Real) return Real is
         H : constant Real := X (I + 1) - X (I);
         Secant : constant Real := (Y (I + 1) - Y (I)) / H;
         C2 : constant Real := (3.0 * Secant - 2.0 * D (I) - D (I + 1)) / H;
         C3 : constant Real := (D (I) + D (I + 1) - 2.0 * Secant) / (H * H);
      begin
         return U * (Y (I) + U * (D (I) / 2.0 + U * (C2 / 3.0 + U * C3 / 4.0)));
      end Part;
      function Full (I : Natural) return Real is
         H : constant Real := X (I + 1) - X (I);
      begin
         return H * (Y (I) + Y (I + 1)) / 2.0
           + H * H * (D (I) - D (I + 1)) / 12.0;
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
      return (if Right < Left then -Total else Total);
   end Integral;

   procedure Row_Test
     (T : Fixture.Table; Row : Positive; Name : String; Errors : in out Natural) is
      function Cell (Row : Positive; Col : String) return String is
        (Fixture.Cell (T, Row, Fixture.Column (T, Col)));
         X : constant Vector := List (Cell (Row, "x"));
         Y : constant Vector := List (Cell (Row, "y"));
         D : Vector (X'Range);
         R : Check_Result;
         Value : B.Triple := [others => 0.0];
         Rule : Extrapolate := End_Piece;
         Loc : Locate_Result;
         function Num (Col : String) return Real is
           (Ops.From_F64 (Number (Cell (Row, Col))));
         procedure Compare (Got : Real; Col, Scale : String) is
         begin
            Assert (Replay.Near (Long_Float (Got), Number (Cell (Row, Col)),
                    Number (Cell (Row, "k")), Long_Float (C.Epsilon),
                    Number (Cell (Row, Scale)), Worst), Name & Img (Row) & ":" & Col);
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
            Slopes (X, Y, Cell (Row, "item") = "makima", D, R);
            if R.Ok and then Name (Name'First) /= 's' then
               Rule := (if Cell (Row, "ext") = "error" then Error_Outside else End_Piece);
               Loc := Locate ((if Name (Name'First) = 'p' then "t" else "a"), X,
                              Num ((if Name (Name'First) = 'p' then "t" else "a")), Rule);
               if Loc.Ok and then Name (Name'First) = 'i' then
                  Loc := Locate ("b", X, Num ("b"), Rule);
               end if;
               if not Loc.Ok then R := (False, Loc.Err);
               elsif Name (Name'First) = 'p' then
                  Value := Local (X, Y, D, Loc.Index, Num ("t"));
               else Value (0) := Integral (X, Y, D, Num ("a"), Num ("b"));
               end if;
               for V of Value loop
                  if R.Ok and then not Ops.Is_Finite (V) then
                     R := (False, (Out_Of_Range, To_Text ("value")));
                  end if;
               end loop;
            end if;
         end if;
         Assert (Code (R) = Cell (Row, "error"), Name & Img (Row)
                 & ": " & Code (R) & " expected " & Cell (Row, "error"));
         if not R.Ok then Errors := Errors + 1; return; end if;
         case Name (Name'First) is
            when 's' =>
               declare
                  Want : constant String := Cell (Row, "slopes");
               begin
                  for I in D'Range loop
                     Assert (Replay.Near (Long_Float (D (I)), Reference (Want, I),
                             Number (Cell (Row, "k")), Long_Float (C.Epsilon),
                             Number (Cell (Row, "scale")), Worst), Name & Img (Row));
                  end loop;
               end;
            when 'i' => Compare (Value (0), "integral", "scale");
            when 'p' => Compare (Value (0), "value", "s0");
                        Compare (Value (1), "d1", "s1"); Compare (Value (2), "d2", "s2");
            when others => Compare (Value (0), "value", "s0");
                           Compare (Value (1), "dx", "sx"); Compare (Value (2), "dy", "sy");
         end case;
      end Row_Test;

   procedure Replay_File (Name : String; Expected, Error_Count : Natural) is
      T : constant Fixture.Table := Fixture.Read (Dir & Name);
      Rows, Errors : Natural := 0;
      function Cell (Row : Positive; Col : String) return String is
        (Fixture.Cell (T, Row, Fixture.Column (T, Col)));

   begin
      for Row in 1 .. Fixture.Row_Count (T) loop
         if Cell (Row, "item") = "akima" or else Cell (Row, "item") = "makima"
           or else Cell (Row, "item") = "bilinear"
         then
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
      Bad : Vector (5 .. 6) := [others => 99.0];
      Two : Vector (5 .. 6);
      Flat_X : Vector (0 .. 8);
      Flat_Y : constant Vector := [0.0, 1.0, 1.0, 1.0, 0.0, -1.0, -1.0, 2.0, 2.0];
      Flat_D : Vector (Flat_X'Range);
   begin
      for Modified in Boolean loop
         for I in X'Range loop Y (I) := 3.0 * X (I) - 1.0; end loop;
         Slopes (X, Y, Modified, D, R);
         Assert (R.Ok and then (for all V of D => V = 3.0), "line slopes");
         for I in 0 .. X'Last - 1 loop
            declare
               T : constant Real := (X (I) + X (I + 1)) / 2.0;
            begin
               Assert (abs (Local (X, Y, D, I, T) (0) - (3.0 * T - 1.0))
                       <= 4.0 * C.Epsilon * abs (3.0 * T - 1.0), "line midpoint");
            end;
         end loop;
         Slopes ([5 => 0.0, 6 => 2.0], [9 => -1.0, 10 => 5.0], Modified, Two, R);
         Assert (R.Ok and then Two = [3.0, 3.0], "two points and slice origins");
         for T of Vector'[-1.0, 0.5, 2.0, 3.0] loop
            Assert (Local ([0.0, 2.0], [-1.0, 5.0], [Two (5), Two (6)], 0, T) (0)
                    = -1.0 + 3.0 * T, "two point extrapolation");
         end loop;
         Slopes (X, Y, Modified, Bad, R);
         Assert (R = (False, (Length_Mismatch, To_Text ("d"), 8, 2))
                 and then Bad = [99.0, 99.0], "wrong output length");
      end loop;
      for I in X'Range loop Y (I) := 1.0 / (1.0 + X (I) * X (I)); end loop;
      A.Akima_Slopes (X, Y, Before, R);
      Assert (R.Ok, "locality before");
      Y (6) := Y (6) + 1.0;
      A.Akima_Slopes (X, Y, D, R);
      Assert (R.Ok and then D (0 .. 3) = Before (0 .. 3) and then D /= Before, "locality");
      for I in Flat_X'Range loop Flat_X (I) := Real (I); end loop;
      A.Makima_Slopes (Flat_X, Flat_Y, Flat_D, R);
      Assert (R.Ok, "flat slopes");
      for K in 0 .. 15 loop
         declare
            T : constant Real := (if K = 15 then 3.0 else 1.0 + 2.0 * Real (K) / 15.0);
         begin
            Assert (Local (Flat_X, Flat_Y, Flat_D, Find_Interval (Flat_X, T), T) (0)
                    = 1.0, "makima flat piece");
         end;
      end loop;
   end Akima_Properties;

   procedure Bilinear_Properties is
      X : constant Vector := [0.0, Real (Long_Float'(0.1)), 0.35, 1.0, 1.5];
      Y : constant Vector := [0.0, 0.25, 0.5, 2.0, 2.25, 4.0];
      Z, Plane : Vector (0 .. 29);
      V : B.Evaluation;
      PX, PY, Want : Real;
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
         declare
            I : constant Natural := Find_Interval (X, PX);
            L : constant Natural := I * Y'Length + 2;
         begin
            Want := Z (L) + (PX - X (I)) * ((Z (L + Y'Length) - Z (L))
                                           / (X (I + 1) - X (I)));
            V := B.Bilinear (X, Y, Z, [PX, Y (2)], Error_Outside);
            Assert (V.Ok and then abs (V.Value (0) - Want)
                    <= 4.0 * C.Epsilon * abs Want, "grid line");
         end;
      end loop;
   end Bilinear_Properties;

   procedure Error_Properties is
      Zero : constant Real := Ops.From_U32 (0);
      Nan : constant Real := Zero / Zero;
      Tiny : constant Vector := [0.0, C.Min_Positive];
      Unit : constant Vector := [0.0, 1.0];
      V : B.Evaluation;
      D : Vector (0 .. 1) := [others => 99.0];
      R : Check_Result;
   begin
      for Rule in Extrapolate loop
         for P of Vector'[0.0, -1.0, Nan] loop
            V := B.Bilinear (Unit, Unit, [0.0, 0.0, 0.0, 0.0], [P, Nan], Rule);
            Assert (not V.Ok and then V.Err =
                    (Invalid_Input, To_Text ("p"), To_Text ("must be finite")), "NaN y");
         end loop;
         V := B.Bilinear (Unit, Unit, [0.0, 0.0, 0.0, 0.0], [Nan, 0.0], Rule);
         Assert (not V.Ok and then V.Err.Kind = Invalid_Input, "NaN x");
      end loop;
      for I in 0 .. 2 loop
         case I is
            when 0 => V := B.Bilinear (Tiny, Unit, [0.0, 0.0, 8.0, 8.0],
                                       [0.0, 0.0], Error_Outside);
            when 1 => V := B.Bilinear (Unit, Tiny, [0.0, 8.0, 0.0, 8.0],
                                       [0.0, 0.0], Error_Outside);
            when others => V := B.Bilinear (Unit, Unit, [0.0, 0.0, 2.0, 2.0],
                                            [C.Max, 0.0], End_Piece);
         end case;
         Assert (not V.Ok and then V.Err = (Out_Of_Range, To_Text ("value")), "range");
      end loop;
      V := B.Bilinear ([0.0], [Nan], [Nan], [Nan, Nan]);
      Assert (not V.Ok and then V.Err =
              (Too_Few_Points, To_Text ("x"), 1, 2), "bilinear x first");
      V := B.Bilinear (Unit, [0.0], [Nan], [Nan, Nan]);
      Assert (not V.Ok and then V.Err =
              (Too_Few_Points, To_Text ("y"), 1, 2), "bilinear y next");
      V := B.Bilinear (Unit, Unit, [Nan], [Nan, Nan]);
      Assert (not V.Ok and then V.Err =
              (Length_Mismatch, To_Text ("z"), 4, 1), "bilinear z length");
      V := B.Bilinear (Unit, Unit, [0.0, Nan, 0.0, 0.0], [Nan, Nan]);
      Assert (not V.Ok and then V.Err =
              (Not_Finite, To_Text ("z"), 1), "bilinear z before p");
      V := B.Bilinear ([5 => 0.0, 6 => 1.0], [9 => 0.0, 10 => 2.0],
                       [11 => 2.0, 12 => 8.0, 13 => 1.0, 14 => 7.0], [0.5, 1.0]);
      Assert (V.Ok and then V.Value (0) = 4.5 and then V.Value (1) = -1.0
              and then V.Value (2) = 3.0, "bilinear slice origins");
      for Modified in Boolean loop
         Slopes ([0.0], [Nan], Modified, D, R);
         Assert (R = (False, (Too_Few_Points, To_Text ("x"), 1, 2)), "x first");
         Slopes (Unit, [Nan], Modified, D, R);
         Assert (R = (False, (Length_Mismatch, To_Text ("y"), 2, 1)), "y length first");
         Slopes (Tiny, [-C.Max, C.Max], Modified, D, R);
         Assert (R = (False, (Out_Of_Range, To_Text ("d"))), "slope overflow");
      end loop;
   end Error_Properties;
   procedure Run is
begin
   if Real'Machine_Mantissa = 24 then
      Replay_File ("slopes_f32.tsv", 34, 14);
      Replay_File ("points_f32.tsv", 408, 72);
      Replay_File ("integrals_f32.tsv", 112, 22);
      Replay_File ("grid2d_f32.tsv", 140, 17);
   else
      Replay_File ("slopes.tsv", 34, 12);
      Replay_File ("points.tsv", 408, 46);
      Replay_File ("integrals.tsv", 132, 22);
      Replay_File ("grid2d.tsv", 140, 17);
   end if;
   Akima_Properties;
   Bilinear_Properties;
   Error_Properties;
   end Run;
end Interpolation_Tests;
