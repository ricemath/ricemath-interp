with Ricemath_Interp.Float_Ops;

package body Ricemath_Interp.Spline
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package Ops is new Ricemath_Interp.Float_Ops (Real);
   type Row_Values is record
      A, B, C, R : Real;
   end record;
   function Row
     (X, Y : Vector; E : End_Condition; I : Natural) return Row_Values
   is
      F                : constant Natural := X'First;
      G                : constant Natural := Y'First;
      N                : constant Natural := X'Length;
      Left_End         : constant Boolean := I = 0;
      J                : constant Natural := (if Left_End then 0 else N - 2);
      H                : constant Real := X (F + J + 1) - X (F + J);
      function Secant (K : Natural) return Real
      is ((Y (G + K + 1) - Y (G + K)) / (X (F + K + 1) - X (F + K)));
      S                : Real;
      K                : Natural;
      Other_H, Hs, Rhs : Real;
   begin
      if I > 0 and then I < N - 1 then
         declare
            HL : constant Real := X (F + I) - X (F + I - 1);
            HR : constant Real := X (F + I + 1) - X (F + I);
         begin
            return
              (HR,
               2.0 * (HL + HR),
               HL,
               3.0 * (HR * Secant (I - 1) + HL * Secant (I)));
         end;
      end if;
      S := Secant (J);
      case E.Kind is
         when Clamped                            =>
            return (0.0, 1.0, 0.0, (if Left_End then E.Left else E.Right));

         when Natural_Spline | Second_Derivative =>
            Rhs := 3.0 * S;
            if E.Kind = Second_Derivative then
               Rhs :=
                 (if Left_End
                  then 3.0 * S - E.Left * H / 2.0
                  else 3.0 * S + E.Right * H / 2.0);
            end if;
            return
              (if Left_End
               then (0.0, 2.0, 1.0, Rhs)
               else (1.0, 2.0, 0.0, Rhs));

         when Not_A_Knot                         =>
            K := (if Left_End then 1 else N - 3);
            Other_H := X (F + K + 1) - X (F + K);
            Hs := H + Other_H;
            Rhs :=
              (H + 2.0 * Hs) * (Other_H / Hs) * S + H * (H / Hs) * Secant (K);
            return
              (if Left_End
               then (0.0, Other_H, Hs, Rhs)
               else (Hs, Other_H, 0.0, Rhs));
      end case;
   end Row;
   procedure Check_Inputs
     (X, Y    : Vector;
      End_At  : End_Condition;
      Work, D : Vector;
      Result  : out Check_Result)
   is
      N : constant Natural := X'Length;
   begin
      Result := Check_Grid ("x", X, 2);
      if not Result.Ok then
         return;
      end if;
      Result := Check_Values ("y", Y, N);
      if not Result.Ok then
         return;
      end if;
      if End_At.Kind in Clamped | Second_Derivative
        and then not (Ops.Is_Finite (End_At.Left)
                      and Ops.Is_Finite (End_At.Right))
      then
         Result :=
           (False,
            (Invalid_Input, To_Text ("end"), To_Text ("must be finite")));
      elsif D'Length /= N then
         Result := (False, (Length_Mismatch, To_Text ("d"), N, D'Length));
      elsif Work'Length < N then
         Result :=
           (False, (Buffer_Too_Short, To_Text ("work"), N, Work'Length));
      end if;
   end Check_Inputs;
   procedure Cubic_Spline_Slopes
     (X, Y    : Vector;
      End_At  : End_Condition;
      Work, D : in out Vector;
      Result  : out Check_Result)
   is
      N                      : constant Natural := X'Length;
      DF                     : constant Natural := D'First;
      WF                     : constant Natural := Work'First;
      H0, H1, S0, S1, Q, Den : Real;
      Cur                    : Row_Values;
   begin
      Check_Inputs (X, Y, End_At, Work, D, Result);
      if not Result.Ok then
         return;
      end if;
      if End_At.Kind = Not_A_Knot and then N <= 3 then
         H0 := X (X'First + 1) - X (X'First);
         S0 := (Y (Y'First + 1) - Y (Y'First)) / H0;
         if N = 2 then
            D := [others => S0];
         else
            H1 := X (X'First + 2) - X (X'First + 1);
            S1 := (Y (Y'First + 2) - Y (Y'First + 1)) / H1;
            Q := (S1 - S0) / (H0 + H1);
            D (DF) := S0 - Q * H0;
            D (DF + 1) := S0 + Q * H0;
            D (DF + 2) := S0 + Q * (H0 + 2.0 * H1);
         end if;
      else
         Cur := Row (X, Y, End_At, 0);
         Work (WF) := Cur.C / Cur.B;
         D (DF) := Cur.R / Cur.B;
         for I in 1 .. N - 1 loop
            Cur := Row (X, Y, End_At, I);
            Den := Cur.B - Cur.A * Work (WF + I - 1);
            Work (WF + I) := Cur.C / Den;
            D (DF + I) := (Cur.R - Cur.A * D (DF + I - 1)) / Den;
         end loop;
         for I in reverse 0 .. N - 2 loop
            D (DF + I) := D (DF + I) - Work (WF + I) * D (DF + I + 1);
         end loop;
      end if;
      if (for some Value of D => not Ops.Is_Finite (Value)) then
         Result := (False, (Out_Of_Range, To_Text ("d")));
      end if;
   end Cubic_Spline_Slopes;
end Ricemath_Interp.Spline;
