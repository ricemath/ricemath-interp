with Ricemath_Interp.Float_Ops;

package body Ricemath_Interp.Bilinear
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package Ops is new Ricemath_Interp.Float_Ops (Real);
   function Bilinear
     (X, Y, Z : Vector; P : Point; Rule : Extrapolate := Error_Outside)
      return Evaluation
   is
      R                            : Check_Result;
      NY                           : constant Natural := Y'Length;
      I, J                         : Natural;
      HX, HY, SX, SY, A, B, G0, G1 : Real;
      Z00, Z01, Z10, Z11           : Real;
      Values                       : Triple;
   begin
      R := Check_Grid ("x", X, 2);
      if not R.Ok then
         return (False, R.Err);
      end if;
      R := Check_Grid ("y", Y, 2);
      if not R.Ok then
         return (False, R.Err);
      end if;
      R := Check_Values ("z", Z, X'Length * NY);
      if not R.Ok then
         return (False, R.Err);
      end if;
      if (for some Coordinate of P => not Ops.Is_Finite (Coordinate)) then
         return
           (False, (Invalid_Input, To_Text ("p"), To_Text ("must be finite")));
      end if;
      if Rule = Error_Outside
        and then (P (0) < X (X'First)
                  or else P (0) > X (X'Last)
                  or else P (1) < Y (Y'First)
                  or else P (1) > Y (Y'Last))
      then
         return (False, (Kind => Outside_Grid));
      end if;
      I := Find_Interval (X, P (0));
      J := Find_Interval (Y, P (1));
      HX := X (X'First + I + 1) - X (X'First + I);
      HY := Y (Y'First + J + 1) - Y (Y'First + J);
      Z00 := Z (Z'First + I * NY + J);
      Z01 := Z (Z'First + I * NY + J + 1);
      Z10 := Z (Z'First + (I + 1) * NY + J);
      Z11 := Z (Z'First + (I + 1) * NY + J + 1);
      SX := (P (0) - X (X'First + I)) / HX;
      SY := (P (1) - Y (Y'First + J)) / HY;
      A := Z00 + SX * (Z10 - Z00);
      B := Z01 + SX * (Z11 - Z01);
      Values (0) := A + SY * (B - A);
      G0 := (Z10 - Z00) / HX;
      G1 := (Z11 - Z01) / HX;
      Values (1) := G0 + SY * (G1 - G0);
      Values (2) := (B - A) / HY;
      if (for some Value of Values => not Ops.Is_Finite (Value)) then
         return (False, (Out_Of_Range, To_Text ("value")));
      end if;
      return (True, Values);
   end Bilinear;
end Ricemath_Interp.Bilinear;
