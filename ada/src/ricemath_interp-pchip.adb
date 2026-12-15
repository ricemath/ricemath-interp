with Ricemath_Interp.Float_Ops;

package body Ricemath_Interp.Pchip
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package Ops is new Ricemath_Interp.Float_Ops (Real);

   function Sign (Value : Real) return Integer
   is (if Value > 0.0 then 1 elsif Value < 0.0 then -1 else 0);

   function End_Slope (H0, H1, M0, M1 : Real) return Real is
      E : constant Real := ((2.0 * H0 + H1) * M0 - H0 * M1) / (H0 + H1);
   begin
      if Sign (E) /= Sign (M0) then
         return 0.0;
      elsif Sign (M0) /= Sign (M1) and then abs E > 3.0 * abs M0 then
         return 3.0 * M0;
      else
         return E;
      end if;
   end End_Slope;

   procedure Pchip_Slopes
     (X, Y : Vector; D : in out Vector; Result : out Check_Result)
   is
      N                                                : constant Natural :=
        X'Length;
      H_Left, M_Left, H_Next, M_Next, H_Right, M_Right : Real;
      W1, W2                                           : Real;
      function Width (I : Natural) return Real
      is (X (X'First + I + 1) - X (X'First + I));
      function Secant (I : Natural; H : Real) return Real
      is ((Y (Y'First + I + 1) - Y (Y'First + I)) / H);
   begin
      Result := Check_Grid ("x", X, 2);
      if not Result.Ok then
         return;
      end if;
      Result := Check_Values ("y", Y, N);
      if not Result.Ok then
         return;
      end if;
      if D'Length /= N then
         Result := (False, (Length_Mismatch, To_Text ("d"), N, D'Length));
         return;
      end if;
      H_Left := Width (0);
      M_Left := Secant (0, H_Left);
      if N = 2 then
         D := [others => M_Left];
      else
         H_Next := Width (1);
         M_Next := Secant (1, H_Next);
         D (D'First) := End_Slope (H_Left, H_Next, M_Left, M_Next);
         for K in 1 .. N - 2 loop
            H_Right := Width (K);
            M_Right := Secant (K, H_Right);
            D (D'First + K) := 0.0;
            if Sign (M_Left) * Sign (M_Right) > 0 then
               W1 := 2.0 * H_Right + H_Left;
               W2 := H_Right + 2.0 * H_Left;
               D (D'First + K) := (W1 + W2) / (W1 / M_Left + W2 / M_Right);
            end if;
            H_Left := H_Right;
            M_Left := M_Right;
         end loop;
         H_Next := Width (N - 3);
         M_Next := Secant (N - 3, H_Next);
         D (D'Last) := End_Slope (H_Left, H_Next, M_Left, M_Next);
      end if;
      if (for some Value of D => not Ops.Is_Finite (Value)) then
         Result := (False, (Out_Of_Range, To_Text ("d")));
      end if;
   end Pchip_Slopes;
end Ricemath_Interp.Pchip;
