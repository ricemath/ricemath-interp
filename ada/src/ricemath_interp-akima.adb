with Ricemath_Interp.Float_Ops;

package body Ricemath_Interp.Akima
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package Ops is new Ricemath_Interp.Float_Ops (Real);
   type Window is array (0 .. 3) of Real;

   function Weighted (W : Window; Modified : Boolean) return Real is
      W1  : Real := abs (W (3) - W (2));
      W2  : Real := abs (W (1) - W (0));
      Sum : Real;
   begin
      if Modified then
         W1 := W1 + abs (W (3) + W (2)) / 2.0;
         W2 := W2 + abs (W (1) + W (0)) / 2.0;
      end if;
      Sum := W1 + W2;
      if Sum = 0.0 then
         return (W (1) + W (2)) / 2.0;
      end if;
      return W (1) + (W2 / Sum) * (W (2) - W (1));
   end Weighted;

   procedure Slopes
     (X, Y     : Grids.Vector;
      D        : in out Grids.Vector;
      Modified : Boolean;
      Result   : out Grids.Check_Result)
   is
      N                      : constant Natural := X'Length;
      W                      : Window;
      M0, M1, MM1, MM2, Next : Real;
      function Secant (J : Natural) return Real
      is ((Y (Y'First + J + 1) - Y (Y'First + J))
          / (X (X'First + J + 1) - X (X'First + J)));
   begin
      Result := Grids.Check_Grid ("x", X, 2);
      if not Result.Ok then
         return;
      end if;
      Result := Grids.Check_Values ("y", Y, N);
      if not Result.Ok then
         return;
      end if;
      if D'Length /= N then
         Result := (False, (Length_Mismatch, To_Text ("d"), N, D'Length));
         return;
      end if;
      if N = 2 then
         M0 := Secant (0);
         D (D'First) := M0;
         D (D'First + 1) := M0;
      else
         M0 := Secant (0);
         M1 := Secant (1);
         MM1 := 2.0 * M0 - M1;
         MM2 := 2.0 * MM1 - M0;
         W := [MM2, MM1, M0, M1];
         for I in 0 .. N - 2 loop
            D (D'First + I) := Weighted (W, Modified);
            if I + 3 < N then
               Next := Secant (I + 2);
            else
               Next := 2.0 * W (3) - W (2);
            end if;
            W := [W (1), W (2), W (3), Next];
         end loop;
         D (D'Last) := Weighted (W, Modified);
      end if;
      for Value of D loop
         if not Ops.Is_Finite (Value) then
            Result := (False, (Out_Of_Range, To_Text ("d")));
            return;
         end if;
      end loop;
   end Slopes;

   procedure Akima_Slopes
     (X, Y   : Grids.Vector;
      D      : in out Grids.Vector;
      Result : out Grids.Check_Result) is
   begin
      Slopes (X, Y, D, False, Result);
   end Akima_Slopes;

   procedure Makima_Slopes
     (X, Y   : Grids.Vector;
      D      : in out Grids.Vector;
      Result : out Grids.Check_Result) is
   begin
      Slopes (X, Y, D, True, Result);
   end Makima_Slopes;
end Ricemath_Interp.Akima;
