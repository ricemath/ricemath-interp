with Ricemath_Interp.Float_Ops;

package body Ricemath_Interp.Cubic
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package Ops is new Ricemath_Interp.Float_Ops (Real);
   package C is new Constants (Real);
   function Check (X, Y, D : Vector) return Check_Result is
      R : Check_Result := Check_Grid ("x", X, 2);
   begin
      if R.Ok then
         R := Check_Values ("y", Y, X'Length);
      end if;
      if R.Ok then
         R := Check_Values ("d", D, X'Length);
      end if;
      return R;
   end Check;
   function Normalized (X0, X1, Y0, Y1, D0, D1, T : Real) return Triple is
      H                                             : constant Real := X1 - X0;
      Width, S, Factor, Base, Secant, Curvature, V2 : Real;
      Difference                                    : constant Real := Y1 - Y0;
      R                                             : Real;
   begin
      if Ops.Is_Finite (H) then
         Width := H;
         S := (T - X0) / H;
         Factor := 1.0;
      else
         Width := X1 * 0.5 - X0 * 0.5;
         S := (T * 0.5 - X0 * 0.5) / Width;
         Factor := 2.0;
      end if;
      R := 1.0 - S;
      if Ops.Is_Finite (Difference) then
         Base := Y0 + S * S * (3.0 - 2.0 * S) * Difference;
         Secant := Difference / Width / Factor;
      else
         Base := (1.0 + 2.0 * S) * R * R * Y0 + S * S * (3.0 - 2.0 * S) * Y1;
         Secant := Y1 / Width / Factor - Y0 / Width / Factor;
      end if;
      Curvature :=
        6.0
        * (1.0 - 2.0 * S)
        * Secant
        + (6.0 * S - 4.0) * D0
        + (6.0 * S - 2.0) * D1;
      if Ops.Is_Finite (Curvature) then
         V2 := Curvature / Width / Factor;
      else
         V2 :=
           6.0
           * (1.0 - 2.0 * S)
           * (Secant / Width / Factor)
           + (6.0 * S - 4.0) * (D0 / Width / Factor)
           + (6.0 * S - 2.0) * (D1 / Width / Factor);
      end if;
      return
        [Base + ((S * R * R * Width) * D0 - (S * S * R * Width) * D1) * Factor,
         6.0
         * S
         * R
         * Secant
         + R * (1.0 - 3.0 * S) * D0
         + S * (3.0 * S - 2.0) * D1,
         V2];
   end Normalized;
   function Hermite_Local (X0, X1, Y0, Y1, D0, D1, T : Real) return Triple is
      H      : constant Real := X1 - X0;
      U      : constant Real := T - X0;
      Secant : constant Real := (Y1 - Y0) / H;
      N2     : constant Real := 3.0 * Secant - 2.0 * D0 - D1;
      N3     : constant Real := D0 + D1 - 2.0 * Secant;
      C2     : constant Real := N2 / H;
      C3     : constant Real := N3 / (H * H);
      Square : constant Real := H * H;
   begin
      if not Ops.Is_Finite (Square)
        or else Square < C.Min_Positive
        or else (Y1 /= Y0 and then abs Secant < C.Min_Positive)
        or else not Ops.Is_Finite (C2)
        or else not Ops.Is_Finite (C3)
        or else (N2 /= 0.0 and then abs C2 < C.Min_Positive)
        or else (N3 /= 0.0 and then abs C3 < C.Min_Positive)
      then
         return Normalized (X0, X1, Y0, Y1, D0, D1, T);
      end if;
      return
        [Y0 + U * (D0 + U * (C2 + U * C3)),
         D0 + U * (2.0 * C2 + 3.0 * C3 * U),
         2.0 * C2 + 6.0 * C3 * U];
   end Hermite_Local;
   procedure Eval
     (X, Y, D : Vector;
      T       : Real;
      Rule    : Extrapolate;
      Values  : out Triple;
      Result  : out Check_Result)
   is
      Loc     : Locate_Result;
      I, J, K : Natural;
   begin
      Values := [others => 0.0];
      Result := Check (X, Y, D);
      if not Result.Ok then
         return;
      end if;
      Loc := Locate ("t", X, T, Rule);
      if not Loc.Ok then
         Result := (False, Loc.Err);
         return;
      end if;
      I := X'First + Loc.Index;
      J := Y'First + Loc.Index;
      K := D'First + Loc.Index;
      Values :=
        Hermite_Local
          (X (I), X (I + 1), Y (J), Y (J + 1), D (K), D (K + 1), T);
      if (for some V of Values => not Ops.Is_Finite (V)) then
         Result := (False, (Out_Of_Range, To_Text ("value")));
      end if;
   end Eval;
   function Part (X, Y, D : Vector; I : Natural; U : Real) return Real is
      H      : constant Real := X (X'First + I + 1) - X (X'First + I);
      Y0     : constant Real := Y (Y'First + I);
      D0     : constant Real := D (D'First + I);
      D1     : constant Real := D (D'First + I + 1);
      Secant : constant Real := (Y (Y'First + I + 1) - Y0) / H;
      C2     : constant Real := (3.0 * Secant - 2.0 * D0 - D1) / H;
      C3     : constant Real := (D0 + D1 - 2.0 * Secant) / (H * H);
   begin
      return U * (Y0 + U * (D0 / 2.0 + U * (C2 / 3.0 + U * C3 / 4.0)));
   end Part;
   function Full (X, Y, D : Vector; I : Natural) return Real is
      H : constant Real := X (X'First + I + 1) - X (X'First + I);
   begin
      return
        H
        * (Y (Y'First + I) + Y (Y'First + I + 1))
        / 2.0
        + H * H * (D (D'First + I) - D (D'First + I + 1)) / 12.0;
   end Full;
   function Integral_Up (X, Y, D : Vector; A, B : Real) return Real is
      IA    : constant Natural := Find_Interval (X, A);
      IB    : constant Natural := Find_Interval (X, B);
      Total : Real;
   begin
      if IA = IB then
         return
           Part (X, Y, D, IA, B - X (X'First + IA))
           - Part (X, Y, D, IA, A - X (X'First + IA));
      end if;
      Total := Full (X, Y, D, IA) - Part (X, Y, D, IA, A - X (X'First + IA));
      for I in IA + 1 .. IB - 1 loop
         Total := Total + Full (X, Y, D, I);
      end loop;
      return Total + Part (X, Y, D, IB, B - X (X'First + IB));
   end Integral_Up;
   procedure Integral
     (X, Y, D : Vector;
      A, B    : Real;
      Rule    : Extrapolate;
      Value   : out Real;
      Result  : out Check_Result)
   is
      Loc : Locate_Result;
   begin
      Value := 0.0;
      Result := Check (X, Y, D);
      if not Result.Ok then
         return;
      end if;
      Loc := Locate ("a", X, A, Rule);
      if Loc.Ok then
         Loc := Locate ("b", X, B, Rule);
      end if;
      if not Loc.Ok then
         Result := (False, Loc.Err);
         return;
      end if;
      Value :=
        (if B < A
         then -Integral_Up (X, Y, D, A => B, B => A)
         else Integral_Up (X, Y, D, A, B));
      if not Ops.Is_Finite (Value) then
         Result := (False, (Out_Of_Range, To_Text ("value")));
      end if;
   end Integral;
end Ricemath_Interp.Cubic;
