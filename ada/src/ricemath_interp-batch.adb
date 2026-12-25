with Ricemath_Interp.Float_Ops;

package body Ricemath_Interp.Batch
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package Ops is new Ricemath_Interp.Float_Ops (Real);

   --  The shared walk: check the output length, then each point. Value gives
   --  the value on piece I at the point P.
   procedure Walk
     (X      : Vector;
      T      : Vector;
      Rule   : Extrapolate;
      Out_V  : in out Vector;
      Value  : not null access function (I : Natural; P : Real) return Real;
      Result : out Check_Result)
   is
      Last : constant Natural := X'Length - 2;
      I    : Natural := 0;
      P    : Real;
      V    : Real;
      Pt   : Check_Result;
   begin
      Result := (Ok => True);
      if Out_V'Length /= T'Length then
         Result :=
           (False, (Length_Mismatch, To_Text ("out"), T'Length, Out_V'Length));
         return;
      end if;
      for K in 0 .. T'Length - 1 loop
         P := T (T'First + K);
         Pt := Check_Point ("t", P);
         if not Pt.Ok then
            Result := Pt;
            return;
         end if;
         if K > 0 and then P < T (T'First + K - 1) then
            Result :=
              (False,
               (Invalid_Input, To_Text ("t"), To_Text ("must not decrease")));
            return;
         end if;
         if Rule = Error_Outside
           and then (P < X (X'First) or else P > X (X'Last))
         then
            Result := (False, (Kind => Outside_Grid));
            return;
         end if;
         while I < Last and then P >= X (X'First + I + 1) loop
            I := I + 1;
         end loop;
         V := Value (I, P);
         if not Ops.Is_Finite (V) then
            Result := (False, (Out_Of_Range, To_Text ("value")));
            return;
         end if;
         Out_V (Out_V'First + K) := V;
      end loop;
   end Walk;

   procedure Linear_Values_Sorted
     (X, Y, T : Vector;
      Rule    : Extrapolate;
      Out_V   : in out Vector;
      Result  : out Check_Result)
   is
      function Value (I : Natural; P : Real) return Real is
         X0 : constant Real := X (X'First + I);
         Y0 : constant Real := Y (Y'First + I);
         S  : constant Real := (P - X0) / (X (X'First + I + 1) - X0);
      begin
         return Y0 + S * (Y (Y'First + I + 1) - Y0);
      end Value;
   begin
      Result := Check_Grid ("x", X, 2);
      if Result.Ok then
         Result := Check_Values ("y", Y, X'Length);
      end if;
      if Result.Ok then
         Walk (X, T, Rule, Out_V, Value'Access, Result);
      end if;
   end Linear_Values_Sorted;

   procedure Cubic_Values_Sorted
     (X, Y, D, T : Vector;
      Rule       : Extrapolate;
      Out_V      : in out Vector;
      Result     : out Check_Result)
   is
      function Value (I : Natural; P : Real) return Real is
         H : constant Cubics.Triple :=
           Cubics.Hermite_Local
             (X (X'First + I),
              X (X'First + I + 1),
              Y (Y'First + I),
              Y (Y'First + I + 1),
              D (D'First + I),
              D (D'First + I + 1),
              P);
      begin
         return H (0);
      end Value;
   begin
      Result := Check_Grid ("x", X, 2);
      if Result.Ok then
         Result := Check_Values ("y", Y, X'Length);
      end if;
      if Result.Ok then
         Result := Check_Values ("d", D, X'Length);
      end if;
      if Result.Ok then
         Walk (X, T, Rule, Out_V, Value'Access, Result);
      end if;
   end Cubic_Values_Sorted;
end Ricemath_Interp.Batch;
