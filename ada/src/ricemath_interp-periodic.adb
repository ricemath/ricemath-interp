with Ricemath_Interp.Float_Ops;

package body Ricemath_Interp.Periodic
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package Ops is new Ricemath_Interp.Float_Ops (Real);

   type Row_Values is record
      A, B, C, R : Real;
   end record;

   --  The four coefficients of row I; the left piece wraps at the first knot.
   function Row (X, Y : Vector; I : Natural) return Row_Values is
      F    : constant Natural := X'First;
      G    : constant Natural := Y'First;
      Left : constant Natural := (if I = 0 then X'Length - 2 else I - 1);
      H    : constant Real := X (F + I + 1) - X (F + I);
      HL   : constant Real := X (F + Left + 1) - X (F + Left);
      S    : constant Real := (Y (G + I + 1) - Y (G + I)) / H;
      SL   : constant Real := (Y (G + Left + 1) - Y (G + Left)) / HL;
   begin
      return (H, 2.0 * (HL + H), HL, 3.0 * (H * SL + HL * S));
   end Row;

   procedure Check_Inputs
     (X, Y, Work, D : Vector; Result : out Check_Result)
   is
      N : constant Natural := X'Length;
   begin
      Result := Check_Grid ("x", X, 3);
      if not Result.Ok then
         return;
      end if;
      Result := Check_Values ("y", Y, N);
      if not Result.Ok then
         return;
      end if;
      if Y (Y'First) /= Y (Y'Last) then
         Result :=
           (False,
            (Invalid_Input, To_Text ("y"),
             To_Text ("endpoint values must be equal")));
      elsif D'Length /= N then
         Result := (False, (Length_Mismatch, To_Text ("d"), N, D'Length));
      elsif Work'Length < 2 * N then
         Result :=
           (False, (Buffer_Too_Short, To_Text ("work"), 2 * N, Work'Length));
      end if;
   end Check_Inputs;

   procedure Periodic_Spline_Slopes
     (X, Y : Vector; Work, D : in out Vector; Result : out Check_Result)
   is
      N          : constant Natural := X'Length;
      M          : constant Natural := N - 1;
      DF         : constant Natural := D'First;
      WF         : constant Natural := Work'First;
      R0, RL, RI : Row_Values;
      Gamma, Den, B, Super, U, Fact, P, Q, Det : Real;
      --  Work holds the super-diagonal CP in its first n elements, Z in the next n.
      function CP (I : Natural) return Real
      is (Work (WF + I));
      function Z (I : Natural) return Real
      is (Work (WF + N + I));
   begin
      Check_Inputs (X, Y, Work, D, Result);
      if not Result.Ok then
         return;
      end if;
      R0 := Row (X, Y, 0);
      RL := Row (X, Y, M - 1);
      if M = 2 then
         P := R0.C + R0.A;
         Q := RL.A + RL.C;
         Det := R0.B * RL.B - P * Q;
         D (DF) := (R0.R * RL.B - P * RL.R) / Det;
         D (DF + 1) := (R0.B * RL.R - Q * R0.R) / Det;
      else
         Gamma := -R0.B;
         Den := R0.B - Gamma;
         Work (WF) := R0.C / Den;
         D (DF) := R0.R / Den;
         Work (WF + N) := Gamma / Den;
         for I in 1 .. M - 1 loop
            RI := Row (X, Y, I);
            B := RI.B;
            Super := RI.C;
            U := 0.0;
            if I = M - 1 then
               B := B - R0.A * RL.C / Gamma;
               Super := 0.0;
               U := RL.C;
            end if;
            Den := B - RI.A * CP (I - 1);
            Work (WF + I) := Super / Den;
            D (DF + I) := (RI.R - RI.A * D (DF + I - 1)) / Den;
            Work (WF + N + I) := (U - RI.A * Z (I - 1)) / Den;
         end loop;
         for I in reverse 0 .. M - 2 loop
            D (DF + I) := D (DF + I) - CP (I) * D (DF + I + 1);
            Work (WF + N + I) := Z (I) - CP (I) * Z (I + 1);
         end loop;
         Fact :=
           (D (DF) + R0.A * D (DF + M - 1) / Gamma)
           / (1.0 + Z (0) + R0.A * Z (M - 1) / Gamma);
         for I in 0 .. M - 1 loop
            D (DF + I) := D (DF + I) - Fact * Z (I);
         end loop;
      end if;
      D (DF + N - 1) := D (DF);
      if (for some Value of D => not Ops.Is_Finite (Value)) then
         Result := (False, (Out_Of_Range, To_Text ("d")));
      end if;
   end Periodic_Spline_Slopes;
end Ricemath_Interp.Periodic;
