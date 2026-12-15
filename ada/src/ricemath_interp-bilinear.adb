with Ricemath_Interp.Float_Ops;

package body Ricemath_Interp.Bilinear
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package Ops is new Ricemath_Interp.Float_Ops (Real);

   function Bilinear
     (X, Y, Z : Grids.Vector; P : Point; Rule : Extrapolate := Error_Outside)
      return Evaluation
   is
      R                                                : Grids.Check_Result;
      NY                                               : constant Natural :=
        Y'Length;
      I, J                                             : Natural;
      HX, HY, Z00, Z01, Z10, Z11, SX, SY, A, B, G0, G1 : Real;
      Values                                           : Triple;
   begin
      R := Grids.Check_Grid ("x", X, 2);
      if not R.Ok then
         return (False, R.Err);
      end if;
      R := Grids.Check_Grid ("y", Y, 2);
      if not R.Ok then
         return (False, R.Err);
      end if;
      R := Grids.Check_Values ("z", Z, X'Length * NY);
      if not R.Ok then
         return (False, R.Err);
      end if;
      R := Grids.Check_Point ("p", P (0));
      if R.Ok then
         R := Grids.Check_Point ("p", P (1));
      end if;
      if not R.Ok then
         return (False, R.Err);
      end if;
      if Rule = Error_Outside
        and then (P (0) < X (X'First)
                  or else P (0) > X (X'Last)
                  or else P (1) < Y (Y'First)
                  or else P (1) > Y (Y'Last))
      then
         return (False, (Kind => Outside_Grid));
      end if;
      I := Grids.Find_Interval (X, P (0));
      J := Grids.Find_Interval (Y, P (1));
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
      for Value of Values loop
         if not Ops.Is_Finite (Value) then
            return (False, (Out_Of_Range, To_Text ("value")));
         end if;
      end loop;
      return (True, Values);
   end Bilinear;
end Ricemath_Interp.Bilinear;
