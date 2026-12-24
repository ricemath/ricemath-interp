with Ricemath_Interp.Float_Ops;

package body Ricemath_Interp.Bspline
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package Ops is new Ricemath_Interp.Float_Ops (Real);

   Max_Degree : constant := 7;

   --  Products that feed a sum are written a * b + c in separate operations,
   --  as in the Rust code; the project switch -ffp-contract=off keeps it so.

   type Local is array (0 .. Max_Degree + 1) of Real;

   function Bad (Name, Reason : String) return Check_Result
   is (False, (Invalid_Input, To_Text (Name), To_Text (Reason)));

   function Zero_Based (V : Vector) return Vector is
      R : Vector (0 .. V'Length - 1);
   begin
      for I in R'Range loop
         R (I) := V (V'First + I);
      end loop;
      return R;
   end Zero_Based;

   function Work_Len (N_Coef, K : Natural) return Natural
   is (N_Coef * (3 * K + 2));

   --  The knots are zero based here. N gets the number of coefficients.
   procedure Check_Knots
     (T : Vector; K : Natural; N : out Natural; Result : out Check_Result) is
   begin
      N := 0;
      Result := (Ok => True);
      if K > Max_Degree then
         Result := Bad ("k", "degree must be 0 to 7");
         return;
      end if;
      if T'Length < 2 * K + 2 then
         Result :=
           (False, (Too_Few_Points, To_Text ("t"), T'Length, 2 * K + 2));
         return;
      end if;
      for I in 0 .. T'Length - 2 loop
         if not (Ops.Is_Finite (T (I)) and then Ops.Is_Finite (T (I + 1))) then
            Result := (False, (Not_Finite, To_Text ("t"), I));
            return;
         end if;
         if T (I + 1) < T (I) then
            Result := (False, (Not_Increasing, To_Text ("t"), I + 1));
            return;
         end if;
      end loop;
      N := T'Length - K - 1;
      if T (K) >= T (N) then
         Result := Bad ("t", "the domain t_k to t_n is empty");
      end if;
   end Check_Knots;

   function Check_Coef (C : Vector; N : Natural) return Check_Result is
   begin
      if C'Length /= N then
         return (False, (Length_Mismatch, To_Text ("c"), N, C'Length));
      end if;
      for I in 0 .. C'Length - 1 loop
         if not Ops.Is_Finite (C (I)) then
            return (False, (Not_Finite, To_Text ("c"), I));
         end if;
      end loop;
      return (Ok => True);
   end Check_Coef;

   function Span_Of (T : Vector; K, N : Natural; X : Real) return Natural is
      Lo  : Natural := K;
      Hi  : Natural := N;
      Mid : Natural;
   begin
      while Hi - Lo > 1 loop
         Mid := Lo + (Hi - Lo) / 2;
         if T (Mid) <= X then
            Lo := Mid;
         else
            Hi := Mid;
         end if;
      end loop;
      if X < T (K) then
         while Lo + 1 < N and then T (Lo) = T (Lo + 1) loop
            Lo := Lo + 1;
         end loop;
      elsif X >= T (N) then
         Lo := N - 1;
         while Lo > K and then T (Lo) = T (Lo + 1) loop
            Lo := Lo - 1;
         end loop;
      end if;
      return Lo;
   end Span_Of;

   procedure Locate_Span
     (T      : Vector;
      K      : Natural;
      X      : Real;
      Rule   : Extrapolate;
      N, I   : out Natural;
      Result : out Check_Result) is
   begin
      I := 0;
      Check_Knots (T, K, N, Result);
      if not Result.Ok then
         return;
      end if;
      if not Ops.Is_Finite (X) then
         Result := Bad ("x", "must be finite");
      elsif Rule = Error_Outside and then (X < T (K) or else X > T (N)) then
         Result := (False, (Kind => Outside_Grid));
      else
         I := Span_Of (T, K, N, X);
      end if;
   end Locate_Span;

   function Basis_Local (T : Vector; P, I : Natural; X : Real) return Local is
      Out_V, Left, Right : Local := [others => 0.0];
      Saved, Temp        : Real;
   begin
      Out_V (0) := 1.0;
      for J in 1 .. P loop
         Left (J) := X - T (I + 1 - J);
         Right (J) := T (I + J) - X;
         Saved := 0.0;
         for R in 0 .. J - 1 loop
            Temp := Out_V (R) / (Right (R + 1) + Left (J - R));
            Out_V (R) := Saved + Right (R + 1) * Temp;
            Saved := Left (J - R) * Temp;
         end loop;
         Out_V (J) := Saved;
      end loop;
      return Out_V;
   end Basis_Local;

   function Deriv_Local
     (T : Vector; K, I : Natural; X : Real; R : Natural; C : Local) return Real
   is
      Cur    : Local := C;
      P, J   : Natural;
      Factor : Real;
      Den    : Real;
      Basis  : Local;
      Sum    : Real := 0.0;
   begin
      if R > K then
         return 0.0;
      end if;
      for S in 1 .. R loop
         P := K - S + 1;
         Factor := Real (P);
         for Q in reverse S .. K loop
            J := I - K + Q;
            Den := T (J + P) - T (J);
            Cur (Q) := Factor * (Cur (Q) - Cur (Q - 1)) / Den;
         end loop;
      end loop;
      Basis := Basis_Local (T, K - R, I, X);
      for M in 0 .. K - R loop
         Sum := Basis (M) * Cur (R + M) + Sum;
      end loop;
      return Sum;
   end Deriv_Local;

   function Local_Coef (C : Vector; K, I : Natural) return Local is
      L : Local := [others => 0.0];
   begin
      for Q in 0 .. K loop
         L (Q) := C (I - K + Q);
      end loop;
      return L;
   end Local_Coef;

   function Unit (M : Natural) return Local is
      L : Local := [others => 0.0];
   begin
      L (M) := 1.0;
      return L;
   end Unit;

   procedure Basis
     (T      : Vector;
      K      : Natural;
      X      : Real;
      Values : in out Vector;
      Span   : out Natural;
      Result : out Check_Result)
   is
      TT : constant Vector := Zero_Based (T);
      N  : Natural;
      B  : Local;
   begin
      Span := 0;
      Locate_Span (TT, K, X, Error_Outside, N, Span, Result);
      if not Result.Ok then
         return;
      end if;
      if Values'Length < K + 1 then
         Result :=
           (False, (Buffer_Too_Short, To_Text ("out"), K + 1, Values'Length));
         return;
      end if;
      B := Basis_Local (TT, K, Span, X);
      for M in 0 .. K loop
         Values (Values'First + M) := B (M);
      end loop;
   end Basis;

   procedure Basis_Derivs
     (T      : Vector;
      K      : Natural;
      X      : Real;
      Order  : Natural;
      Values : in out Vector;
      Span   : out Natural;
      Result : out Check_Result)
   is
      TT : constant Vector := Zero_Based (T);
      N  : Natural;
   begin
      Locate_Span (TT, K, X, Error_Outside, N, Span, Result);
      if not Result.Ok then
         return;
      end if;
      if Order > K then
         Result := Bad ("order", "must be at most the degree");
         return;
      end if;
      if Values'Length < (Order + 1) * (K + 1) then
         Result :=
           (False,
            (Buffer_Too_Short,
             To_Text ("out"),
             (Order + 1) * (K + 1),
             Values'Length));
         return;
      end if;
      for R in 0 .. Order loop
         for M in 0 .. K loop
            Values (Values'First + R * (K + 1) + M) :=
              Deriv_Local (TT, K, Span, X, R, Unit (M));
         end loop;
      end loop;
   end Basis_Derivs;

   procedure Derivative
     (T, C   : Vector;
      K      : Natural;
      X      : Real;
      Order  : Natural;
      Rule   : Extrapolate;
      Value  : out Real;
      Result : out Check_Result)
   is
      TT   : constant Vector := Zero_Based (T);
      CC   : constant Vector := Zero_Based (C);
      N, I : Natural;
   begin
      Value := 0.0;
      Locate_Span (TT, K, X, Rule, N, I, Result);
      if not Result.Ok then
         return;
      end if;
      Result := Check_Coef (CC, N);
      if not Result.Ok then
         return;
      end if;
      Value := Deriv_Local (TT, K, I, X, Order, Local_Coef (CC, K, I));
      if not Ops.Is_Finite (Value) then
         Value := 0.0;
         Result := (False, (Out_Of_Range, To_Text ("value")));
      end if;
   end Derivative;

   procedure Value_At
     (T, C   : Vector;
      K      : Natural;
      X      : Real;
      Value  : out Real;
      Result : out Check_Result) is
   begin
      Derivative (T, C, K, X, 0, Error_Outside, Value, Result);
   end Value_At;

   function Anti (T, C : Vector; K, N : Natural; X : Real) return Real is
      I      : constant Natural := Span_Of (T, K, N, X);
      P      : constant Natural := K + 1;
      Basis  : constant Local := Basis_Local (T, P, I, X);
      Denom  : constant Real := Real (P);
      Total  : Real := 0.0;
      Suffix : Real := 0.0;
      W, F   : Real;
   begin
      for J in reverse 0 .. N - 1 loop
         if J <= I and then J + P >= I then
            Suffix := Suffix + Basis (J + P - I);
         end if;
         W := (T (J + K + 1) - T (J)) / Denom;
         F := (if J + P < I then 1.0 else Suffix);
         Total := C (J) * W * F + Total;
      end loop;
      return Total;
   end Anti;

   procedure Integral
     (T, C   : Vector;
      K      : Natural;
      A, B   : Real;
      Value  : out Real;
      Result : out Check_Result)
   is
      TT : constant Vector := Zero_Based (T);
      CC : constant Vector := Zero_Based (C);
      N  : Natural;
   begin
      Value := 0.0;
      Check_Knots (TT, K, N, Result);
      if not Result.Ok then
         return;
      end if;
      Result := Check_Coef (CC, N);
      if not Result.Ok then
         return;
      end if;
      for Step in 1 .. 2 loop
         declare
            V : constant Real := (if Step = 1 then A else B);
         begin
            if not Ops.Is_Finite (V) then
               Result :=
                 Bad ((if Step = 1 then "a" else "b"), "must be finite");
               return;
            end if;
            if V < TT (K) or else V > TT (N) then
               Result := (False, (Kind => Outside_Grid));
               return;
            end if;
         end;
      end loop;
      Value := Anti (TT, CC, K, N, B) - Anti (TT, CC, K, N, A);
      if not Ops.Is_Finite (Value) then
         Value := 0.0;
         Result := (False, (Out_Of_Range, To_Text ("value")));
      end if;
   end Integral;

   procedure Insert_Knot
     (T, C         : Vector;
      K            : Natural;
      X            : Real;
      T_Out, C_Out : in out Vector;
      Result       : out Check_Result)
   is
      TT    : constant Vector := Zero_Based (T);
      CC    : constant Vector := Zero_Based (C);
      TF    : constant Natural := T_Out'First;
      CF    : constant Natural := C_Out'First;
      N, I  : Natural;
      Count : Natural := 0;
      A     : Real;
   begin
      Locate_Span (TT, K, X, Error_Outside, N, I, Result);
      if not Result.Ok then
         return;
      end if;
      Result := Check_Coef (CC, N);
      if not Result.Ok then
         return;
      end if;
      if T_Out'Length /= T'Length + 1 then
         Result :=
           (False,
            (Length_Mismatch, To_Text ("t_out"), T'Length + 1, T_Out'Length));
         return;
      end if;
      if C_Out'Length /= N + 1 then
         Result :=
           (False, (Length_Mismatch, To_Text ("c_out"), N + 1, C_Out'Length));
         return;
      end if;
      for V of TT loop
         if V = X then
            Count := Count + 1;
         end if;
      end loop;
      if Count > K then
         Result := Bad ("x", "the knot already occurs k + 1 times");
         return;
      end if;
      for M in 0 .. T_Out'Length - 1 loop
         T_Out (TF + M) :=
           (if M <= I then TT (M) elsif M = I + 1 then X else TT (M - 1));
      end loop;
      for J in 0 .. N loop
         if J + K <= I then
            C_Out (CF + J) := CC (J);
         elsif J > I then
            C_Out (CF + J) := CC (J - 1);
         else
            A := (X - TT (J)) / (TT (J + K) - TT (J));
            C_Out (CF + J) := A * CC (J) + (1.0 - A) * CC (J - 1);
         end if;
      end loop;
   end Insert_Knot;

   function Schoenberg_Whitney
     (T, X : Vector; K, N : Natural) return Check_Result
   is
      M      : Natural := 0;
      Found  : Boolean;
      V      : Real;
      Lo, Hi : Real;
      Above  : Boolean;
   begin
      for J in 0 .. N - 1 loop
         Lo := T (J);
         Hi := T (J + K + 1);
         Found := False;
         while M < X'Length loop
            V := X (M);
            M := M + 1;
            Above :=
              V > Lo or else (V = Lo and then (J = 0 or else Lo = T (J + K)));
            if Above and then (V < Hi or else (J + 1 = N and then V = Hi)) then
               Found := True;
               exit;
            end if;
            if V >= Hi then
               exit;
            end if;
         end loop;
         if not Found then
            return Bad ("x", "the Schoenberg-Whitney conditions fail");
         end if;
      end loop;
      return (Ok => True);
   end Schoenberg_Whitney;

   --  Position of the entry (R, Col) in the band storage, or -1 outside it.
   function Band_Pos (R, Col, K : Natural) return Integer
   is (if Col + K < R then -1 else R * (3 * K + 1) + (Col + K - R));

   --  Gauss elimination with row pivoting on the band system in Work (the
   --  band, then the right side). The answer is in the right side.
   procedure Solve_Banded
     (Work : in out Vector; N, K : Natural; Result : out Check_Result)
   is
      WF                : constant Natural := Work'First;
      Rhs               : constant Natural := WF + N * (3 * K + 1);
      Last, Last_Col, P : Natural;
      Best, F, Pivot, S : Real;
      Swap              : Real;
      function At_Pos (R, Col : Natural) return Natural
      is (WF + Band_Pos (R, Col, K));
   begin
      Result := (Ok => True);
      for C in 0 .. N - 1 loop
         Last := Natural'Min (C + K, N - 1);
         Last_Col := Natural'Min (C + 2 * K, N - 1);
         P := C;
         Best := abs Work (At_Pos (C, C));
         for R in C + 1 .. Last loop
            if abs Work (At_Pos (R, C)) > Best then
               Best := abs Work (At_Pos (R, C));
               P := R;
            end if;
         end loop;
         if Ops.Is_NaN (Best) or else Best <= 0.0 then
            Result := Bad ("x", "the system is singular");
            return;
         end if;
         if P /= C then
            for Col in C .. Last_Col loop
               Swap := Work (At_Pos (C, Col));
               Work (At_Pos (C, Col)) := Work (At_Pos (P, Col));
               Work (At_Pos (P, Col)) := Swap;
            end loop;
            Swap := Work (Rhs + C);
            Work (Rhs + C) := Work (Rhs + P);
            Work (Rhs + P) := Swap;
         end if;
         Pivot := Work (At_Pos (C, C));
         for R in C + 1 .. Last loop
            F := Work (At_Pos (R, C)) / Pivot;
            if F /= 0.0 then
               for Col in C .. Last_Col loop
                  Work (At_Pos (R, Col)) :=
                    Work (At_Pos (R, Col)) - F * Work (At_Pos (C, Col));
               end loop;
               Work (Rhs + R) := Work (Rhs + R) - F * Work (Rhs + C);
            end if;
         end loop;
      end loop;
      for C in reverse 0 .. N - 1 loop
         S := Work (Rhs + C);
         for Col in C + 1 .. Natural'Min (C + 2 * K, N - 1) loop
            S := S - Work (At_Pos (C, Col)) * Work (Rhs + Col);
         end loop;
         Work (Rhs + C) := S / Work (At_Pos (C, C));
      end loop;
   end Solve_Banded;

   function Check_Work (Work : Vector; N, K : Natural) return Check_Result is
   begin
      if Work'Length < Work_Len (N, K) then
         return
           (False,
            (Buffer_Too_Short,
             To_Text ("work"),
             Work_Len (N, K),
             Work'Length));
      end if;
      return (Ok => True);
   end Check_Work;

   function All_Finite (Name : String; V : Vector) return Check_Result is
   begin
      for Item of V loop
         if not Ops.Is_Finite (Item) then
            return (False, (Out_Of_Range, To_Text (Name)));
         end if;
      end loop;
      return (Ok => True);
   end All_Finite;

   function Check_End
     (Name : String; V : Vector; H : Natural) return Check_Result is
   begin
      if V'Length /= H then
         return (False, (Length_Mismatch, To_Text (Name), H, V'Length));
      end if;
      return All_Finite (Name, V);
   end Check_End;

   --  Fill the system for interpolation and solve it. T, X, Y are zero based.
   procedure Interpolate_Core
     (T, X, Y     : Vector;
      K           : Natural;
      Clamped     : Boolean;
      Left, Right : Vector;
      C, Work     : in out Vector;
      Result      : out Check_Result)
   is
      N                              : Natural;
      WF                             : constant Natural := Work'First;
      H, Rhs0, Row, Order, I, P, Col : Natural;
      Xe, Value                      : Real;
      B                              : Local;
   begin
      Check_Knots (T, K, N, Result);
      if not Result.Ok then
         return;
      end if;
      if C'Length /= N then
         Result := (False, (Length_Mismatch, To_Text ("c"), N, C'Length));
         return;
      end if;
      Result := Check_Work (Work, N, K);
      if not Result.Ok then
         return;
      end if;
      for Q in 0 .. Work_Len (N, K) - 1 loop
         Work (WF + Q) := 0.0;
      end loop;
      H := (N - X'Length) / 2;
      Rhs0 := WF + N * (3 * K + 1);
      for Side in 0 .. 1 loop
         Xe := (if Side = 0 then T (K) else T (N));
         I := (if Side = 0 then K else N - 1);
         for Q in 0 .. H - 1 loop
            Row := (if Side = 0 then Q else N - H + Q);
            Value := 0.0;
            Order := (K + 2) / 2 + Q;
            if Clamped then
               Order := Q + 1;
               Value :=
                 (if Side = 0
                  then Left (Left'First + Q)
                  else Right (Right'First + Q));
            end if;
            for M in 0 .. K loop
               Col := I - K + M;
               if Band_Pos (Row, Col, K) < 0 then
                  Result := Bad ("work", "entry outside the band");
                  return;
               end if;
               P := Band_Pos (Row, Col, K) + WF;
               Work (P) := Deriv_Local (T, K, I, Xe, Order, Unit (M));
            end loop;
            Work (Rhs0 + Row) := Value;
         end loop;
      end loop;
      for J in 0 .. X'Length - 1 loop
         I := Span_Of (T, K, N, X (J));
         B := Basis_Local (T, K, I, X (J));
         for M in 0 .. K loop
            Col := I - K + M;
            if Band_Pos (H + J, Col, K) < 0 then
               Result := Bad ("work", "entry outside the band");
               return;
            end if;
            Work (WF + Band_Pos (H + J, Col, K)) := B (M);
         end loop;
         Work (Rhs0 + H + J) := Y (J);
      end loop;
      Solve_Banded (Work, N, K, Result);
      if not Result.Ok then
         return;
      end if;
      for Q in 0 .. N - 1 loop
         C (C'First + Q) := Work (Rhs0 + Q);
      end loop;
      Result := All_Finite ("c", C);
   end Interpolate_Core;

   procedure Interpolate_Knots
     (T, X, Y : Vector;
      K       : Natural;
      C, Work : in out Vector;
      Result  : out Check_Result)
   is
      TT   : constant Vector := Zero_Based (T);
      XX   : constant Vector := Zero_Based (X);
      YY   : constant Vector := Zero_Based (Y);
      N    : Natural;
      None : constant Vector (1 .. 0) := [others => 0.0];
   begin
      Check_Knots (TT, K, N, Result);
      if not Result.Ok then
         return;
      end if;
      Result := Check_Grid ("x", XX, 1);
      if not Result.Ok then
         return;
      end if;
      Result := Check_Values ("x", XX, N);
      if not Result.Ok then
         return;
      end if;
      Result := Check_Values ("y", YY, N);
      if not Result.Ok then
         return;
      end if;
      if XX (0) < TT (K) or else XX (N - 1) > TT (N) then
         Result := (False, (Kind => Outside_Grid));
         return;
      end if;
      Result := Schoenberg_Whitney (TT, XX, K, N);
      if not Result.Ok then
         return;
      end if;
      Interpolate_Core (TT, XX, YY, K, False, None, None, C, Work, Result);
   end Interpolate_Knots;

   procedure Interpolate_End
     (X, Y        : Vector;
      K           : Natural;
      Kind        : End_Kind;
      Left, Right : Vector;
      T, C, Work  : in out Vector;
      Result      : out Check_Result)
   is
      XX                             : constant Vector := Zero_Based (X);
      YY                             : constant Vector := Zero_Based (Y);
      N                              : constant Natural := X'Length;
      Plain                          : constant Boolean :=
        Kind = Not_A_Knot_End;
      Clamped                        : constant Boolean := Kind = Clamped_End;
      H, N_Coef, N_Knots, J, Min_Pts : Natural;
      TF                             : constant Natural := T'First;
      First, Last                    : Real;
      TT                             : Vector (0 .. T'Length - 1) :=
        [others => 0.0];
   begin
      if K > Max_Degree then
         Result := Bad ("k", "degree must be 0 to 7");
         return;
      end if;
      if not Plain and then K mod 2 = 0 then
         Result := Bad ("end", "natural and clamped ends need an odd degree");
         return;
      end if;
      Min_Pts := (if Plain then K + 1 else 2);
      Result := Check_Grid ("x", XX, Min_Pts);
      if not Result.Ok then
         return;
      end if;
      Result := Check_Values ("y", YY, N);
      if not Result.Ok then
         return;
      end if;
      H := (if Plain then 0 else (K - 1) / 2);
      N_Coef := N + 2 * H;
      N_Knots := N_Coef + K + 1;
      if T'Length /= N_Knots then
         Result :=
           (False, (Length_Mismatch, To_Text ("t"), N_Knots, T'Length));
         return;
      end if;
      if C'Length /= N_Coef then
         Result := (False, (Length_Mismatch, To_Text ("c"), N_Coef, C'Length));
         return;
      end if;
      if Clamped then
         Result := Check_End ("left", Left, H);
         if not Result.Ok then
            return;
         end if;
         Result := Check_End ("right", Right, H);
         if not Result.Ok then
            return;
         end if;
      end if;
      First := XX (0);
      Last := XX (N - 1);
      for M in 0 .. N_Knots - 1 loop
         if M <= K then
            TT (M) := First;
         elsif M >= N_Coef then
            TT (M) := Last;
         elsif Plain and then K mod 2 = 1 then
            TT (M) := XX ((K + 2) / 2 + M - K - 1);
         elsif Plain then
            J := K / 2 + M - K - 1;
            TT (M) := (XX (J) + XX (J + 1)) * 0.5;
         else
            TT (M) := XX (M - K);
         end if;
      end loop;
      for M in 0 .. N_Knots - 1 loop
         T (TF + M) := TT (M);
      end loop;
      Interpolate_Core (TT, XX, YY, K, Clamped, Left, Right, C, Work, Result);
   end Interpolate_End;

   procedure Interpolate
     (X, Y       : Vector;
      K          : Natural;
      T, C, Work : in out Vector;
      Result     : out Check_Result)
   is
      None : constant Vector (1 .. 0) := [others => 0.0];
   begin
      Interpolate_End
        (X, Y, K, Not_A_Knot_End, None, None, T, C, Work, Result);
   end Interpolate;

   procedure Least_Squares
     (T, X, Y : Vector;
      K       : Natural;
      C, Work : in out Vector;
      Result  : out Check_Result)
   is
      TT              : constant Vector := Zero_Based (T);
      XX              : constant Vector := Zero_Based (X);
      YY              : constant Vector := Zero_Based (Y);
      WF              : constant Natural := Work'First;
      N, I, Rhs0, Idx : Natural;
      B               : Local;
   begin
      Check_Knots (TT, K, N, Result);
      if not Result.Ok then
         return;
      end if;
      if XX'Length < N then
         Result := (False, (Too_Few_Points, To_Text ("x"), XX'Length, N));
         return;
      end if;
      Result := Check_Values ("x", XX, XX'Length);
      if not Result.Ok then
         return;
      end if;
      Result := Check_Values ("y", YY, XX'Length);
      if not Result.Ok then
         return;
      end if;
      for Q in 1 .. XX'Length - 1 loop
         if XX (Q) < XX (Q - 1) then
            Result := (False, (Not_Increasing, To_Text ("x"), Q));
            return;
         end if;
      end loop;
      if XX (0) < TT (K) or else XX (XX'Length - 1) > TT (N) then
         Result := (False, (Kind => Outside_Grid));
         return;
      end if;
      if C'Length /= N then
         Result := (False, (Length_Mismatch, To_Text ("c"), N, C'Length));
         return;
      end if;
      Result := Check_Work (Work, N, K);
      if not Result.Ok then
         return;
      end if;
      Result := Schoenberg_Whitney (TT, XX, K, N);
      if not Result.Ok then
         return;
      end if;
      for Q in 0 .. Work_Len (N, K) - 1 loop
         Work (WF + Q) := 0.0;
      end loop;
      Rhs0 := WF + N * (3 * K + 1);
      for M in 0 .. XX'Length - 1 loop
         I := Span_Of (TT, K, N, XX (M));
         B := Basis_Local (TT, K, I, XX (M));
         for P in 0 .. K loop
            for Q in 0 .. K loop
               if Band_Pos (I - K + P, I - K + Q, K) < 0 then
                  Result := Bad ("work", "entry outside the band");
                  return;
               end if;
               Idx := Band_Pos (I - K + P, I - K + Q, K) + WF;
               Work (Idx) := Work (Idx) + B (P) * B (Q);
            end loop;
            Work (Rhs0 + I - K + P) :=
              Work (Rhs0 + I - K + P) + B (P) * YY (M);
         end loop;
      end loop;
      Solve_Banded (Work, N, K, Result);
      if not Result.Ok then
         return;
      end if;
      for Q in 0 .. N - 1 loop
         C (C'First + Q) := Work (Rhs0 + Q);
      end loop;
      Result := All_Finite ("c", C);
   end Least_Squares;

end Ricemath_Interp.Bspline;
