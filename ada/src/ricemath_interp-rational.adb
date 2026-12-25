package body Ricemath_Interp.Rational
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   function Fail (E : Error) return Evaluation
   is (False, E);

   procedure Floater_Hormann_Weights
     (X : Vector; D : Natural; W : in out Vector; Result : out Check_Result)
   is
      N : constant Natural := X'Length - 1;
      H : Real;
   begin
      Result := Check_Grid ("x", X, 2);
      if not Result.Ok then
         return;
      end if;
      if D > N then
         Result :=
           (False,
            (Invalid_Input,
             To_Text ("d"),
             To_Text ("the degree must be at most n = len(x) - 1")));
         return;
      end if;
      if W'Length < X'Length then
         Result :=
           (False, (Buffer_Too_Short, To_Text ("w"), X'Length, W'Length));
         return;
      end if;
      H := (X (X'Last) - X (X'First)) / Real (N);
      for K in 0 .. N loop
         declare
            Lo  : constant Natural := (if K > D then K - D else 0);
            Hi  : constant Natural := Natural'Min (K, N - D);
            Sum : Real := 0.0;
            P   : Real;
         begin
            for I in Lo .. Hi loop
               P := 1.0;
               for J in I .. I + D loop
                  if J /= K then
                     P := P * (H / (X (X'First + K) - X (X'First + J)));
                  end if;
               end loop;
               if I mod 2 = 0 then
                  Sum := Sum + P;
               else
                  Sum := Sum - P;
               end if;
            end loop;
            W (W'First + K) := Sum;
         end;
      end loop;
      Result := (Ok => True);
   end Floater_Hormann_Weights;

   function Check_Eval
     (X, Y, W : Vector; T : Real; Rule : Extrapolate) return Check_Result
   is
      R : Check_Result := Check_Grid ("x", X, 2);
   begin
      if not R.Ok then
         return R;
      end if;
      R := Check_Values ("y", Y, X'Length);
      if not R.Ok then
         return R;
      end if;
      R := Check_Values ("w", W, X'Length);
      if not R.Ok then
         return R;
      end if;
      if not (T - T = 0.0) then
         return (False, (Not_Finite, To_Text ("t"), 0));
      end if;
      if Rule = Error_Outside and then (T < X (X'First) or else T > X (X'Last))
      then
         return (False, (Kind => Outside_Grid));
      end if;
      return (Ok => True);
   end Check_Eval;

   function Barycentric_Rational_Eval
     (X, Y, W : Vector; T : Real; Rule : Extrapolate := Error_Outside)
      return Evaluation
   is
      R        : constant Check_Result := Check_Eval (X, Y, W, T, Rule);
      Num, Den : Real := 0.0;
      DT, A    : Real;
   begin
      if not R.Ok then
         return Fail (R.Err);
      end if;
      for K in 0 .. X'Length - 1 loop
         DT := T - X (X'First + K);
         if DT = 0.0 then
            return (True, Y (Y'First + K));
         end if;
         A := W (W'First + K) / DT;
         Num := Num + A * Y (Y'First + K);
         Den := Den + A;
      end loop;
      if Den = 0.0 then
         return
           Fail
             ((Invalid_Input,
               To_Text ("w"),
               To_Text ("the weights sum to zero at t")));
      end if;
      return (True, Num / Den);
   end Barycentric_Rational_Eval;

   function Barycentric_Rational_Derivative
     (X, Y, W : Vector; T : Real; Rule : Extrapolate := Error_Outside)
      return Evaluation
   is
      R        : constant Check_Result := Check_Eval (X, Y, W, T, Rule);
      N        : constant Natural := X'Length - 1;
      Num, Den : Real := 0.0;
      S, DT    : Real;
   begin
      if not R.Ok then
         return Fail (R.Err);
      end if;
      for I in 0 .. N loop
         if T = X (X'First + I) then
            if W (W'First + I) = 0.0 then
               return
                 Fail
                   ((Invalid_Input,
                     To_Text ("w"),
                     To_Text ("the weight at the knot is zero")));
            end if;
            S := 0.0;
            for K in 0 .. N loop
               if K /= I then
                  S :=
                    S
                    + W (W'First + K)
                      * (Y (Y'First + I) - Y (Y'First + K))
                      / (X (X'First + I) - X (X'First + K));
               end if;
            end loop;
            return (True, -S / W (W'First + I));
         end if;
      end loop;
      declare
         V : constant Evaluation :=
           Barycentric_Rational_Eval (X, Y, W, T, End_Piece);
      begin
         if not V.Ok then
            return V;
         end if;
         for K in 0 .. N loop
            DT := T - X (X'First + K);
            Num :=
              Num + W (W'First + K) * (V.Value - Y (Y'First + K)) / (DT * DT);
            Den := Den + W (W'First + K) / DT;
         end loop;
      end;
      return (True, Num / Den);
   end Barycentric_Rational_Derivative;

   function Floater_Hormann
     (X, Y : Vector;
      D    : Natural;
      W    : in out Vector;
      T    : Real;
      Rule : Extrapolate := Error_Outside) return Evaluation
   is
      R : Check_Result;
   begin
      Floater_Hormann_Weights (X, D, W, R);
      if not R.Ok then
         return Fail (R.Err);
      end if;
      return
        Barycentric_Rational_Eval
          (X, Y, W (W'First .. W'First + X'Length - 1), T, Rule);
   end Floater_Hormann;
end Ricemath_Interp.Rational;
