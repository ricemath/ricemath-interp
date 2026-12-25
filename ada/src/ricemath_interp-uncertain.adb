with Ricemath_Interp.Float_Ops;

package body Ricemath_Interp.Uncertain
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package Ops is new Ricemath_Interp.Float_Ops (Real);
   package C is new Constants (Real);

   Ok_Result : constant Check_Result := (Ok => True);

   function Bad (Name, Reason : String) return Check_Result
   is (False, (Invalid_Input, To_Text (Name), To_Text (Reason)));

   function Check_U
     (Name : String; U : Vector; N : Natural) return Check_Result
   is
      R : constant Check_Result := Check_Values (Name, U, N);
   begin
      if not R.Ok then
         return R;
      end if;
      if (for some V of U => V < 0.0) then
         return Bad (Name, "an uncertainty must not be negative");
      end if;
      return Ok_Result;
   end Check_U;

   function Check_Scalar
     (Name : String; V : Real; Non_Negative : Boolean) return Check_Result is
   begin
      if not Ops.Is_Finite (V) or else (Non_Negative and then V < 0.0) then
         return
           Bad (Name, "must be finite (and not negative for an uncertainty)");
      end if;
      return Ok_Result;
   end Check_Scalar;

   function Need_Work (Work : Vector; Needed : Natural) return Check_Result is
   begin
      if Work'Length < Needed then
         return
           (False, (Buffer_Too_Short, To_Text ("work"), Needed, Work'Length));
      end if;
      return Ok_Result;
   end Need_Work;

   function Check_Out (W : Vector; N : Natural) return Check_Result is
   begin
      if W'Length /= N then
         return (False, (Length_Mismatch, To_Text ("out"), N, W'Length));
      end if;
      return Ok_Result;
   end Check_Out;

   function Finish (Var : Real) return Real
   is (if Var > 0.0 then Ops.Sqrt (Var) else 0.0);

   function Not_Finite_Value return Check_Result
   is (False, (Out_Of_Range, To_Text ("value")));

   procedure Influence_Weights_Linear
     (X : Vector; XQ : Real; W : in out Vector; Result : out Check_Result)
   is
      Loc : Locate_Result;
      I   : Natural;
      X0  : Real;
      T   : Real;
   begin
      Result := Check_Grid ("x", X, 2);
      if Result.Ok then
         Result := Check_Out (W, X'Length);
      end if;
      if Result.Ok then
         Result := Check_Scalar ("xq", XQ, False);
      end if;
      if not Result.Ok then
         return;
      end if;
      if XQ < X (X'First) or else XQ > X (X'Last) then
         Result := (False, (Kind => Outside_Grid));
         return;
      end if;
      Loc := Locate ("xq", X, XQ, Error_Outside);
      I := Loc.Index;
      X0 := X (X'First + I);
      T := (XQ - X0) / (X (X'First + I + 1) - X0);
      W := [others => 0.0];
      W (W'First + I) := 1.0 - T;
      W (W'First + I + 1) := T;
   end Influence_Weights_Linear;

   procedure Weights_Cubic
     (X      : Vector;
      End_At : Splines.End_Condition;
      XQ     : Real;
      W      : in out Vector;
      Work   : in out Vector;
      Result : out Check_Result)
   is
      N      : constant Natural := X'Length;
      F      : constant Integer := Work'First;
      E      : Vector renames Work (F .. F + N - 1);
      D      : Vector renames Work (F + N .. F + 2 * N - 1);
      Scr    : Vector renames Work (F + 2 * N .. F + 3 * N - 1);
      Vals   : Cubics.Triple;
      Offset : Real;
   begin
      Result := Check_Grid ("x", X, 2);
      if Result.Ok then
         Result := Check_Out (W, N);
      end if;
      if Result.Ok then
         Result := Need_Work (Work, 3 * N);
      end if;
      if Result.Ok then
         Result := Check_Scalar ("xq", XQ, False);
      end if;
      if not Result.Ok then
         return;
      end if;
      E := [others => 0.0];
      Splines.Cubic_Spline_Slopes (X, E, End_At, Scr, D, Result);
      if not Result.Ok then
         return;
      end if;
      Cubics.Eval (X, E, D, XQ, Error_Outside, Vals, Result);
      if not Result.Ok then
         return;
      end if;
      Offset := Vals (0);
      for J in 0 .. N - 1 loop
         E := [others => 0.0];
         E (E'First + J) := 1.0;
         Splines.Cubic_Spline_Slopes (X, E, End_At, Scr, D, Result);
         if not Result.Ok then
            return;
         end if;
         Cubics.Eval (X, E, D, XQ, Error_Outside, Vals, Result);
         if not Result.Ok then
            return;
         end if;
         W (W'First + J) := Vals (0) - Offset;
      end loop;
   end Weights_Cubic;

   procedure Influence_Weights_Cubic
     (X      : Vector;
      End_At : Splines.End_Condition;
      XQ     : Real;
      W      : in out Vector;
      Work   : in out Vector;
      Result : out Check_Result) is
   begin
      Weights_Cubic (X, End_At, XQ, W, Work, Result);
   end Influence_Weights_Cubic;

   function Var_Independent (W, U : Vector) return Real is
      Acc : Real := 0.0;
   begin
      for K in 0 .. W'Length - 1 loop
         Acc :=
           Acc
           + (W (W'First + K) * U (U'First + K))
             * (W (W'First + K) * U (U'First + K));
      end loop;
      return Acc;
   end Var_Independent;

   procedure Var_Cov
     (W      : Vector;
      Cov    : Vector;
      N      : Natural;
      Var    : out Real;
      Result : out Check_Result)
   is
      Inner : Real;
   begin
      Var := 0.0;
      if Cov'Length /= N * N then
         Result :=
           (False, (Length_Mismatch, To_Text ("cov"), N * N, Cov'Length));
         return;
      end if;
      Result := Check_Values ("cov", Cov, N * N);
      if not Result.Ok then
         return;
      end if;
      for I in 0 .. N - 1 loop
         Inner := 0.0;
         for J in 0 .. N - 1 loop
            Inner := Inner + Cov (Cov'First + I * N + J) * W (W'First + J);
         end loop;
         if Cov (Cov'First + I * N + I) < 0.0 then
            Result :=
              Bad ("cov", "a variance on the diagonal must not be negative");
            return;
         end if;
         Var := Var + W (W'First + I) * Inner;
      end loop;
   end Var_Cov;

   procedure Linear_Line
     (X, Y   : Vector;
      XQ     : Real;
      I      : out Natural;
      T      : out Real;
      Value  : out Real;
      Slope  : out Real;
      Result : out Check_Result)
   is
      Loc      : constant Locate_Result := Locate ("t", X, XQ, Error_Outside);
      H, Dy, S : Real;
   begin
      I := 0;
      T := 0.0;
      Value := 0.0;
      Slope := 0.0;
      if not Loc.Ok then
         Result := (False, Loc.Err);
         return;
      end if;
      I := Loc.Index;
      H := X (X'First + I + 1) - X (X'First + I);
      Dy := Y (Y'First + I + 1) - Y (Y'First + I);
      S := (XQ - X (X'First + I)) / H;
      T := S;
      Value := Y (Y'First + I) + S * Dy;
      Slope := Dy / H;
      if not Ops.Is_Finite (Value) or else not Ops.Is_Finite (Slope) then
         Result := Not_Finite_Value;
      else
         Result := Ok_Result;
      end if;
   end Linear_Line;

   procedure Linear_U_Cov
     (X, Y, Cov : Vector;
      XQ        : Real;
      Value, U  : out Real;
      Result    : out Check_Result)
   is
      N                   : constant Natural := X'Length;
      I                   : Natural;
      T, Slope, A, B, Var : Real;
      function Cv (R, S : Natural) return Real
      is (Cov (Cov'First + R * N + S));
   begin
      Value := 0.0;
      U := 0.0;
      Result := Check_Grid ("x", X, 2);
      if Result.Ok then
         Result := Check_Values ("y", Y, N);
      end if;
      if not Result.Ok then
         return;
      end if;
      Linear_Line (X, Y, XQ, I, T, Value, Slope, Result);
      if not Result.Ok then
         return;
      end if;
      A := 1.0 - T;
      B := T;
      if Cov'Length /= N * N then
         Result :=
           (False, (Length_Mismatch, To_Text ("cov"), N * N, Cov'Length));
         return;
      end if;
      Result := Check_Values ("cov", Cov, N * N);
      if not Result.Ok then
         return;
      end if;
      if Cv (I, I) < 0.0 or else Cv (I + 1, I + 1) < 0.0 then
         Result :=
           Bad ("cov", "a variance on the diagonal must not be negative");
         return;
      end if;
      Var :=
        A
        * A
        * Cv (I, I)
        + B * B * Cv (I + 1, I + 1)
        + A * B * (Cv (I, I + 1) + Cv (I + 1, I));
      U := Finish (Var);
   end Linear_U_Cov;

   procedure Linear_U_Xq
     (X, Y, U_Y : Vector;
      XQ, U_Xq  : Real;
      Value, U  : out Real;
      Result    : out Check_Result)
   is
      N                   : constant Natural := X'Length;
      I                   : Natural;
      T, Slope, A, B, Var : Real;
   begin
      Value := 0.0;
      U := 0.0;
      Result := Check_Grid ("x", X, 2);
      if Result.Ok then
         Result := Check_Values ("y", Y, N);
      end if;
      if Result.Ok then
         Result := Check_U ("u_y", U_Y, N);
      end if;
      if Result.Ok then
         Result := Check_Scalar ("u_xq", U_Xq, True);
      end if;
      if not Result.Ok then
         return;
      end if;
      Linear_Line (X, Y, XQ, I, T, Value, Slope, Result);
      if not Result.Ok then
         return;
      end if;
      A := (1.0 - T) * U_Y (U_Y'First + I);
      B := T * U_Y (U_Y'First + I + 1);
      Var := A * A + B * B + (Slope * U_Xq) * (Slope * U_Xq);
      U := Finish (Var);
   end Linear_U_Xq;

   procedure Covariance_Between_Linear
     (X, U_Y   : Vector;
      XQ1, XQ2 : Real;
      Value    : out Real;
      Result   : out Check_Result)
   is
      N      : constant Natural := X'Length;
      I1, I2 : Natural := 0;
      T1, T2 : Real := 0.0;

      procedure Cell
        (Q : Real; I : out Natural; T : out Real; R : out Check_Result)
      is
         X0 : Real;
      begin
         I := 0;
         T := 0.0;
         R := Check_Scalar ("xq", Q, False);
         if not R.Ok then
            return;
         end if;
         if Q < X (X'First) or else Q > X (X'Last) then
            R := (False, (Kind => Outside_Grid));
            return;
         end if;
         I := Find_Interval (X, Q);
         X0 := X (X'First + I);
         T := (Q - X0) / (X (X'First + I + 1) - X0);
      end Cell;

      function Weight (K, I : Natural; T : Real) return Real
      is (if K = I then 1.0 - T elsif K = I + 1 then T else 0.0);

      Lo, Hi : Natural;
      U      : Real;
   begin
      Value := 0.0;
      Result := Check_Grid ("x", X, 2);
      if Result.Ok then
         Result := Check_U ("u_y", U_Y, N);
      end if;
      if Result.Ok then
         Cell (XQ1, I1, T1, Result);
      end if;
      if Result.Ok then
         Cell (XQ2, I2, T2, Result);
      end if;
      if not Result.Ok then
         return;
      end if;
      Lo := Natural'Min (I1, I2);
      Hi := Natural'Min (Natural'Max (I1, I2) + 1, N - 1);
      for K in Lo .. Hi loop
         U := U_Y (U_Y'First + K);
         Value := Value + Weight (K, I1, T1) * Weight (K, I2, T2) * (U * U);
      end loop;
   end Covariance_Between_Linear;

   --  Value and slope of the cubic spline of (X, Y); Scratch has 2 n values.
   procedure Cubic_Value
     (X, Y    : Vector;
      End_At  : Splines.End_Condition;
      XQ      : Real;
      Scratch : in out Vector;
      Value   : out Real;
      Slope   : out Real;
      Result  : out Check_Result)
   is
      N    : constant Natural := X'Length;
      F    : constant Integer := Scratch'First;
      D    : Vector renames Scratch (F .. F + N - 1);
      Scr  : Vector renames Scratch (F + N .. F + 2 * N - 1);
      Vals : Cubics.Triple;
   begin
      Value := 0.0;
      Slope := 0.0;
      Splines.Cubic_Spline_Slopes (X, Y, End_At, Scr, D, Result);
      if not Result.Ok then
         return;
      end if;
      Cubics.Eval (X, Y, D, XQ, Error_Outside, Vals, Result);
      if Result.Ok then
         Value := Vals (0);
         Slope := Vals (1);
      end if;
   end Cubic_Value;

   procedure Cubic_U_Cov
     (X, Y, Cov : Vector;
      End_At    : Splines.End_Condition;
      XQ        : Real;
      Work      : in out Vector;
      Value, U  : out Real;
      Result    : out Check_Result)
   is
      N          : constant Natural := X'Length;
      F          : constant Integer := Work'First;
      Slope, Var : Real;
   begin
      Value := 0.0;
      U := 0.0;
      Result := Check_Grid ("x", X, 2);
      if Result.Ok then
         Result := Check_Values ("y", Y, N);
      end if;
      if Result.Ok then
         Result := Need_Work (Work, 4 * N);
      end if;
      if not Result.Ok then
         return;
      end if;
      declare
         W    : Vector renames Work (F .. F + N - 1);
         Rest : Vector renames Work (F + N .. F + 4 * N - 1);
      begin
         Weights_Cubic (X, End_At, XQ, W, Rest, Result);
         if not Result.Ok then
            return;
         end if;
         Cubic_Value (X, Y, End_At, XQ, Rest, Value, Slope, Result);
         if not Result.Ok then
            return;
         end if;
         Var_Cov (W, Cov, N, Var, Result);
         if Result.Ok then
            U := Finish (Var);
         end if;
      end;
   end Cubic_U_Cov;

   procedure Cubic_U_Xq
     (X, Y, U_Y : Vector;
      End_At    : Splines.End_Condition;
      XQ, U_Xq  : Real;
      Work      : in out Vector;
      Value, U  : out Real;
      Result    : out Check_Result)
   is
      N          : constant Natural := X'Length;
      F          : constant Integer := Work'First;
      Slope, Var : Real;
   begin
      Value := 0.0;
      U := 0.0;
      Result := Check_Grid ("x", X, 2);
      if Result.Ok then
         Result := Check_Values ("y", Y, N);
      end if;
      if Result.Ok then
         Result := Check_U ("u_y", U_Y, N);
      end if;
      if Result.Ok then
         Result := Check_Scalar ("u_xq", U_Xq, True);
      end if;
      if Result.Ok then
         Result := Need_Work (Work, 4 * N);
      end if;
      if not Result.Ok then
         return;
      end if;
      declare
         W    : Vector renames Work (F .. F + N - 1);
         Rest : Vector renames Work (F + N .. F + 4 * N - 1);
      begin
         Weights_Cubic (X, End_At, XQ, W, Rest, Result);
         if not Result.Ok then
            return;
         end if;
         Cubic_Value (X, Y, End_At, XQ, Rest, Value, Slope, Result);
         if not Result.Ok then
            return;
         end if;
         Var := Var_Independent (W, U_Y) + (Slope * U_Xq) * (Slope * U_Xq);
         U := Finish (Var);
      end;
   end Cubic_U_Xq;

   procedure Covariance_Between_Cubic
     (X, U_Y   : Vector;
      End_At   : Splines.End_Condition;
      XQ1, XQ2 : Real;
      Work     : in out Vector;
      Value    : out Real;
      Result   : out Check_Result)
   is
      N : constant Natural := X'Length;
      F : constant Integer := Work'First;
   begin
      Value := 0.0;
      Result := Check_Grid ("x", X, 2);
      if Result.Ok then
         Result := Check_U ("u_y", U_Y, N);
      end if;
      if Result.Ok then
         Result := Need_Work (Work, 5 * N);
      end if;
      if not Result.Ok then
         return;
      end if;
      declare
         W1   : Vector renames Work (F .. F + N - 1);
         W2   : Vector renames Work (F + N .. F + 2 * N - 1);
         Rest : Vector renames Work (F + 2 * N .. F + 5 * N - 1);
         U    : Real;
      begin
         Weights_Cubic (X, End_At, XQ1, W1, Rest, Result);
         if Result.Ok then
            Weights_Cubic (X, End_At, XQ2, W2, Rest, Result);
         end if;
         if not Result.Ok then
            return;
         end if;
         for K in 0 .. N - 1 loop
            U := U_Y (U_Y'First + K);
            Value := Value + W1 (W1'First + K) * W2 (W2'First + K) * (U * U);
         end loop;
      end;
   end Covariance_Between_Cubic;

   procedure Slopes_Of
     (Is_Pchip : Boolean;
      X, Y     : Vector;
      D        : in out Vector;
      R        : out Check_Result) is
   begin
      if Is_Pchip then
         Pchips.Pchip_Slopes (X, Y, D, R);
      else
         Akimas.Akima_Slopes (X, Y, D, R);
      end if;
   end Slopes_Of;

   procedure Value_Of
     (Is_Pchip : Boolean;
      X, Y     : Vector;
      D        : in out Vector;
      XQ       : Real;
      Value    : out Real;
      R        : out Check_Result)
   is
      Vals : Cubics.Triple;
   begin
      Value := 0.0;
      Slopes_Of (Is_Pchip, X, Y, D, R);
      if not R.Ok then
         return;
      end if;
      Cubics.Eval (X, Y, D, XQ, Error_Outside, Vals, R);
      if R.Ok then
         Value := Vals (0);
      end if;
   end Value_Of;

   procedure Rule_U
     (Is_Pchip    : Boolean;
      X, Y, U_Y   : Vector;
      XQ, U_Xq    : Real;
      Work        : in out Vector;
      Value, U    : out Real;
      Rule_Switch : out Boolean;
      Result      : out Check_Result)
   is
      N                                                           :
        constant Natural := X'Length;
      F                                                           :
        constant Integer := Work'First;
      Reach                                                       :
        constant Natural := (if Is_Pchip then 2 else 3);
      Vals                                                        :
        Cubics.Triple;
      I, Lo, Hi                                                   : Natural;
      Acc, Slope, Yj, Uj, Sp, Sm, Fwd, Bwd, Cen, Diff, Big, Floor : Real;
      Noise                                                       :
        constant Real := 1.0E3 * C.Epsilon;
   begin
      Value := 0.0;
      U := 0.0;
      Rule_Switch := False;
      Result := Check_Grid ("x", X, 2);
      if Result.Ok then
         Result := Check_Values ("y", Y, N);
      end if;
      if Result.Ok then
         Result := Check_U ("u_y", U_Y, N);
      end if;
      if Result.Ok then
         Result := Check_Scalar ("u_xq", U_Xq, True);
      end if;
      if Result.Ok then
         Result := Check_Scalar ("xq", XQ, False);
      end if;
      if Result.Ok then
         Result := Need_Work (Work, 3 * N);
      end if;
      if not Result.Ok then
         return;
      end if;
      declare
         Yp : Vector renames Work (F .. F + N - 1);
         D  : Vector renames Work (F + N .. F + 2 * N - 1);
         D0 : Vector renames Work (F + 2 * N .. F + 3 * N - 1);
      begin
         Slopes_Of (Is_Pchip, X, Y, D0, Result);
         if not Result.Ok then
            return;
         end if;
         Cubics.Eval (X, Y, D0, XQ, Error_Outside, Vals, Result);
         if not Result.Ok then
            return;
         end if;
         Value := Vals (0);
         Slope := Vals (1);
         I := Find_Interval (X, XQ);
         Lo := (if I >= Reach - 1 then I - (Reach - 1) else 0);
         Hi := Natural'Min (I + Reach, N - 1);
         Acc := 0.0;
         for J in Lo .. Hi loop
            Yj := Y (Y'First + J);
            Uj := U_Y (U_Y'First + J);
            if Uj /= 0.0 then
               Yp := Y;
               Yp (Yp'First + J) := Yj + Uj;
               Value_Of (Is_Pchip, X, Yp, D, XQ, Sp, Result);
               if not Result.Ok then
                  return;
               end if;
               Yp (Yp'First + J) := Yj - Uj;
               Value_Of (Is_Pchip, X, Yp, D, XQ, Sm, Result);
               if not Result.Ok then
                  return;
               end if;
               Fwd := (Sp - Value) / Uj;
               Bwd := (Value - Sm) / Uj;
               Cen := (Sp - Sm) / (2.0 * Uj);
               Acc := Acc + (Cen * Uj) * (Cen * Uj);
               Diff := abs (Fwd - Bwd);
               Big := (if abs Fwd > abs Bwd then abs Fwd else abs Bwd);
               Floor := Noise * (abs Value + abs Sp + abs Sm) / Uj;
               if Diff > 0.1 * Big and then Diff > Floor then
                  Rule_Switch := True;
               end if;
            end if;
         end loop;
      end;
      U := Finish (Acc + (Slope * U_Xq) * (Slope * U_Xq));
   end Rule_U;

   procedure Pchip_U_Xq
     (X, Y, U_Y   : Vector;
      XQ, U_Xq    : Real;
      Work        : in out Vector;
      Value, U    : out Real;
      Rule_Switch : out Boolean;
      Result      : out Check_Result) is
   begin
      Rule_U (True, X, Y, U_Y, XQ, U_Xq, Work, Value, U, Rule_Switch, Result);
   end Pchip_U_Xq;

   procedure Akima_U_Xq
     (X, Y, U_Y   : Vector;
      XQ, U_Xq    : Real;
      Work        : in out Vector;
      Value, U    : out Real;
      Rule_Switch : out Boolean;
      Result      : out Check_Result) is
   begin
      Rule_U (False, X, Y, U_Y, XQ, U_Xq, Work, Value, U, Rule_Switch, Result);
   end Akima_U_Xq;
end Ricemath_Interp.Uncertain;
